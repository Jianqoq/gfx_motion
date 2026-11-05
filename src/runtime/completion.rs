//! Accepted, one-shot completion of a particular playback run, independent of its weak handle.
use super::{AnimationHandle, handle::Control};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionStatus {
    Pending,
    Complete,
    Cancelled,
}

/// A resolved run stays complete when its handle replays. Pending work becomes cancelled
/// when replaced, stopped, cancelled or actually retired; none of those starts dependent work.
#[derive(Clone)]
pub struct CompletionToken {
    pub(super) state: Rc<Cell<CompletionStatus>>,
    owner: Weak<Control>,
}
impl CompletionToken {
    pub fn status(&self) -> CompletionStatus {
        let state = self.state.get();
        if state == CompletionStatus::Pending
            && !self.owner.upgrade().is_some_and(|owner| owner.alive())
        {
            CompletionStatus::Cancelled
        } else {
            state
        }
    }
    pub fn is_complete(&self) -> bool {
        self.status() == CompletionStatus::Complete
    }
}
impl AnimationHandle {
    pub fn completion(&self) -> Option<CompletionToken> {
        let owner = self.0.upgrade().filter(|owner| owner.alive())?;
        Some(CompletionToken {
            state: owner.completion.borrow().clone(),
            owner: self.0.clone(),
        })
    }
}
impl Control {
    pub(super) fn cancel_completion(&self) {
        let current = self.completion.borrow();
        if current.get() == CompletionStatus::Pending {
            current.set(CompletionStatus::Cancelled);
        }
    }
    pub(super) fn restart_completion(&self) {
        self.cancel_completion();
        self.completion
            .replace(Rc::new(Cell::new(CompletionStatus::Pending)));
    }
}
