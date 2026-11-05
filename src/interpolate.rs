//! Numeric, color and range interpolation. Parsing and environment measurement belong to hosts.
use crate::{Ease, Error, finite};

pub fn mix_number(from: f64, to: f64, p: f64) -> f64 {
    from * (1.0 - p) + to * p
}

pub fn progress(from: f64, to: f64, value: f64) -> f64 {
    if from == to {
        1.0
    } else {
        (value - from) / (to - from)
    }
}
pub fn wrap(min: f64, max: f64, value: f64) -> f64 {
    let range = max - min;
    if range == 0.0 {
        min
    } else {
        ((value - min) % range + range) % range + min
    }
}

/// Straight RGBA in Motion's native color domain (RGB 0..255, alpha 0..1).
/// Motion uses squared-channel RGB mixing. A renderer may expose a distinct premultiplied API.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}
impl Color {
    pub fn mix(self, to: Self, p: f64) -> Result<Self, Error> {
        finite(p)?;
        if ![
            self.red, self.green, self.blue, self.alpha, to.red, to.green, to.blue, to.alpha,
        ]
        .iter()
        .all(|v| v.is_finite())
        {
            return Err(Error::NonFinite);
        }
        let channel = |a: f64, b: f64| {
            // Normalize before squaring: finite equal large channels otherwise produce
            // infinity - infinity, which max(0) silently turns into a black channel.
            let scale = a.abs().max(b.abs());
            if scale == 0.0 {
                return Ok(0.0);
            }
            let (a, b) = (a / scale, b / scale);
            finite((a * a + p * (b * b - a * a)).max(0.0).sqrt() * scale)
        };
        Ok(Self {
            red: channel(self.red, to.red)?,
            green: channel(self.green, to.green)?,
            blue: channel(self.blue, to.blue)?,
            alpha: finite(mix_number(self.alpha, to.alpha, p))?,
        })
    }
}

/// A validated keyframe domain, reusable with reactive or non-numeric host payloads.
/// Sampling keeps all time and interpolation arithmetic in Motion's f64 domain.
#[derive(Clone, Debug)]
pub struct InterpolationRange {
    input: Vec<f64>,
    reversed: bool,
    zero_delta: bool,
    clamp: bool,
}

/// Payload indices refer to the original input order, including descending domains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeSample {
    pub from: usize,
    pub to: usize,
    pub progress: f64,
}

impl InterpolationRange {
    pub fn new(input: impl IntoIterator<Item = f64>) -> Result<Self, Error> {
        let mut input: Vec<_> = input.into_iter().collect();
        if input.is_empty() || input.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidKeyframes);
        }
        // Motion detects its initial step before reversing a descending domain.
        let zero_delta = input.len() > 1 && input[0] == input[1];
        let reversed = input[0] > *input.last().unwrap();
        if reversed {
            input.reverse();
        }
        if input.windows(2).any(|w| w[0] > w[1]) {
            return Err(Error::InvalidKeyframes);
        }
        Ok(Self {
            input,
            reversed,
            zero_delta,
            clamp: true,
        })
    }

    pub fn clamp(mut self, clamp: bool) -> Self {
        self.clamp = clamp;
        self
    }

    pub fn sample(&self, mut value: f64) -> Result<RangeSample, Error> {
        finite(value)?;
        let index = |i| {
            if self.reversed {
                self.input.len() - 1 - i
            } else {
                i
            }
        };
        if self.input.len() == 1 {
            return Ok(RangeSample {
                from: 0,
                to: 0,
                progress: 0.0,
            });
        }
        if self.clamp {
            value = value.clamp(self.input[0], *self.input.last().unwrap());
        }
        if self.zero_delta && value < self.input[0] {
            return Ok(RangeSample {
                from: index(0),
                to: index(0),
                progress: 0.0,
            });
        }
        let i = self.input[1..self.input.len() - 1].partition_point(|v| *v <= value);
        Ok(RangeSample {
            from: index(i),
            to: index(i + 1),
            progress: progress(self.input[i], self.input[i + 1], value),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Interpolator {
    range: InterpolationRange,
    output: Vec<f64>,
    ease: Ease,
}
impl Interpolator {
    pub fn new(
        input: impl IntoIterator<Item = f64>,
        output: impl IntoIterator<Item = f64>,
    ) -> Result<Self, Error> {
        let range = InterpolationRange::new(input)?;
        let output: Vec<_> = output.into_iter().collect();
        if range.input.len() != output.len() || output.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidKeyframes);
        }
        Ok(Self {
            range,
            output,
            ease: Ease::Linear,
        })
    }
    pub fn clamp(mut self, clamp: bool) -> Self {
        self.range.clamp = clamp;
        self
    }
    pub fn easing(mut self, ease: Ease) -> Result<Self, Error> {
        ease.validate()?;
        self.ease = ease;
        Ok(self)
    }
    pub fn sample(&self, value: f64) -> Result<f64, Error> {
        let sample = self.range.sample(value)?;
        if sample.from == sample.to {
            return Ok(self.output[sample.from]);
        }
        finite(mix_number(
            self.output[sample.from],
            self.output[sample.to],
            self.ease.sample(sample.progress)?,
        ))
    }
}
