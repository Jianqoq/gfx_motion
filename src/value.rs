//! Values and subscriptions are local to their host thread. Notifications never hold a borrow.
use crate::{Error, finite};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::{Rc, Weak},
};
mod graph;
pub use graph::ValueGraph;
type Listener<T> = Rc<dyn Fn(&T)>;
struct Driver {
    alive: Weak<Cell<bool>>,
    retire: Rc<dyn Fn()>,
}
impl Driver {
    fn retire(self) {
        if self
            .alive
            .upgrade()
            .is_some_and(|alive| alive.replace(false))
        {
            (self.retire)();
        }
    }
}
struct Inner<T> {
    value: T,
    previous: T,
    previous_frame: T,
    updated_at: f64,
    previous_at: Option<f64>,
    listeners: BTreeMap<u64, Listener<T>>,
    next: u64,
    alive: bool,
    animation: Option<Driver>,
    producer: Option<Rc<dyn std::any::Any>>,
}
pub struct MotionValue<T: f64_value::Value = f64>(Rc<RefCell<Inner<T>>>);
impl<T: f64_value::Value> Clone for MotionValue<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// The numeric velocity contract is deliberately explicit for native typed values.
pub mod f64_value {
    pub trait Value: Clone + PartialEq + 'static {
        fn valid(&self) -> bool;
        fn velocity(&self, previous: &Self, elapsed_ms: f64) -> f64;
    }
    impl Value for f64 {
        fn valid(&self) -> bool {
            self.is_finite()
        }
        fn velocity(&self, previous: &Self, elapsed_ms: f64) -> f64 {
            (self - previous) * 1000.0 / elapsed_ms
        }
    }
    impl Value for String {
        fn valid(&self) -> bool {
            true
        }
        fn velocity(&self, _: &Self, _: f64) -> f64 {
            0.0
        }
    }
}
impl<T: f64_value::Value> MotionValue<T> {
    /// Source identity, independent of the current value and number of cloned handles.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    pub(crate) fn identity(&self) -> *const () {
        Rc::as_ptr(&self.0).cast()
    }
    pub fn new(value: T) -> Result<Self, Error> {
        Self::new_at(value, 0.0)
    }
    /// Seed a value at the host's actual attachment time, without reading a clock.
    pub fn new_at(value: T, time: f64) -> Result<Self, Error> {
        finite(time)?;
        if !value.valid() {
            return Err(Error::NonFinite);
        }
        Ok(Self(Rc::new(RefCell::new(Inner {
            previous: value.clone(),
            previous_frame: value.clone(),
            value,
            updated_at: time,
            previous_at: None,
            listeners: BTreeMap::new(),
            next: 0,
            alive: true,
            animation: None,
            producer: None,
        }))))
    }
    pub fn get(&self) -> T {
        self.0.borrow().value.clone()
    }
    pub fn previous(&self) -> T {
        self.0.borrow().previous.clone()
    }
    pub fn set(&self, value: T, time: f64) -> Result<bool, Error> {
        finite(time)?;
        if !value.valid() {
            return Err(Error::NonFinite);
        }
        let listeners = {
            let mut inner = self.0.borrow_mut();
            if !inner.alive {
                return Err(Error::Retired);
            }
            if time < inner.updated_at {
                return Err(Error::InvalidTime);
            }
            if time != inner.updated_at {
                inner.previous_frame = inner.value.clone();
                inner.previous_at = Some(inner.updated_at);
            }
            inner.updated_at = time;
            inner.previous = inner.value.clone();
            if value == inner.value {
                return Ok(false);
            }
            inner.value = value.clone();
            inner.listeners.values().cloned().collect::<Vec<_>>()
        };
        for listener in listeners {
            if !self.is_alive() {
                break;
            }
            listener(&value);
        }
        Ok(true)
    }
    pub fn jump(&self, value: T, time: f64) -> Result<(), Error> {
        self.set(value.clone(), time)?;
        let mut inner = self.0.borrow_mut();
        inner.previous = value.clone();
        inner.previous_frame = value;
        inner.previous_at = None;
        Ok(())
    }
    pub fn velocity(&self, now: f64) -> f64 {
        let inner = self.0.borrow();
        if now - inner.updated_at > 30.0 {
            return 0.0;
        }
        let Some(previous) = inner.previous_at else {
            return 0.0;
        };
        let elapsed = (inner.updated_at - previous).min(30.0);
        if elapsed <= 0.0 {
            0.0
        } else {
            inner.value.velocity(&inner.previous_frame, elapsed)
        }
    }
    pub fn subscribe(&self, listener: impl Fn(&T) + 'static) -> Result<Subscription, Error> {
        let mut inner = self.0.borrow_mut();
        if !inner.alive {
            return Err(Error::Retired);
        }
        let id = inner.next;
        inner.next = inner
            .next
            .checked_add(1)
            .expect("motion subscription identity exhausted");
        let active = Rc::new(Cell::new(true));
        let flag = active.clone();
        inner.listeners.insert(
            id,
            Rc::new(move |value| {
                if flag.get() {
                    listener(value);
                }
            }),
        );
        let weak = Rc::downgrade(&self.0);
        Ok(Subscription {
            active,
            cleanup: Some(Box::new(move || {
                if let Some(inner) = weak.upgrade() {
                    // Drop captured listener resources after releasing the registry borrow:
                    // one listener can own another subscription to this same value.
                    let removed = inner.borrow_mut().listeners.remove(&id);
                    drop(removed);
                }
            })),
        })
    }
    pub fn destroy(&self) {
        let (listeners, animation, producer) = {
            let mut inner = self.0.borrow_mut();
            inner.alive = false;
            (
                std::mem::take(&mut inner.listeners),
                inner.animation.take(),
                inner.producer.take(),
            )
        };
        if let Some(animation) = animation {
            animation.retire();
        }
        drop(listeners);
        drop(producer);
    }
    /// Retain one host/derived source until replacement, destruction or the last value is dropped.
    /// The source must hold only weak references to its outputs. Its destructor may read this
    /// value or release subscriptions; source resources are always dropped outside the borrow.
    pub fn attach_source(&self, source: Rc<dyn std::any::Any>) -> Result<(), Error> {
        let retired = {
            let mut inner = self.0.borrow_mut();
            if !inner.alive {
                return Err(Error::Retired);
            }
            inner.producer.replace(source)
        };
        drop(retired);
        Ok(())
    }
    pub(crate) fn claim_animation(
        &self,
        animation: &Rc<Cell<bool>>,
        retire: Rc<dyn Fn()>,
    ) -> Result<(), Error> {
        let mut inner = self.0.borrow_mut();
        if !inner.alive {
            return Err(Error::Retired);
        }
        // A MotionValue has one driver. Replacing it retires the previous playback even
        // when an application still retains its control handle.
        let previous = inner.animation.replace(Driver {
            alive: Rc::downgrade(animation),
            retire,
        });
        drop(inner);
        if let Some(previous) = previous {
            previous.retire();
        }
        Ok(())
    }
    pub fn is_alive(&self) -> bool {
        self.0.borrow().alive
    }
    /// A weak reference preserves access to retained retired values, without retaining storage.
    pub fn downgrade(&self) -> WeakMotionValue<T> {
        WeakMotionValue(Rc::downgrade(&self.0))
    }
}
impl<T> Drop for Inner<T> {
    fn drop(&mut self) {
        if let Some(animation) = self.animation.take() {
            animation.retire();
        }
    }
}
#[derive(Clone)]
pub struct WeakMotionValue<T: f64_value::Value = f64>(Weak<RefCell<Inner<T>>>);
impl<T: f64_value::Value> WeakMotionValue<T> {
    pub fn upgrade(&self) -> Option<MotionValue<T>> {
        self.0.upgrade().map(MotionValue)
    }
}
pub struct Subscription {
    active: Rc<Cell<bool>>,
    cleanup: Option<Box<dyn FnOnce()>>,
}
impl Drop for Subscription {
    fn drop(&mut self) {
        self.active.set(false);
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}
