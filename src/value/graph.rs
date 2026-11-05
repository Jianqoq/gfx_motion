//! Explicit dependencies evaluated in topological order once per flush.
use super::WeakMotionValue;
use crate::{Error, MotionValue, Subscription};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::{Rc, Weak},
};
type Transform = Box<dyn Fn(&[f64]) -> Result<f64, Error>>;
type Registry = RefCell<BTreeMap<u64, Weak<Node>>>;
struct Computation {
    inputs: Vec<MotionValue>,
    output: WeakMotionValue<f64>,
    transform: Transform,
    _subscriptions: Vec<Subscription>,
    values: Vec<f64>,
}
struct Node {
    computation: RefCell<Option<Computation>>,
    registry: Weak<Registry>,
    dirty: Weak<RefCell<BTreeSet<u64>>>,
    id: u64,
}
impl Node {
    fn evaluate(&self, time: f64) -> Result<(), Error> {
        let mut owned = self.computation.borrow_mut();
        let Some(node) = owned.as_mut() else {
            return Ok(());
        };
        let Some(output) = node.output.upgrade().filter(MotionValue::is_alive) else {
            return Ok(());
        };
        for (value, input) in node.values.iter_mut().zip(&node.inputs) {
            *value = input.get();
        }
        let value = (node.transform)(&node.values)?;
        output.set(value, time)?;
        Ok(())
    }
}
impl Drop for Node {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            registry.borrow_mut().remove(&self.id);
        }
        if let Some(dirty) = self.dirty.upgrade() {
            dirty.borrow_mut().remove(&self.id);
        }
    }
}
pub struct ValueGraph {
    nodes: Rc<Registry>,
    dirty: Rc<RefCell<BTreeSet<u64>>>,
    next: u64,
    wake: Option<Rc<dyn Fn()>>,
}
impl Default for ValueGraph {
    fn default() -> Self {
        Self::with_wake(None)
    }
}
impl ValueGraph {
    pub fn with_wake(wake: Option<Rc<dyn Fn()>>) -> Self {
        Self {
            nodes: Rc::new(RefCell::new(BTreeMap::new())),
            dirty: Rc::new(RefCell::new(BTreeSet::new())),
            next: 0,
            wake,
        }
    }
    pub fn derive(
        &mut self,
        inputs: &[MotionValue],
        transform: impl Fn(&[f64]) -> Result<f64, Error> + 'static,
    ) -> Result<MotionValue, Error> {
        let values: Vec<_> = inputs.iter().map(MotionValue::get).collect();
        let output = MotionValue::new(transform(&values)?)?;
        let id = self.next;
        self.next = self
            .next
            .checked_add(1)
            .expect("motion dependency identity exhausted");
        let mut subscriptions = Vec::with_capacity(inputs.len());
        for input in inputs {
            let dirty = Rc::downgrade(&self.dirty);
            let wake = self.wake.as_ref().map(Rc::downgrade);
            subscriptions.push(input.subscribe(move |_| {
                if let Some(dirty) = dirty.upgrade() {
                    let inserted = dirty.borrow_mut().insert(id);
                    if inserted && let Some(wake) = wake.as_ref().and_then(Weak::upgrade) {
                        wake();
                    }
                }
            })?);
        }
        let node = Rc::new(Node {
            computation: RefCell::new(Some(Computation {
                inputs: inputs.to_vec(),
                output: output.downgrade(),
                transform: Box::new(transform),
                _subscriptions: subscriptions,
                values,
            })),
            registry: Rc::downgrade(&self.nodes),
            dirty: Rc::downgrade(&self.dirty),
            id,
        });
        self.nodes.borrow_mut().insert(id, Rc::downgrade(&node));
        // Outputs own producers; weak graph registrations retire as soon as the output does.
        output.attach_source(node)?;
        Ok(output)
    }
    pub fn flush(&mut self, time: f64) -> Result<(), Error> {
        let mut processed = BTreeSet::new();
        let mut deferred = BTreeSet::new();
        let mut error = None;
        loop {
            let id = self.dirty.borrow_mut().pop_first();
            let Some(id) = id else {
                break;
            };
            if !processed.insert(id) {
                deferred.insert(id);
                continue;
            }
            let node = self.nodes.borrow().get(&id).and_then(Weak::upgrade);
            let Some(node) = node else {
                continue;
            };
            if let Err(failure) = node.evaluate(time) {
                error.get_or_insert(failure);
                deferred.insert(id);
            }
        }
        self.dirty.borrow_mut().extend(
            deferred
                .into_iter()
                .filter(|id| self.nodes.borrow().contains_key(id)),
        );
        error.map_or(Ok(()), Err)
    }
    pub fn has_pending(&self) -> bool {
        !self.dirty.borrow().is_empty()
    }
}
impl Drop for ValueGraph {
    fn drop(&mut self) {
        let nodes: Vec<_> = self
            .nodes
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .collect();
        for node in nodes {
            let computation = node.computation.borrow_mut().take();
            drop(computation);
        }
    }
}
