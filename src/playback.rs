//! Clock-injected time control. A single resolver handles delay, repeats and direction.
use crate::{Error, Generator, Sample, finite};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repeat {
    #[default]
    Loop,
    Reverse,
    Mirror,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackState {
    #[default]
    Idle,
    Running,
    Paused,
    Finished,
    Stopped,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaybackOptions {
    /// The Runtime starts the track immediately unless explicitly constructed dormant.
    pub autoplay: bool,
    pub delay: f64,
    /// Additional iterations; `None` repeats forever.
    pub repeat: Option<u32>,
    pub repeat_delay: f64,
    pub repeat_type: Repeat,
}
impl Default for PlaybackOptions {
    fn default() -> Self {
        Self {
            autoplay: true,
            delay: 0.0,
            repeat: Some(0),
            repeat_delay: 0.0,
            repeat_type: Repeat::Loop,
        }
    }
}
impl PlaybackOptions {
    pub fn validate(self) -> Result<(), Error> {
        finite(self.delay)?;
        if !self.repeat_delay.is_finite() || self.repeat_delay < 0.0 {
            return Err(Error::InvalidDuration);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phase {
    pub time: f64,
    pub iteration: u64,
    pub mirrored: bool,
    pub delayed: bool,
    pub done: bool,
}
/// Resolve absolute content time. Interior repeat boundaries belong to the preceding iteration.
pub fn phase(time: f64, duration: f64, options: PlaybackOptions) -> Phase {
    if time < 0.0 {
        return Phase {
            time: 0.0,
            iteration: 0,
            mirrored: false,
            delayed: true,
            done: false,
        };
    }
    let total = total_duration(duration, options);
    let done = time >= total;
    let mut elapsed = time.min(total);
    let mut iteration = 0;
    if done && duration == 0.0 {
        // The last zero-length iteration shares a boundary with the preceding repeat delay.
        // Its own direction determines the terminal keyframe and the typed mixer definition.
        iteration = u64::from(options.repeat.unwrap_or(0));
    } else if options.repeat != Some(0) && duration.is_finite() {
        let cycle = duration + options.repeat_delay;
        if cycle > 0.0 {
            let progress = elapsed / cycle;
            let mut whole = progress.floor();
            let mut fraction = progress % 1.0;
            if fraction == 0.0 && progress >= 1.0 {
                fraction = 1.0;
                whole -= 1.0;
            }
            iteration = whole as u64;
            if iteration % 2 == 1 && options.repeat_type == Repeat::Reverse {
                fraction = 1.0 - fraction;
                fraction -= options.repeat_delay / cycle;
            }
            elapsed = fraction.clamp(0.0, 1.0) * cycle;
        }
    }
    Phase {
        time: elapsed.min(duration),
        iteration,
        mirrored: iteration % 2 == 1 && options.repeat_type == Repeat::Mirror,
        delayed: false,
        done,
    }
}
pub fn total_duration(duration: f64, options: PlaybackOptions) -> f64 {
    options.repeat.map_or(f64::INFINITY, |repeat| {
        (duration + options.repeat_delay) * (f64::from(repeat) + 1.0) - options.repeat_delay
    })
}

#[derive(Clone, Debug)]
pub struct Playback {
    generator: Generator,
    mirrored: Option<Generator>,
    options: PlaybackOptions,
    duration: f64,
    state: PlaybackState,
    anchor: f64,
    position: f64,
    speed: f64,
    last_timestamp: Option<f64>,
    current: Sample,
    current_phase: Phase,
}
impl Playback {
    pub fn new(generator: impl Into<Generator>, options: PlaybackOptions) -> Result<Self, Error> {
        options.validate()?;
        let generator = generator.into();
        let duration = generator.duration()?;
        if duration == 0.0 && options.repeat.is_none() {
            return Err(Error::InvalidDuration);
        }
        let mirrored = (options.repeat_type == Repeat::Mirror).then(|| generator.mirrored());
        let current = Sample {
            value: generator.initial(),
            velocity: 0.0,
            done: false,
        };
        Ok(Self {
            generator,
            mirrored,
            options,
            duration,
            state: PlaybackState::Idle,
            anchor: 0.0,
            position: 0.0,
            speed: 1.0,
            last_timestamp: None,
            current,
            current_phase: phase(0.0, duration, options),
        })
    }
    fn timestamp(&mut self, now: f64) -> Result<(), Error> {
        if !now.is_finite() || self.last_timestamp.is_some_and(|last| now < last) {
            return Err(Error::InvalidTime);
        }
        self.last_timestamp = Some(now);
        Ok(())
    }
    fn position_at(&self, now: f64) -> f64 {
        if self.state == PlaybackState::Running {
            self.position + (now - self.anchor) * self.speed
        } else {
            self.position
        }
    }
    fn rebase(&mut self, now: f64) -> Result<(), Error> {
        self.timestamp(now)?;
        self.position = self.position_at(now);
        self.anchor = now;
        Ok(())
    }
    pub fn play(&mut self, now: f64) -> Result<(), Error> {
        self.timestamp(now)?;
        if self.state == PlaybackState::Stopped {
            return Ok(());
        }
        if self.state == PlaybackState::Running {
            return Ok(());
        }
        if matches!(
            self.state,
            PlaybackState::Finished | PlaybackState::Cancelled
        ) {
            self.position = if self.speed >= 0.0 {
                0.0
            } else if self.total_duration().is_finite() {
                self.total_duration() + self.options.delay
            } else {
                // Unbounded runs can reverse from a finite playhead but have no far endpoint.
                self.position
            };
        }
        self.anchor = now;
        self.state = PlaybackState::Running;
        Ok(())
    }
    pub fn pause(&mut self, now: f64) -> Result<(), Error> {
        self.rebase(now)?;
        if self.state == PlaybackState::Running {
            self.state = PlaybackState::Paused;
        }
        Ok(())
    }
    /// Stop is terminal for this playback. Cancel resets its time and permits replay.
    pub fn stop(&mut self, now: f64) -> Result<(), Error> {
        self.rebase(now)?;
        self.state = PlaybackState::Stopped;
        Ok(())
    }
    pub fn cancel(&mut self) -> Result<(), Error> {
        // Stop is terminal, including when a caller subsequently cancels this handle.
        if self.state == PlaybackState::Stopped {
            return Ok(());
        }
        self.position = 0.0;
        // Motion cancel rewinds; native adapters retire a driver to freeze its output.
        self.current = Sample {
            value: self.generator.initial(),
            velocity: 0.0,
            done: false,
        };
        self.current_phase = phase(0.0, self.duration, self.options);
        self.state = PlaybackState::Cancelled;
        Ok(())
    }
    /// Reset a reusable spring driver without scheduling or publishing an old sample.
    pub fn jump(&mut self, value: f64, now: f64) -> Result<(), Error> {
        finite(value)?;
        if self.state == PlaybackState::Stopped {
            return Err(Error::Retired);
        }
        self.timestamp(now)?;
        let Generator::Spring(spring) = &mut self.generator else {
            return Err(Error::IncompatibleValues);
        };
        spring.retarget(value, value, 0.0)?;
        self.duration = 0.0;
        self.position = self.options.delay;
        self.anchor = now;
        self.current = Sample {
            value,
            velocity: 0.0,
            done: true,
        };
        self.current_phase = phase(0.0, self.duration, self.options);
        self.state = PlaybackState::Paused;
        Ok(())
    }
    pub fn set_speed(&mut self, speed: f64, now: f64) -> Result<(), Error> {
        finite(speed)?;
        self.rebase(now)?;
        self.speed = speed;
        Ok(())
    }
    /// Seek in content milliseconds (delay is excluded), preserving pause/play state.
    pub fn seek(&mut self, time: f64, now: f64) -> Result<Sample, Error> {
        finite(time)?;
        self.timestamp(now)?;
        let (sample, phase) = self.sample_phase_at(time)?;
        self.position = time + self.options.delay;
        self.anchor = now;
        self.current = sample;
        self.current_phase = phase;
        Ok(sample)
    }
    pub fn complete(&mut self, now: f64) -> Result<Sample, Error> {
        let time = if self.speed >= 0.0 {
            if !self.total_duration().is_finite() {
                return Err(Error::InvalidDuration);
            }
            self.total_duration()
        } else {
            0.0
        };
        let mut sample = self.seek(time, now)?;
        if self.speed < 0.0 {
            (sample, self.current_phase) = self.reverse_endpoint(sample);
        }
        // Root cause: reverse completion is at content time zero, whose forward phase
        // is not done. Explicit completion must still publish a terminal accepted sample.
        sample.done = true;
        self.current = sample;
        self.state = PlaybackState::Finished;
        Ok(sample)
    }
    pub fn tick(&mut self, now: f64) -> Result<Sample, Error> {
        self.timestamp(now)?;
        if self.state != PlaybackState::Running {
            return Ok(self.current);
        }
        let time = self.position_at(now) - self.options.delay;
        let (mut sample, mut phase) = self.sample_phase_at(time)?;
        if self.speed < 0.0 {
            sample.velocity *= -1.0;
            sample.done = time <= 0.0;
            if sample.done {
                (sample, phase) = self.reverse_endpoint(sample);
            }
        }
        if self.speed == 0.0 {
            sample.done = false;
            sample.velocity = 0.0;
        }
        if sample.done {
            // A late frame finishes at the endpoint, so subsequent reverse playback does
            // not spend the overshot wall-clock interval waiting beyond the last keyframe.
            self.position = if self.speed >= 0.0 {
                // An unbounded duration probe can still settle at a later frame.
                // Preserve that finite observed time instead of poisoning the playhead.
                self.total_duration().min(time) + self.options.delay
            } else {
                self.options.delay
            };
            self.anchor = now;
            self.state = PlaybackState::Finished;
        }
        self.current = sample;
        self.current_phase = phase;
        Ok(sample)
    }
    fn reverse_endpoint(&self, mut sample: Sample) -> (Sample, Phase) {
        if !matches!(self.generator, Generator::Inertia(_)) {
            sample.value = self.generator.initial();
            sample.velocity = 0.0;
        }
        (
            sample,
            Phase {
                time: 0.0,
                iteration: 0,
                mirrored: false,
                delayed: false,
                done: true,
            },
        )
    }
    /// Pure time lookup with respect to the playback clock; generators may cache inertia capture.
    pub fn sample_at(&mut self, time: f64) -> Result<Sample, Error> {
        self.sample_phase_at(time).map(|(sample, _)| sample)
    }
    fn sample_phase_at(&mut self, time: f64) -> Result<(Sample, Phase), Error> {
        finite(time)?;
        let phase = phase(time, self.duration, self.options);
        if phase.delayed {
            return Ok((
                Sample {
                    value: self.generator.initial(),
                    done: false,
                    velocity: 0.0,
                },
                phase,
            ));
        }
        let mut sample = if phase.mirrored {
            self.mirrored.as_mut().unwrap().sample(phase.time)?
        } else {
            self.generator.sample(phase.time)?
        };
        if phase.iteration % 2 == 1 && self.options.repeat_type == Repeat::Reverse {
            sample.velocity *= -1.0;
        }
        if phase.done
            && self.duration == 0.0
            && phase.iteration % 2 == 1
            && self.options.repeat_type != Repeat::Loop
            && !matches!(self.generator, Generator::Inertia(_))
        {
            // Sampling a zero-length keyframe generator at zero chooses its end. Motion
            // explicitly chooses the authored start when the terminal iteration is reversed.
            sample.value = self.generator.initial();
            sample.velocity = 0.0;
        }
        sample.done = if self.duration.is_finite() {
            phase.done
        } else {
            sample.done
        };
        Ok((sample, phase))
    }
    /// Redirect a physics spring from its exact current position and analytical velocity.
    pub fn retarget(&mut self, target: f64, now: f64) -> Result<(), Error> {
        if self.state == PlaybackState::Stopped {
            return Err(Error::Retired);
        }
        finite(target)?;
        let mut candidate = self.clone();
        let sample = candidate.tick(now)?;
        let Generator::Spring(spring) = &mut candidate.generator else {
            return Err(Error::IncompatibleValues);
        };
        spring.retarget(sample.value, target, sample.velocity)?;
        candidate.duration = candidate.generator.duration()?;
        candidate.mirrored = (candidate.options.repeat_type == Repeat::Mirror)
            .then(|| candidate.generator.mirrored());
        // A retarget starts a new transition. Applying its signed delay at the clock
        // origin preserves the held value (positive) or initial catch-up (negative).
        candidate.position = 0.0;
        candidate.anchor = now;
        candidate.state = PlaybackState::Running;
        *self = candidate;
        Ok(())
    }
    pub fn state(&self) -> PlaybackState {
        self.state
    }
    pub fn options(&self) -> PlaybackOptions {
        self.options
    }
    pub fn current(&self) -> Sample {
        self.current
    }
    /// Phase of the current sample, retained across paused/terminal retries. Native typed
    /// mixers need the generator definition's direction, which cannot be inferred from velocity.
    pub fn current_phase(&self) -> Phase {
        self.current_phase
    }
    pub fn duration(&self) -> f64 {
        self.duration
    }
    pub fn total_duration(&self) -> f64 {
        total_duration(self.duration, self.options)
    }
    pub fn time(&self, now: f64) -> f64 {
        self.position_at(now) - self.options.delay
    }
    pub fn speed(&self) -> f64 {
        self.speed
    }
    pub fn delay_remaining(&self, now: f64) -> f64 {
        (-self.time(now)).max(0.0)
    }
}
