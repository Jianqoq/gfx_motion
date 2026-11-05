use crate::{Error, PlaybackState, Sample, finite};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::{Rc, Weak},
};

pub(super) struct ScopeInner {
    pub(super) runtime: Weak<()>,
    pub(super) alive: Cell<bool>,
    pub(super) mailbox: Weak<Mailbox>,
    pub(super) id: u64,
}
impl ScopeInner {
    fn retire(&self) {
        if self.alive.replace(false)
            && let Some(mailbox) = self.mailbox.upgrade()
        {
            mailbox.retired_scopes.borrow_mut().push(self.id);
            mailbox.wake();
        }
    }
}
impl Drop for ScopeInner {
    fn drop(&mut self) {
        self.retire();
    }
}
#[derive(Clone)]
pub struct Scope(pub(super) Rc<ScopeInner>);
impl Scope {
    pub fn retire(&self) {
        self.0.retire();
    }
    pub fn is_alive(&self) -> bool {
        self.0.alive.get() && self.0.runtime.strong_count() > 0
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wake {
    pub continuous: bool,
    pub after_ms: Option<f64>,
}
pub(super) enum Command {
    Jump(f64),
    Play,
    Resume,
    Pause,
    Stop,
    Cancel,
    Complete,
    Seek(f64),
    Speed(f64),
    Retarget(f64),
}
pub(super) struct Mailbox {
    pub(super) pending: RefCell<VecDeque<u64>>,
    pub(super) retired_scopes: RefCell<Vec<u64>>,
    pub(super) retired_tasks: RefCell<Vec<u64>>,
    pub(super) wake: Option<Rc<dyn Fn()>>,
}
impl Mailbox {
    pub(super) fn wake(&self) {
        if let Some(wake) = &self.wake {
            wake();
        }
    }
}
pub(super) struct Control {
    pub(super) completion: RefCell<Rc<Cell<super::CompletionStatus>>>,
    pub(super) run: Cell<u64>,
    pub(super) current: Cell<Sample>,
    pub(super) scope: Weak<ScopeInner>,
    pub(super) scope_id: u64,
    pub(super) alive: Rc<Cell<bool>>,
    pub(super) state: Cell<PlaybackState>,
    pub(super) queued: Cell<bool>,
    pub(super) commands: RefCell<VecDeque<Command>>,
    pub(super) mailbox: Weak<Mailbox>,
    pub(super) id: u64,
}
impl Control {
    pub(super) fn alive(&self) -> bool {
        self.alive.get() && self.scope.upgrade().is_some_and(|scope| scope.alive.get())
    }
    pub(super) fn enqueue(&self, command: Command) -> Result<(), Error> {
        if !self.alive() {
            return Err(Error::Retired);
        }
        self.commands.borrow_mut().push_back(command);
        if !self.queued.replace(true)
            && let Some(mailbox) = self.mailbox.upgrade()
        {
            mailbox.pending.borrow_mut().push_back(self.id);
            if let Some(wake) = &mailbox.wake {
                wake();
            }
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct AnimationHandle(pub(super) Weak<Control>);
impl AnimationHandle {
    /// Last accepted exact sample; no clock read, extrapolation or render rounding.
    pub fn current(&self) -> Option<Sample> {
        self.0
            .upgrade()
            .filter(|control| control.alive())
            .map(|control| control.current.get())
    }
    /// Permanently release a driver without sampling or changing its output.
    pub fn retire(&self) {
        if let Some(control) = self.0.upgrade()
            && control.alive.replace(false)
            && let Some(mailbox) = control.mailbox.upgrade()
        {
            mailbox.retired_tasks.borrow_mut().push(control.id);
            mailbox.wake();
        }
    }
    pub fn jump(&self, value: f64) -> Result<(), Error> {
        finite(value)?;
        self.command(Command::Jump(value))
    }
    pub fn has_pending(&self) -> bool {
        self.0
            .upgrade()
            .is_some_and(|control| control.alive() && control.queued.get())
    }
    fn command(&self, command: Command) -> Result<(), Error> {
        self.0.upgrade().ok_or(Error::Retired)?.enqueue(command)
    }
    pub fn is_alive(&self) -> bool {
        self.0.upgrade().is_some_and(|control| control.alive())
    }
    pub fn state(&self) -> Option<PlaybackState> {
        self.0
            .upgrade()
            .filter(|control| control.alive())
            .map(|control| control.state.get())
    }
    pub fn play(&self) -> Result<(), Error> {
        self.command(Command::Play)
    }
    pub fn pause(&self) -> Result<(), Error> {
        self.command(Command::Pause)
    }
    pub fn stop(&self) -> Result<(), Error> {
        self.command(Command::Stop)
    }
    pub fn cancel(&self) -> Result<(), Error> {
        self.command(Command::Cancel)
    }
    pub fn complete(&self) -> Result<(), Error> {
        self.command(Command::Complete)
    }
    pub fn seek(&self, time_ms: f64) -> Result<(), Error> {
        finite(time_ms)?;
        self.command(Command::Seek(time_ms))
    }
    pub fn set_speed(&self, speed: f64) -> Result<(), Error> {
        finite(speed)?;
        self.command(Command::Speed(speed))
    }
    pub fn retarget(&self, target: f64) -> Result<(), Error> {
        finite(target)?;
        self.command(Command::Retarget(target))
    }
}
