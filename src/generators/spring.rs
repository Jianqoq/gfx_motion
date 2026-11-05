use super::Sample;
use crate::{Error, finite};

/// `None` preserves the upstream distinction between omitted physics and time-defined springs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringOptions {
    /// Native completion ceiling. Omitted for upstream physics/rest semantics.
    pub max_duration: Option<f64>,
    pub stiffness: Option<f64>,
    pub damping: Option<f64>,
    pub mass: Option<f64>,
    pub duration: Option<f64>,
    pub bounce: Option<f64>,
    pub visual_duration: Option<f64>,
    pub velocity: f64,
    pub rest_speed: Option<f64>,
    pub rest_delta: Option<f64>,
}
impl SpringOptions {
    pub fn max_duration(mut self, ms: f64) -> Self {
        self.max_duration = Some(ms);
        self
    }
    pub fn stiffness(mut self, v: f64) -> Self {
        self.stiffness = Some(v);
        self
    }
    pub fn damping(mut self, v: f64) -> Self {
        self.damping = Some(v);
        self
    }
    pub fn mass(mut self, v: f64) -> Self {
        self.mass = Some(v);
        self
    }
    pub fn duration(mut self, ms: f64) -> Self {
        self.duration = Some(ms);
        self
    }
    /// Visual duration is in seconds, matching Motion's spring option.
    pub fn visual_duration(mut self, seconds: f64) -> Self {
        self.visual_duration = Some(seconds);
        self
    }
    pub fn bounce(mut self, v: f64) -> Self {
        self.bounce = Some(v);
        self
    }
    pub fn velocity(mut self, v: f64) -> Self {
        self.velocity = v;
        self
    }
    pub fn rest_speed(mut self, v: f64) -> Self {
        self.rest_speed = Some(v);
        self
    }
    pub fn rest_delta(mut self, v: f64) -> Self {
        self.rest_delta = Some(v);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Spring {
    options: SpringOptions,
    origin: f64,
    target: f64,
    velocity: f64,
    omega: f64,
    ratio: f64,
    time_defined: bool,
    duration: Option<f64>,
    rest_speed: f64,
    rest_delta: f64,
}
impl Spring {
    pub fn new(origin: f64, target: f64, options: SpringOptions) -> Result<Self, Error> {
        if options
            .max_duration
            .is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            return Err(Error::InvalidDuration);
        }
        finite(origin)?;
        finite(target)?;
        finite(options.velocity)?;
        for v in [options.rest_speed, options.rest_delta]
            .into_iter()
            .flatten()
        {
            if !v.is_finite() || v < 0.0 {
                return Err(Error::NonFinite);
            }
        }
        if options.duration.is_some_and(|d| !d.is_finite() || d < 0.0) {
            return Err(Error::InvalidDuration);
        }
        let valid = |v: Option<f64>, zero: bool| {
            v.filter(|v| v.is_finite() && if zero { *v >= 0.0 } else { *v > 0.0 })
        };
        let (stiffness, damping, mass) = (
            valid(options.stiffness, false),
            valid(options.damping, true),
            valid(options.mass, false),
        );
        let time_defined = stiffness.or(damping).or(mass).is_none()
            && (options.duration.is_some() || options.bounce.is_some());
        let (mut stiffness, mut damping, mass) = (
            stiffness.unwrap_or(100.0),
            damping.unwrap_or(10.0),
            mass.unwrap_or(1.0),
        );
        let mut duration = None;
        if time_defined {
            if let Some(visual) = options.visual_duration.filter(|v| *v != 0.0 && !v.is_nan()) {
                let ratio = bounce_ratio(
                    options
                        .bounce
                        .filter(|v| *v != 0.0 && !v.is_nan())
                        .unwrap_or(0.0),
                );
                let root = std::f64::consts::TAU / (visual * 1.2)
                    * overdamped_scale(ratio, std::f64::consts::TAU / 1.2);
                stiffness = root * root;
                damping = 2.0 * ratio * stiffness.sqrt();
            } else {
                let ms = options.duration.unwrap_or(800.0).clamp(10.0, 10_000.0);
                (stiffness, damping) = find_spring(ms / 1000.0, options.bounce.unwrap_or(0.3));
                duration = Some(ms);
            }
            if !stiffness.is_finite() || stiffness <= 0.0 || !damping.is_finite() || damping < 0.0 {
                (stiffness, damping) = (100.0, 10.0);
            }
        }
        let mut result = Self {
            options,
            origin,
            target,
            velocity: if time_defined {
                0.0
            } else {
                -options.velocity / 1000.0
            },
            omega: (stiffness / mass).sqrt() / 1000.0,
            ratio: damping / (2.0 * (stiffness * mass).sqrt()),
            time_defined,
            duration,
            rest_speed: 0.0,
            rest_delta: 0.0,
        };
        result.thresholds();
        Ok(result)
    }
    fn thresholds(&mut self) {
        let granular = (self.target - self.origin).abs() < 5.0;
        self.rest_speed = self
            .options
            .rest_speed
            .filter(|v| *v != 0.0)
            .unwrap_or(if granular { 0.01 } else { 2.0 });
        self.rest_delta = self
            .options
            .rest_delta
            .filter(|v| *v != 0.0)
            .unwrap_or(if granular { 0.005 } else { 0.5 });
    }
    /// Start a fresh local time axis from the current exact sample and velocity.
    pub fn retarget(&mut self, origin: f64, target: f64, velocity: f64) -> Result<(), Error> {
        finite(origin)?;
        finite(target)?;
        finite(velocity)?;
        self.origin = origin;
        self.target = target;
        self.velocity = if self.time_defined {
            0.0
        } else {
            -velocity / 1000.0
        };
        self.thresholds();
        Ok(())
    }
    pub fn sample(&self, t: f64) -> Sample {
        if self.options.max_duration.is_some_and(|end| t >= end) {
            return Sample {
                value: self.target,
                velocity: 0.0,
                done: true,
            };
        }
        let delta = self.target - self.origin;
        let decay = self.ratio * self.omega;
        let (value, velocity) = if self.ratio < 1.0 {
            let freq = self.omega * (1.0 - self.ratio * self.ratio).sqrt();
            let a = (self.velocity + decay * delta) / freq;
            let (sin, cos) = (freq * t).sin_cos();
            let env = (-decay * t).exp();
            (
                self.target - env * (a * sin + delta * cos),
                env * ((decay * a + delta * freq) * sin + (decay * delta - a * freq) * cos),
            )
        } else if self.ratio == 1.0 {
            let c = self.velocity + self.omega * delta;
            let env = (-self.omega * t).exp();
            (
                self.target - env * (delta + c * t),
                env * (self.omega * c * t - self.velocity),
            )
        } else {
            let freq = self.omega * (self.ratio * self.ratio - 1.0).sqrt();
            let slow = decay - freq;
            let fast = decay + freq;
            let limit = if freq < 1.0 || self.time_defined {
                f64::INFINITY
            } else {
                300.0 / freq
            };
            let at = |rate: f64| {
                if t > limit {
                    ((decay - rate) * limit - decay * t).exp()
                } else {
                    (-rate * t).exp()
                }
            };
            let p = (self.velocity + decay * delta) / freq;
            let s = (delta + p) / 2.0;
            let f = (delta - p) / 2.0;
            (
                self.target - s * at(slow) - f * at(fast),
                slow * s * at(slow) + fast * f * at(fast),
            )
        };
        let velocity = velocity * 1000.0;
        let done = self.duration.map_or_else(
            || velocity.abs() <= self.rest_speed && (self.target - value).abs() <= self.rest_delta,
            |duration| t >= duration,
        );
        Sample {
            value: if done { self.target } else { value },
            velocity,
            done,
        }
    }
    pub fn duration_ms(&self) -> Option<f64> {
        self.duration.map(|duration| {
            self.options
                .max_duration
                .map_or(duration, |cap| cap.min(duration))
        })
    }
    pub(crate) fn ceiling_ms(&self) -> Option<f64> {
        self.options.max_duration
    }
    pub fn target(&self) -> f64 {
        self.target
    }
    pub(crate) fn initial(&self) -> f64 {
        self.origin
    }
    pub(crate) fn mirrored(&self) -> Self {
        let mut result = self.clone();
        result
            .retarget(self.target, self.origin, -self.options.velocity)
            .expect("validated spring");
        result
    }
}
fn bounce_ratio(bounce: f64) -> f64 {
    // Rust's max discards a NaN operand; JS Math.max propagates it into the paired
    // physics fallback. Keep that upstream fallback rather than inventing damping.
    if bounce.is_nan() {
        return f64::NAN;
    }
    if bounce < 0.0 {
        1.0 / (1.0 + bounce).max(0.05)
    } else {
        (1.0 - bounce).max(0.05)
    }
}
fn root(envelope: impl Fn(f64) -> f64, derivative: impl Fn(f64) -> f64, initial: f64) -> f64 {
    let mut result = initial;
    for _ in 1..12 {
        result -= envelope(result) / derivative(result);
    }
    result
}
fn overdamped_scale(ratio: f64, critical: f64) -> f64 {
    if ratio <= 1.0 || ratio.is_nan() {
        return 1.0;
    }
    let r = (ratio * ratio - 1.0).sqrt();
    let (slow, fast) = (ratio - r, ratio + r);
    let target = 2.0 * r * (-critical).exp() * (1.0 + critical);
    root(
        |t| fast * (-slow * t).exp() - slow * (-fast * t).exp() - target,
        |t| (-fast * t).exp() - (-slow * t).exp(),
        critical,
    ) / critical
}
fn find_spring(duration: f64, bounce: f64) -> (f64, f64) {
    let ratio = bounce_ratio(bounce);
    let critical = if ratio < 1.0 {
        let envelope = |freq: f64| {
            0.001
                - (freq * ratio / (freq * (1.0 - ratio * ratio).sqrt()))
                    * (-freq * ratio * duration).exp()
        };
        root(
            envelope,
            |freq| {
                let e = ratio * ratio * freq * freq * duration;
                let f = (-freq * ratio * duration).exp();
                let g = freq * freq * (1.0 - ratio * ratio).sqrt();
                let factor = if -envelope(freq) + 0.001 > 0.0 {
                    -1.0
                } else {
                    1.0
                };
                factor * (-e) * f / g
            },
            5.0 / duration,
        )
    } else {
        root(
            |freq| -0.001 + (-freq * duration).exp() * (freq * duration + 1.0),
            |freq| (-freq * duration).exp() * (-freq * duration * duration),
            5.0 / duration,
        )
    };
    let freq = critical * overdamped_scale(ratio, critical * duration);
    let stiffness = freq * freq;
    (stiffness, ratio * 2.0 * stiffness.sqrt())
}
