//! Scope-owned scheduling. Only active tracks and handles with queued commands are visited.
use crate::playback::Phase;
use crate::{Error, Generator, MotionValue, Playback, PlaybackOptions, PlaybackState, Sample};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, VecDeque},
    rc::Rc,
};

mod completion;
mod group;
mod handle;
pub use completion::{CompletionStatus, CompletionToken};
pub use group::AnimationGroup;
pub use handle::{AnimationHandle, Scope, Wake};
use handle::{Command, Control, Mailbox, ScopeInner};

type Output = Box<dyn Fn(Sample, f64, Phase) -> Result<(), Error>>;
struct Task {
    playback: Playback,
    control: Rc<Control>,
    output: Output,
    complete: Option<Box<dyn Fn()>>,
    completion_sent: Option<u64>,
    needs_sample: bool,
}
impl Drop for Task {
    fn drop(&mut self) {
        self.control.alive.set(false);
    }
}
pub struct Runtime {
    identity: Rc<()>,
    mailbox: Rc<Mailbox>,
    tasks: BTreeMap<u64, Task>,
    active: BTreeSet<u64>,
    ready: BTreeSet<u64>,
    next: u64,
    time: f64,
    values: crate::value::ValueGraph,
    scopes: BTreeMap<u64, BTreeSet<u64>>,
    next_scope: Cell<u64>,
}
impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}
impl Runtime {
    pub fn new() -> Self {
        Self::with_wake(None)
    }
    pub fn with_wake(wake: Option<Rc<dyn Fn()>>) -> Self {
        let values = crate::value::ValueGraph::with_wake(wake.clone());
        Self {
            identity: Rc::new(()),
            mailbox: Rc::new(Mailbox {
                pending: RefCell::new(VecDeque::new()),
                retired_scopes: RefCell::new(Vec::new()),
                retired_tasks: RefCell::new(Vec::new()),
                wake,
            }),
            tasks: BTreeMap::new(),
            active: BTreeSet::new(),
            ready: BTreeSet::new(),
            next: 0,
            time: 0.0,
            values,
            scopes: BTreeMap::new(),
            next_scope: Cell::new(0),
        }
    }
    pub fn scope(&self) -> Scope {
        let id = self.next_scope.get();
        self.next_scope
            .set(id.checked_add(1).expect("motion scope identity exhausted"));
        Scope(Rc::new(ScopeInner {
            runtime: Rc::downgrade(&self.identity),
            alive: Cell::new(true),
            mailbox: Rc::downgrade(&self.mailbox),
            id,
        }))
    }
    pub fn animate(
        &mut self,
        scope: &Scope,
        value: &MotionValue,
        generator: impl Into<Generator>,
        options: PlaybackOptions,
    ) -> Result<AnimationHandle, Error> {
        if !value.is_alive() {
            return Err(Error::Retired);
        }
        let weak = value.downgrade();
        let handle = self.register(
            scope,
            generator,
            options,
            move |sample, now| {
                if let Some(value) = weak.upgrade() {
                    value.set(sample.value, now)?;
                }
                Ok(())
            },
            None,
        )?;
        self.claim_value(value, &handle)?;
        Ok(handle)
    }
    fn claim_value(&mut self, value: &MotionValue, handle: &AnimationHandle) -> Result<(), Error> {
        let control = handle.0.upgrade().ok_or(Error::Retired)?;
        if !control.alive() {
            self.remove_task(control.id);
            return Err(Error::Retired);
        }
        let (mailbox, id) = (Rc::downgrade(&self.mailbox), control.id);
        let claimed = value.claim_animation(
            &control.alive,
            Rc::new(move || {
                if let Some(mailbox) = mailbox.upgrade() {
                    mailbox.retired_tasks.borrow_mut().push(id);
                    mailbox.wake();
                }
            }),
        );
        // Both registration and replacement can wake user code. Revalidate after the
        // displaced driver's callback too: it can retire this value or its new scope.
        let claimed = claimed.and_then(|()| {
            if control.alive() && value.is_alive() {
                Ok(())
            } else {
                Err(Error::Retired)
            }
        });
        if let Err(error) = claimed {
            self.remove_task(control.id);
            return Err(error);
        }
        Ok(())
    }
    pub fn register(
        &mut self,
        scope: &Scope,
        generator: impl Into<Generator>,
        options: PlaybackOptions,
        output: impl Fn(Sample, f64) -> Result<(), Error> + 'static,
        complete: Option<Box<dyn Fn()>>,
    ) -> Result<AnimationHandle, Error> {
        let playback = Playback::new(generator, options)?;
        self.register_playback(scope, playback, output, complete)
    }
    /// Register a fully validated track without resolving/probing its generator again.
    pub fn register_playback(
        &mut self,
        scope: &Scope,
        playback: Playback,
        output: impl Fn(Sample, f64) -> Result<(), Error> + 'static,
        complete: Option<Box<dyn Fn()>>,
    ) -> Result<AnimationHandle, Error> {
        self.register_playback_with_phase(
            scope,
            playback,
            move |sample, time, _| output(sample, time),
            complete,
        )
    }
    /// Register a typed output whose template depends on the resolved repeat definition.
    /// Mirror reverses keyframe definitions; reverse and negative speed only move through time.
    pub fn register_with_phase(
        &mut self,
        scope: &Scope,
        generator: impl Into<Generator>,
        options: PlaybackOptions,
        output: impl Fn(Sample, f64, Phase) -> Result<(), Error> + 'static,
        complete: Option<Box<dyn Fn()>>,
    ) -> Result<AnimationHandle, Error> {
        self.register_playback_with_phase(
            scope,
            Playback::new(generator, options)?,
            output,
            complete,
        )
    }
    fn register_playback_with_phase(
        &mut self,
        scope: &Scope,
        mut playback: Playback,
        output: impl Fn(Sample, f64, Phase) -> Result<(), Error> + 'static,
        complete: Option<Box<dyn Fn()>>,
    ) -> Result<AnimationHandle, Error> {
        if !scope.is_alive() {
            return Err(Error::Retired);
        }
        if !scope.0.runtime.ptr_eq(&Rc::downgrade(&self.identity)) {
            return Err(Error::ForeignScope);
        }
        let options = playback.options();
        playback.play(self.time)?;
        if !options.autoplay {
            playback.pause(self.time)?;
        }
        let id = self.next;
        self.next = self
            .next
            .checked_add(1)
            .expect("motion task identity exhausted");
        let control = Rc::new(Control {
            completion: RefCell::new(Rc::new(Cell::new(CompletionStatus::Pending))),
            current: Cell::new(playback.current()),
            run: Cell::new(0),
            scope: Rc::downgrade(&scope.0),
            scope_id: scope.0.id,
            alive: Rc::new(Cell::new(true)),
            state: Cell::new(playback.state()),
            queued: Cell::new(false),
            commands: RefCell::new(VecDeque::new()),
            mailbox: Rc::downgrade(&self.mailbox),
            id,
        });
        let handle = AnimationHandle(Rc::downgrade(&control));
        self.tasks.insert(
            id,
            Task {
                playback,
                control,
                output: Box::new(output),
                complete,
                completion_sent: None,
                needs_sample: false,
            },
        );
        if options.autoplay {
            self.active.insert(id);
        }
        self.scopes.entry(scope.0.id).or_default().insert(id);
        if let Some(wake) = &self.mailbox.wake {
            wake();
        }
        Ok(handle)
    }
    /// Process one finite command snapshot. Commands produced by callbacks wait for the next frame.
    pub fn update(&mut self, now: f64) -> Result<(), Error> {
        self.update_with_commit(now, || Ok(()))
    }
    /// Commit native bindings after all sampled/derived values and before completion callbacks.
    /// Rejection retains pending completions without resampling already accepted task outputs.
    pub fn update_with_commit(
        &mut self,
        now: f64,
        commit: impl FnOnce() -> Result<(), Error>,
    ) -> Result<(), Error> {
        if !now.is_finite() || now < self.time {
            return Err(Error::InvalidTime);
        }
        self.time = now;
        let retired_scopes = std::mem::take(&mut *self.mailbox.retired_scopes.borrow_mut());
        for scope in retired_scopes {
            self.remove_scope(scope);
        }
        let retired_tasks = std::mem::take(&mut *self.mailbox.retired_tasks.borrow_mut());
        for task in retired_tasks {
            self.remove_task(task);
        }
        let pending = std::mem::take(&mut *self.mailbox.pending.borrow_mut());
        let mut first_error = None;
        for id in pending {
            let Some(task) = self.tasks.get_mut(&id) else {
                continue;
            };
            task.control.queued.set(false);
            let commands = std::mem::take(&mut *task.control.commands.borrow_mut());
            for command in commands {
                if !task.control.alive() {
                    break;
                }
                let publish = !matches!(command, Command::Jump(_));
                let previous_state = task.playback.state();
                let reset = matches!(command, Command::Jump(_));
                let restart = matches!(command, Command::Retarget(_))
                    || matches!(command, Command::Play)
                        && matches!(
                            previous_state,
                            PlaybackState::Finished
                                | PlaybackState::Cancelled
                                | PlaybackState::Idle
                        );
                let cancelled = matches!(command, Command::Stop | Command::Cancel);
                let result = match command {
                    Command::Jump(value) => task.playback.jump(value, now),
                    Command::Resume if task.playback.state() != PlaybackState::Paused => continue,
                    Command::Play | Command::Resume => task.playback.play(now),
                    Command::Pause if task.playback.state() != PlaybackState::Running => continue,
                    Command::Pause => task
                        .playback
                        .tick(now)
                        .and_then(|_| task.playback.pause(now)),
                    Command::Stop => task
                        .playback
                        .tick(now)
                        .and_then(|_| task.playback.stop(now)),
                    Command::Cancel => task.playback.cancel(),
                    Command::Complete => task.playback.complete(now).map(|_| ()),
                    Command::Seek(t) => task.playback.seek(t, now).map(|_| ()),
                    Command::Speed(speed) => task.playback.set_speed(speed, now),
                    Command::Retarget(target) => task.playback.retarget(target, now),
                };
                if result.is_ok() {
                    // Re-arm only an accepted new run. Failed retarget validation must
                    // not repeat an already delivered completion on a later seek.
                    // A jump replaces the old spring run with a dormant driver. Preserve
                    // accepted old tokens, cancel pending ones, and re-arm its future play.
                    if reset || restart && task.playback.state() == PlaybackState::Running {
                        task.control.restart_completion();
                        task.control.run.set(
                            task.control
                                .run
                                .get()
                                .checked_add(1)
                                .expect("motion playback run identity exhausted"),
                        );
                    }
                    if cancelled {
                        task.control.cancel_completion();
                    }
                    task.needs_sample = publish;
                    if !publish {
                        task.control.current.set(task.playback.current());
                    }
                }
                if let Err(error) = result {
                    first_error.get_or_insert(error);
                }
            }
            if task.playback.state() == PlaybackState::Running || task.needs_sample {
                self.active.insert(id);
            } else {
                self.active.remove(&id);
            }
            task.control.state.set(task.playback.state());
        }
        let active: Vec<_> = self.active.iter().copied().collect();
        let mut completing = Vec::new();
        let mut retired = Vec::new();
        for id in active {
            let Some(task) = self.tasks.get_mut(&id) else {
                continue;
            };
            if !task.control.alive() {
                retired.push(id);
                continue;
            }
            let result = task
                .playback
                .tick(now)
                .and_then(|sample| (task.output)(sample, now, task.playback.current_phase()));
            task.needs_sample = result.is_err();
            if result.is_ok() {
                task.control.current.set(task.playback.current());
            }
            task.control.state.set(task.playback.state());
            if let Err(error) = result {
                first_error.get_or_insert(error);
            }
            if task.playback.state() != PlaybackState::Running && !task.needs_sample {
                self.active.remove(&id);
            }
            if task.playback.state() == PlaybackState::Finished
                && task.completion_sent != Some(task.control.run.get())
                && !task.needs_sample
                && task.playback.current().done
            {
                completing.push(id);
            }
        }
        self.ready.extend(completing);
        let committed = self.values.flush(now).and_then(|()| commit());
        if let Err(error) = committed {
            first_error.get_or_insert(error);
        }
        // Complete callbacks run after all sampled outputs. Removal inside any callback takes
        // effect before the next callback, and no callback can borrow the task map reentrantly.
        // Finished tasks have left `active`. Keep their completion join separately
        // until derived/native output accepts the frame; otherwise retry loses it.
        let ready = if committed.is_ok() {
            std::mem::take(&mut self.ready)
        } else {
            BTreeSet::new()
        };
        for id in ready {
            let Some(task) = self.tasks.get_mut(&id) else {
                continue;
            };
            if task.control.alive()
                && task.playback.state() == PlaybackState::Finished
                && task.completion_sent != Some(task.control.run.get())
                && !task.needs_sample
                && task.playback.current().done
            {
                task.completion_sent = Some(task.control.run.get());
                task.control
                    .completion
                    .borrow()
                    .set(CompletionStatus::Complete);
                if let Some(complete) = &task.complete {
                    complete();
                }
            }
        }
        for id in retired {
            self.remove_task(id);
        }
        first_error.map_or(Ok(()), Err)
    }
    pub fn wake(&self, now: f64) -> Wake {
        if !self.mailbox.pending.borrow().is_empty()
            || !self.mailbox.retired_scopes.borrow().is_empty()
            || !self.mailbox.retired_tasks.borrow().is_empty()
            || self.values.has_pending()
            || !self.ready.is_empty()
        {
            return Wake {
                continuous: true,
                after_ms: None,
            };
        }
        let mut wake = Wake::default();
        for id in &self.active {
            let task = &self.tasks[id];
            if !task.control.alive() {
                continue;
            }
            let speed = task.playback.speed();
            // Rejected output is still due even when the playhead is frozen or delayed.
            let remaining = task.playback.delay_remaining(now);
            if task.needs_sample || speed != 0.0 && remaining <= 0.0 {
                return Wake {
                    continuous: true,
                    after_ms: None,
                };
            }
            if speed == 0.0 {
                continue;
            }
            let remaining = remaining / speed.abs();
            wake.after_ms = Some(
                wake.after_ms
                    .map_or(remaining, |current| current.min(remaining)),
            );
        }
        wake
    }
    pub fn has_running(&self) -> bool {
        self.wake(self.time) != Wake::default()
    }
    pub fn time(&self) -> f64 {
        self.time
    }
    pub fn handles(&self, scope: &Scope) -> Result<Vec<AnimationHandle>, Error> {
        if !scope.0.runtime.ptr_eq(&Rc::downgrade(&self.identity)) {
            return Err(Error::ForeignScope);
        }
        Ok(self
            .scopes
            .get(&scope.0.id)
            .into_iter()
            .flatten()
            .filter_map(|id| self.tasks.get(id))
            .map(|task| AnimationHandle(Rc::downgrade(&task.control)))
            .collect())
    }
    pub fn pause_all(&self) -> Result<(), Error> {
        // Owner/value retirement may be queued before its cleanup frame. Such drivers are
        // already inert and must not turn a global window pause into a Retired error.
        for task in self.tasks.values().filter(|task| {
            task.control.alive()
                && (task.playback.state() == PlaybackState::Running || task.control.queued.get())
        }) {
            task.control.enqueue(Command::Pause)?;
        }
        Ok(())
    }
    pub fn resume_all(&self) -> Result<(), Error> {
        for task in self.tasks.values().filter(|task| {
            task.control.alive()
                && (task.playback.state() == PlaybackState::Paused || task.control.queued.get())
        }) {
            // Evaluate after the preceding commands, so pause/resume in one frame is
            // ordered correctly and a queued stop can never be revived by resume_all.
            task.control.enqueue(Command::Resume)?;
        }
        Ok(())
    }
    pub fn cancel_all(&self) -> Result<(), Error> {
        for task in self.tasks.values().filter(|task| task.control.alive()) {
            task.control.enqueue(Command::Cancel)?;
        }
        Ok(())
    }
    pub fn values(&mut self) -> &mut crate::value::ValueGraph {
        &mut self.values
    }
    /// Synchronize a host timestamp before registering work, without sampling outside a frame.
    pub fn sync_time(&mut self, now: f64) -> Result<(), Error> {
        if !now.is_finite() || now < self.time {
            return Err(Error::InvalidTime);
        }
        self.time = now;
        Ok(())
    }
    /// Actual node/window retirement releases output closures immediately, including paused work.
    pub fn retire(&mut self, scope: &Scope) -> Result<(), Error> {
        // Scope numbers are local. A foreign scope can share the same numeric ID
        // and must never remove local tasks or retire the other runtime's owner.
        if !scope.0.runtime.ptr_eq(&Rc::downgrade(&self.identity)) {
            return Err(Error::ForeignScope);
        }
        scope.retire();
        self.remove_scope(scope.0.id);
        self.mailbox
            .retired_scopes
            .borrow_mut()
            .retain(|id| *id != scope.0.id);
        Ok(())
    }
    fn remove_task(&mut self, id: u64) {
        self.active.remove(&id);
        self.ready.remove(&id);
        if let Some(task) = self.tasks.remove(&id)
            && let Some(tasks) = self.scopes.get_mut(&task.control.scope_id)
        {
            tasks.remove(&id);
            if tasks.is_empty() {
                self.scopes.remove(&task.control.scope_id);
            }
        }
    }
    fn remove_scope(&mut self, id: u64) {
        if let Some(tasks) = self.scopes.remove(&id) {
            // Actual owner removal already releases its tasks synchronously. Their
            // queued IDs must leave too, otherwise an empty scope still demands a frame.
            self.mailbox
                .pending
                .borrow_mut()
                .retain(|id| !tasks.contains(id));
            self.mailbox
                .retired_tasks
                .borrow_mut()
                .retain(|id| !tasks.contains(id));
            for task in tasks {
                self.active.remove(&task);
                self.ready.remove(&task);
                self.tasks.remove(&task);
            }
        }
    }
    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }
}
