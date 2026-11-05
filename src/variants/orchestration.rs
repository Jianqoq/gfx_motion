//! Promise ordering from animateVariant, without another animation clock or duration estimate.
use crate::{CompletionStatus, Error, finite};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    #[default]
    Together,
    BeforeChildren,
    AfterChildren,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrchestrationAction {
    StartSelf,
    StartChildren,
    Complete,
    Cancel,
}

/// Exactly-once starts/completion. The host supplies *accepted* self/child completion, never a
/// guessed spring duration. A completion transition can emit more work in the same frame phase.
pub struct OrchestrationRun {
    when: When,
    own_started: bool,
    children_started: bool,
    finished: bool,
}
impl OrchestrationRun {
    pub fn new(when: When) -> Self {
        Self {
            when,
            own_started: false,
            children_started: false,
            finished: false,
        }
    }
    pub fn advance(
        &mut self,
        own: CompletionStatus,
        children: CompletionStatus,
    ) -> impl Iterator<Item = OrchestrationAction> {
        let mut actions = [None; 3];
        let mut next = 0;
        let mut emit = |action| {
            actions[next] = Some(action);
            next += 1;
        };
        if !self.finished {
            if self.own_started && own == CompletionStatus::Cancelled
                || self.children_started && children == CompletionStatus::Cancelled
            {
                self.finished = true;
                emit(OrchestrationAction::Cancel);
            } else {
                let own_started = self.own_started;
                let children_started = self.children_started;
                if !own_started
                    && (self.when != When::AfterChildren
                        || children_started && children == CompletionStatus::Complete)
                {
                    self.own_started = true;
                    emit(OrchestrationAction::StartSelf);
                }
                if !children_started
                    && (self.when != When::BeforeChildren
                        || own_started && own == CompletionStatus::Complete)
                {
                    self.children_started = true;
                    emit(OrchestrationAction::StartChildren);
                }
                if own_started
                    && children_started
                    && own == CompletionStatus::Complete
                    && children == CompletionStatus::Complete
                {
                    self.finished = true;
                    emit(OrchestrationAction::Complete);
                }
            }
        }
        actions.into_iter().flatten()
    }
    pub fn is_finished(&self) -> bool {
        self.finished
    }
}

/// Static delayChildren/staggerChildren policy. Times are milliseconds. The caller supplies
/// document-order index/count, not registration order, matching calcChildStagger.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChildrenTiming {
    pub delay: f64,
    pub stagger: f64,
    pub reverse: bool,
}
impl ChildrenTiming {
    pub fn validate(self) -> Result<(), Error> {
        finite(self.delay)?;
        finite(self.stagger)?;
        Ok(())
    }
    pub fn delay_for(self, index: usize, count: usize) -> Result<f64, Error> {
        self.validate()?;
        if count == 0 || index >= count {
            return Err(Error::InvalidBounds);
        }
        let index = if self.reverse {
            count - 1 - index
        } else {
            index
        };
        finite(self.delay + index as f64 * self.stagger)
    }
}
