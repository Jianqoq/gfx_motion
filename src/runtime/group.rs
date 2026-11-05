//! Group controls retain weak track handles; the existing scope and Playback own execution.
use super::*;
use crate::{finite, timeline::Sequence};
use std::cell::OnceCell;

struct Completion {
    members: OnceCell<Vec<AnimationHandle>>,
    delivered: RefCell<Option<Vec<u64>>>,
    callback: Box<dyn Fn()>,
}
impl Completion {
    fn finish(&self, index: usize) {
        let Some(members) = self.members.get() else {
            return;
        };
        let Some(control) = members[index].0.upgrade().filter(|control| control.alive()) else {
            return;
        };
        if self
            .delivered
            .borrow()
            .as_ref()
            .is_some_and(|epochs| epochs[index] == control.run.get())
        {
            return;
        }
        if !members.iter().all(finished) {
            return;
        }
        let epochs: Option<Vec<_>> = members
            .iter()
            .map(|handle| handle.0.upgrade().map(|control| control.run.get()))
            .collect();
        let Some(epochs) = epochs else {
            return;
        };
        {
            let mut delivered = self.delivered.borrow_mut();
            *delivered = Some(epochs);
        }
        // User callbacks can queue another run or retire the owner; no join borrow survives.
        (self.callback)();
    }
}
fn finished(handle: &AnimationHandle) -> bool {
    // Commands queued by callbacks belong to the next finite frame snapshot. They do not
    // revoke terminal outputs already accepted in this run; actual retirement is immediate.
    handle.state() == Some(PlaybackState::Finished)
        && handle.current().is_some_and(|sample| sample.done)
}
#[derive(Clone)]
pub struct AnimationGroup {
    members: Vec<AnimationHandle>,
    duration: f64,
}
impl AnimationGroup {
    pub fn handles(&self) -> &[AnimationHandle] {
        &self.members
    }
    pub fn duration_ms(&self) -> f64 {
        self.duration
    }
    pub fn is_alive(&self) -> bool {
        self.members.iter().any(AnimationHandle::is_alive)
    }
    pub fn is_finished(&self) -> bool {
        self.members.iter().all(finished)
    }
    pub fn has_pending(&self) -> bool {
        self.members.iter().any(AnimationHandle::has_pending)
    }
    fn command(
        &self,
        command: impl Fn(&AnimationHandle) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut accepted = false;
        for member in &self.members {
            if !member.is_alive() {
                continue;
            }
            match command(member) {
                Ok(()) => accepted = true,
                Err(Error::Retired) => {}
                Err(error) => return Err(error),
            }
        }
        if accepted {
            Ok(())
        } else {
            Err(Error::Retired)
        }
    }
    pub fn play(&self) -> Result<(), Error> {
        self.command(AnimationHandle::play)
    }
    pub fn pause(&self) -> Result<(), Error> {
        self.command(AnimationHandle::pause)
    }
    pub fn stop(&self) -> Result<(), Error> {
        self.command(AnimationHandle::stop)
    }
    pub fn cancel(&self) -> Result<(), Error> {
        self.command(AnimationHandle::cancel)
    }
    pub fn complete(&self) -> Result<(), Error> {
        if !self.duration.is_finite() {
            return Err(Error::InvalidDuration);
        }
        self.command(AnimationHandle::complete)
    }
    pub fn seek(&self, time: f64) -> Result<(), Error> {
        finite(time)?;
        self.command(|handle| handle.seek(time))
    }
    pub fn set_speed(&self, speed: f64) -> Result<(), Error> {
        finite(speed)?;
        self.command(|handle| handle.set_speed(speed))
    }
    pub fn retire(&self) {
        for member in &self.members {
            member.retire();
        }
    }
}
impl Runtime {
    pub fn animate_sequence(
        &mut self,
        scope: &Scope,
        sequence: &Sequence,
        bindings: &BTreeMap<u64, MotionValue>,
        options: PlaybackOptions,
        complete: Option<Box<dyn Fn()>>,
    ) -> Result<AnimationGroup, Error> {
        if !scope.is_alive() {
            return Err(Error::Retired);
        }
        if !scope.0.runtime.ptr_eq(&Rc::downgrade(&self.identity)) {
            return Err(Error::ForeignScope);
        }
        options.validate()?;
        let mut inputs = BTreeSet::new();
        let mut initial = BTreeMap::new();
        for key in sequence.track_ids() {
            let value = bindings.get(&key).ok_or(Error::MissingBinding)?;
            if !value.is_alive() {
                return Err(Error::Retired);
            }
            if !inputs.insert(value.identity()) {
                return Err(Error::DuplicateBinding);
            }
            initial.insert(key, value.get());
        }
        if inputs.is_empty() {
            return Err(Error::InvalidKeyframes);
        }
        let tracks = sequence.compile(&initial)?;
        let prepared: Result<Vec<_>, Error> = tracks
            .into_iter()
            .map(|(key, track)| Ok((bindings[&key].clone(), Playback::new(track, options)?)))
            .collect();
        let prepared = prepared?;
        let duration = prepared[0].1.total_duration();
        let completion = complete.map(|callback| {
            Rc::new(Completion {
                members: OnceCell::new(),
                delivered: RefCell::default(),
                callback,
            })
        });
        let mut members = Vec::with_capacity(prepared.len());
        let result = (|| {
            for (index, (value, playback)) in prepared.into_iter().enumerate() {
                let weak = value.downgrade();
                let joined = completion.clone();
                let handle = self.register_playback(
                    scope,
                    playback,
                    move |sample, time| {
                        if let Some(value) = weak.upgrade() {
                            value.set(sample.value, time)?;
                        }
                        Ok(())
                    },
                    joined.map(|joined| Box::new(move || joined.finish(index)) as Box<dyn Fn()>),
                )?;
                // Include this task before attachment: a reentrant failure must roll it back too.
                members.push(handle.clone());
                self.claim_value(&value, &handle)?;
            }
            Ok(())
        })();
        if let Err(error) = result {
            for handle in &members {
                if let Some(control) = handle.0.upgrade() {
                    self.remove_task(control.id);
                }
            }
            return Err(error);
        }
        if let Some(completion) = completion {
            assert!(
                completion.members.set(members.clone()).is_ok(),
                "sequence members initialize once"
            );
        }
        Ok(AnimationGroup { members, duration })
    }
}
