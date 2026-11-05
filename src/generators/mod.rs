//! Absolute-time generators: sampling never integrates the preceding frame's rounded output.
mod inertia;
mod keyframes;
mod spring;
use crate::Error;
pub use inertia::{Inertia, InertiaOptions};
pub use keyframes::Keyframes;
pub use spring::{Spring, SpringOptions};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub value: f64,
    pub velocity: f64,
    pub done: bool,
}

#[derive(Clone, Debug)]
pub enum Generator {
    Keyframes(Keyframes),
    Spring(Spring),
    Inertia(Inertia),
    Timeline(Box<crate::timeline::TimelineTrack>),
}
impl Generator {
    pub fn initial(&self) -> f64 {
        match self {
            Self::Keyframes(g) => g.initial(),
            Self::Spring(g) => g.initial(),
            Self::Inertia(g) => g.initial(),
            Self::Timeline(g) => g.initial(),
        }
    }
    pub fn sample(&mut self, time_ms: f64) -> Result<Sample, Error> {
        if !time_ms.is_finite() || time_ms < 0.0 {
            return Err(Error::InvalidTime);
        }
        let sample = match self {
            Self::Keyframes(g) => g.sample(time_ms)?,
            Self::Spring(g) => g.sample(time_ms),
            Self::Inertia(g) => g.sample(time_ms),
            Self::Timeline(g) => g.sample(time_ms)?,
        };
        if !sample.value.is_finite() || !sample.velocity.is_finite() {
            return Err(Error::NonFinite);
        }
        Ok(sample)
    }
    pub fn duration(&self) -> Result<f64, Error> {
        if let Self::Timeline(g) = self {
            return Ok(g.duration_ms());
        }
        if let Self::Keyframes(g) = self {
            return Ok(g.duration_ms());
        }
        if let Self::Spring(g) = self
            && let Some(duration) = g.duration_ms()
        {
            return Ok(duration);
        }
        // Upstream resolves unknown durations on 50ms steps, with a strict 20s ceiling.
        let ceiling = if let Self::Spring(spring) = self {
            spring.ceiling_ms()
        } else {
            None
        };
        let mut probe = self.clone();
        for t in (0..20_000).step_by(50) {
            // Native ceilings are exact deadlines, even between upstream's 50ms probes.
            let time = ceiling.map_or(f64::from(t), |cap| f64::from(t).min(cap));
            if probe.sample(time)?.done {
                return Ok(time);
            }
        }
        // The upstream probe limit means unknown duration, not an override of a
        // native caller's explicit, finite deadline beyond that limit.
        Ok(ceiling.unwrap_or(f64::INFINITY))
    }
    pub fn mirrored(&self) -> Self {
        match self {
            Self::Keyframes(g) => Self::Keyframes(g.mirrored()),
            Self::Spring(g) => Self::Spring(g.mirrored()),
            Self::Inertia(g) => Self::Inertia(g.clone()),
            Self::Timeline(g) => Self::Timeline(Box::new(g.mirrored())),
        }
    }
}
impl From<Spring> for Generator {
    fn from(g: Spring) -> Self {
        Self::Spring(g)
    }
}
impl From<Keyframes> for Generator {
    fn from(g: Keyframes) -> Self {
        Self::Keyframes(g)
    }
}
impl From<Inertia> for Generator {
    fn from(g: Inertia) -> Self {
        Self::Inertia(g)
    }
}
impl From<crate::timeline::TimelineTrack> for Generator {
    fn from(track: crate::timeline::TimelineTrack) -> Self {
        Self::Timeline(Box::new(track))
    }
}
