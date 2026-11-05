use super::curve::Curve;
use crate::{Ease, Error, Generator, PlaybackOptions, Repeat, Spring, SpringOptions, finite};

/// Timing compiled into a clip. Playback controls, including autoplay, belong to its group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentTiming {
    pub delay: f64,
    pub repeat: Option<u32>,
    pub repeat_delay: f64,
    pub repeat_type: Repeat,
}
impl Default for SegmentTiming {
    fn default() -> Self {
        Self {
            delay: 0.0,
            repeat: Some(0),
            repeat_delay: 0.0,
            repeat_type: Repeat::Loop,
        }
    }
}
impl SegmentTiming {
    fn validate(self) -> Result<(), Error> {
        PlaybackOptions {
            delay: self.delay,
            repeat: self.repeat,
            repeat_delay: self.repeat_delay,
            repeat_type: self.repeat_type,
            autoplay: true,
        }
        .validate()
    }
}

#[derive(Clone, Debug)]
pub struct SegmentOptions {
    pub duration: f64,
    pub times: Option<Vec<f64>>,
    pub easing: Vec<Ease>,
    pub spring: Option<SpringOptions>,
    pub timing: SegmentTiming,
}
impl Default for SegmentOptions {
    fn default() -> Self {
        Self {
            duration: 300.0,
            times: None,
            easing: vec![Ease::EaseOut],
            spring: None,
            timing: SegmentTiming::default(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct ValueSegment {
    pub track: u64,
    pub values: Vec<Option<f64>>,
    pub options: SegmentOptions,
}

pub(super) struct Prepared {
    pub values: Vec<Option<f64>>,
    pub times: Vec<f64>,
    pub ease: Vec<Curve>,
    pub duration: f64,
}
impl Prepared {
    pub fn keyframes(
        mut values: Vec<Option<f64>>,
        options: &SegmentOptions,
    ) -> Result<Self, Error> {
        if values.is_empty() || values.iter().flatten().any(|value| !value.is_finite()) {
            return Err(Error::InvalidKeyframes);
        }
        let mut times = options.times.clone().unwrap_or_else(|| {
            let last = (values.len() - 1).max(1) as f64;
            (0..values.len()).map(|index| index as f64 / last).collect()
        });
        if times == [0.0] {
            times.push(1.0);
        }
        if values.len() == 1 {
            values.insert(0, None);
        }
        if times.len() != values.len()
            || times
                .iter()
                .any(|t| !t.is_finite() || !(0.0..=1.0).contains(t))
            || times.windows(2).any(|pair| pair[0] > pair[1])
        {
            return Err(Error::InvalidKeyframes);
        }
        let mut duration = finite(options.duration)? / 1000.0;
        if duration < 0.0 {
            return Err(Error::InvalidDuration);
        }
        if options.easing.is_empty() {
            return Err(Error::InvalidEasing);
        }
        for ease in &options.easing {
            ease.validate()?;
        }
        let mut ease: Vec<_> = options.easing.iter().copied().map(Curve::Ease).collect();
        if values.len() == 2
            && let Some(physics) = options.spring
        {
            let scale = match (values[0], values[1]) {
                (Some(a), Some(b)) => finite(b - a)?.abs(),
                _ => 100.0,
            };
            let generator: Generator = Spring::new(0.0, scale, physics)?.into();
            let milliseconds = generator.duration()?.min(20_000.0);
            duration = milliseconds / 1000.0;
            ease = vec![Curve::Generated {
                generator: Box::new(generator),
                duration: milliseconds,
                origin: 0.0,
                scale,
            }];
        }
        Ok(Self {
            values,
            times,
            ease,
            duration,
        })
    }
    pub fn generator(mut generator: Generator) -> Result<Self, Error> {
        let duration = if matches!(generator, Generator::Keyframes(_) | Generator::Timeline(_)) {
            generator.duration()?
        } else {
            generator.duration()?.min(20_000.0)
        };
        let (values, times, ease) = match &generator {
            Generator::Keyframes(keyframes) => {
                let (values, times, ease) = keyframes.parts();
                (
                    values.iter().copied().map(Some).collect(),
                    times.to_vec(),
                    ease.iter().copied().map(Curve::Ease).collect(),
                )
            }
            Generator::Timeline(track) => (
                track.knots.iter().map(|knot| knot.value).collect(),
                track.knots.iter().map(|knot| knot.at).collect(),
                track.knots.iter().map(|knot| knot.curve.clone()).collect(),
            ),
            _ => {
                let origin = generator.initial();
                // Generated easing reuses the duration probe's generator, including inertia capture.
                for time in (0..20_000).step_by(50) {
                    if f64::from(time) >= duration {
                        break;
                    }
                    generator.sample(f64::from(time))?;
                }
                let target = if let Generator::Spring(spring) = &generator {
                    spring.target()
                } else {
                    generator.sample(duration)?.value
                };
                let scale = finite(target - origin)?;
                (
                    vec![Some(origin), Some(target)],
                    vec![0.0, 1.0],
                    vec![Curve::Generated {
                        generator: Box::new(generator),
                        duration,
                        origin,
                        scale,
                    }],
                )
            }
        };
        Ok(Self {
            values,
            times,
            ease,
            duration: duration / 1000.0,
        })
    }
    pub fn repeated(mut self, options: SegmentTiming) -> Result<Self, Error> {
        options.validate()?;
        if let Some(repeat) = options.repeat.filter(|repeat| *repeat > 0 && *repeat < 20) {
            let delay = options.repeat_delay / 1000.0;
            let delay_units = if self.duration > 0.0 {
                delay / self.duration
            } else {
                0.0
            };
            finite(delay_units)?;
            let (values, times, ease) =
                (self.values.clone(), self.times.clone(), self.ease.clone());
            let mut flipped_values = values.clone();
            flipped_values.reverse();
            let flipped_ease: Vec<_> = if options.repeat_type == Repeat::Reverse {
                ease.iter().rev().map(Curve::reverse_function).collect()
            } else {
                ease.clone()
            };
            for iteration in 1..=repeat {
                let flipped = options.repeat_type != Repeat::Loop && iteration % 2 == 1;
                let iter_values = if flipped { &flipped_values } else { &values };
                let iter_ease = if flipped { &flipped_ease } else { &ease };
                let start = f64::from(iteration) * (1.0 + delay_units);
                if delay_units > 0.0 {
                    self.values.push(*self.values.last().unwrap());
                    self.times.push(start);
                    self.ease.push(Curve::Ease(Ease::Linear));
                }
                self.values.extend(iter_values);
                for (index, &time) in times.iter().enumerate() {
                    self.times.push(time + start);
                    self.ease.push(if index == 0 {
                        Curve::Ease(Ease::Linear)
                    } else {
                        iter_ease[(index - 1) % iter_ease.len()].clone()
                    });
                }
            }
            let divisor = f64::from(repeat + 1) + f64::from(repeat) * delay_units;
            for time in &mut self.times {
                *time /= divisor;
            }
            self.duration =
                finite(self.duration * f64::from(repeat + 1) + delay * f64::from(repeat))?;
        }
        // Upstream ignores segment repeats >=20 and infinity to avoid unbounded keyframe arrays.
        Ok(self)
    }
}
