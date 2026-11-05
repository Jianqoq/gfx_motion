//! Generation-bound completion joins, independent of widget trees and animation clocks.
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::{Rc, Weak},
};

#[derive(Default)]
struct State {
    generation: u64,
    next: u64,
    exiting: bool,
    members: BTreeMap<u64, bool>,
}
/// A presence subtree joins all registered work before its host removes it.
#[derive(Clone, Default)]
pub struct ExitGroup(Rc<RefCell<State>>);
pub struct ExitLease {
    state: Weak<RefCell<State>>,
    id: u64,
}
#[derive(Clone)]
pub struct ExitToken {
    state: Weak<RefCell<State>>,
    id: u64,
    generation: u64,
}
impl ExitGroup {
    pub fn set_present(&self, present: bool) {
        let mut state = self.0.borrow_mut();
        if state.exiting == !present {
            return;
        }
        state.generation = state
            .generation
            .checked_add(1)
            .expect("exit generation exhausted");
        state.exiting = !present;
        state
            .members
            .values_mut()
            .for_each(|complete| *complete = false);
    }
    pub fn is_present(&self) -> bool {
        !self.0.borrow().exiting
    }
    pub fn is_complete(&self) -> bool {
        let state = self.0.borrow();
        state.exiting && state.members.values().all(|complete| *complete)
    }
    /// Registration during an exit participates in that exit. Dropping a lease releases its join.
    pub fn register(&self) -> ExitLease {
        let mut state = self.0.borrow_mut();
        let id = state.next;
        state.next = state
            .next
            .checked_add(1)
            .expect("exit registration exhausted");
        state.members.insert(id, false);
        ExitLease {
            state: Rc::downgrade(&self.0),
            id,
        }
    }
}
impl ExitLease {
    pub fn exit_token(&self) -> Option<ExitToken> {
        let state = self.state.upgrade()?;
        let state = state.borrow();
        (state.exiting && state.members.contains_key(&self.id)).then(|| ExitToken {
            state: self.state.clone(),
            id: self.id,
            generation: state.generation,
        })
    }
}
impl ExitToken {
    /// Returns false for retired registrations, duplicate completion or a reopened/re-exited key.
    pub fn complete(&self) -> bool {
        let Some(state) = self.state.upgrade() else {
            return false;
        };
        let mut state = state.borrow_mut();
        if !state.exiting || state.generation != self.generation {
            return false;
        }
        state
            .members
            .get_mut(&self.id)
            .is_some_and(|complete| !std::mem::replace(complete, true))
    }
}
impl Drop for ExitLease {
    fn drop(&mut self) {
        if let Some(state) = self.state.upgrade() {
            state.borrow_mut().members.remove(&self.id);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joins_are_generation_bound_and_retirement_releases_only_its_own_work() {
        let group = ExitGroup::default();
        let a = group.register();
        let b = group.register();
        assert!(a.exit_token().is_none());
        group.set_present(false);
        let stale = a.exit_token().unwrap();
        assert!(!group.is_complete());
        assert!(stale.complete());
        assert!(!stale.complete());
        group.set_present(true);
        group.set_present(false);
        assert!(!stale.complete());
        assert!(!group.is_complete());
        assert!(a.exit_token().unwrap().complete());
        drop(b);
        assert!(group.is_complete());
        let c = group.register();
        assert!(!group.is_complete());
        assert!(c.exit_token().unwrap().complete());
        assert!(group.is_complete());
        let token = c.exit_token().unwrap();
        drop(c);
        assert!(!token.complete());
    }
}
