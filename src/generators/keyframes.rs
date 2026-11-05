use super::Sample;
use crate::{Ease, Error, finite, interpolate::mix_number};

#[derive(Clone, Debug)]
pub struct Keyframes {
    values: Vec<f64>,
    times: Vec<f64>,
    ease: Vec<Ease>,
    duration: f64,
}
impl Keyframes {
    pub(crate) fn parts(&self) -> (&[f64], &[f64], &[Ease]) {
        (&self.values, &self.times, &self.ease)
    }
    pub fn new(values: impl IntoIterator<Item = f64>, duration_ms: f64) -> Result<Self, Error> {
        let values: Vec<_> = values.into_iter().collect();
        if values.len() < 2 || !values.iter().all(|v| v.is_finite()) {
            return Err(Error::InvalidKeyframes);
        }
        if !duration_ms.is_finite() || duration_ms < 0.0 {
            return Err(Error::InvalidDuration);
        }
        let n = values.len() - 1;
        Ok(Self {
            times: (0..=n).map(|i| i as f64 / n as f64).collect(),
            ease: vec![Ease::default(); n],
            values,
            duration: duration_ms,
        })
    }
    /// Like Motion, an offsets array with a different length uses evenly spaced offsets.
    pub fn times(mut self, times: impl IntoIterator<Item = f64>) -> Result<Self, Error> {
        let times: Vec<_> = times.into_iter().collect();
        if times.len() != self.values.len() {
            return Ok(self);
        }
        if !times
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
            || times.windows(2).any(|w| w[0] > w[1])
        {
            return Err(Error::InvalidKeyframes);
        }
        self.times = times;
        Ok(self)
    }
    pub fn easing(mut self, ease: Ease) -> Result<Self, Error> {
        ease.validate()?;
        self.ease.fill(ease);
        Ok(self)
    }
    pub fn segment_easing(mut self, ease: impl IntoIterator<Item = Ease>) -> Result<Self, Error> {
        let ease: Vec<_> = ease.into_iter().collect();
        if ease.len() != self.values.len() - 1 {
            return Err(Error::InvalidEasing);
        }
        for e in &ease {
            e.validate()?;
        }
        self.ease = ease;
        Ok(self)
    }
    pub fn sample(&self, time_ms: f64) -> Result<Sample, Error> {
        finite(time_ms)?;
        let p = if self.duration > 0.0 {
            time_ms / self.duration
        } else {
            1.0
        };
        let value = self.at(p)?;
        let delta = 5.0f64.min(time_ms.max(0.0));
        let velocity = if delta > 0.0 && time_ms < self.duration {
            (value - self.at((time_ms - delta) / self.duration)?) * 1000.0 / delta
        } else {
            0.0
        };
        Ok(Sample {
            value,
            velocity,
            done: time_ms >= self.duration,
        })
    }
    pub fn duration_ms(&self) -> f64 {
        self.duration
    }
    pub(crate) fn initial(&self) -> f64 {
        self.values[0]
    }
    pub fn at(&self, p: f64) -> Result<f64, Error> {
        finite(p)?;
        let p = p.clamp(self.times[0], *self.times.last().unwrap());
        let i = self.times[1..self.times.len() - 1].partition_point(|t| *t <= p);
        let span = self.times[i + 1] - self.times[i];
        let local = if span == 0.0 {
            1.0
        } else {
            (p - self.times[i]) / span
        };
        finite(mix_number(
            self.values[i],
            self.values[i + 1],
            self.ease[i].sample(local)?,
        ))
    }
    pub(crate) fn mirrored(&self) -> Self {
        let mut result = self.clone();
        result.values.reverse();
        // Mirror restarts the same easing from the opposite endpoint; reverse reverses time.
        result
    }
}
