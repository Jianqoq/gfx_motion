use super::{Sample, Spring, SpringOptions};
use crate::{Error, finite};

#[derive(Clone, Copy, Debug)]
pub struct InertiaOptions {
    pub velocity: f64,
    pub power: f64,
    pub time_constant: f64,
    pub bounce_damping: f64,
    pub bounce_stiffness: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub rest_delta: f64,
    pub rest_speed: Option<f64>,
    pub modify_target: Option<fn(f64) -> f64>,
}
impl Default for InertiaOptions {
    fn default() -> Self {
        Self {
            velocity: 0.0,
            power: 0.8,
            time_constant: 325.0,
            bounce_damping: 10.0,
            bounce_stiffness: 500.0,
            min: None,
            max: None,
            rest_delta: 0.5,
            rest_speed: None,
            modify_target: None,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Inertia {
    options: InertiaOptions,
    origin: f64,
    target: f64,
    amplitude: f64,
    bounce: Option<(f64, Spring)>,
}
impl Inertia {
    pub(crate) fn initial(&self) -> f64 {
        self.origin
    }
    pub fn new(origin: f64, options: InertiaOptions) -> Result<Self, Error> {
        Self::build(origin, options, None)
    }
    /// A host may resolve a captured target modifier once at release, then discard it.
    /// The generator remains deterministic and retains no callback or host resource.
    pub fn with_resolved_target(
        origin: f64,
        mut options: InertiaOptions,
        target: f64,
    ) -> Result<Self, Error> {
        options.modify_target = None;
        Self::build(origin, options, Some(target))
    }
    fn build(
        origin: f64,
        options: InertiaOptions,
        resolved_target: Option<f64>,
    ) -> Result<Self, Error> {
        for v in [
            origin,
            options.velocity,
            options.power,
            options.time_constant,
            options.rest_delta,
        ] {
            finite(v)?;
        }
        // Reject latent invalid bounce options before a later frame captures a boundary.
        Spring::new(
            origin,
            origin,
            SpringOptions {
                rest_speed: options.rest_speed,
                ..Default::default()
            },
        )?;
        if options.time_constant <= 0.0 || options.rest_delta < 0.0 {
            return Err(Error::InvalidDuration);
        }
        if options
            .min
            .into_iter()
            .chain(options.max)
            .any(|v| !v.is_finite())
            || options.min.zip(options.max).is_some_and(|(a, b)| a > b)
        {
            return Err(Error::InvalidBounds);
        }
        let ideal = origin + options.power * options.velocity;
        let target =
            resolved_target.unwrap_or_else(|| options.modify_target.map_or(ideal, |f| f(ideal)));
        finite(target)?;
        let amplitude = finite(target - origin)?;
        // Boundary capture creates a spring with the friction curve's velocity.
        // Validate its maximum at construction, before an accepted track can panic
        // on a later crossing despite every authored option being finite.
        finite(amplitude / options.time_constant * 1000.0)?;
        let mut result = Self {
            options,
            origin,
            target,
            amplitude,
            bounce: None,
        };
        result.catch_boundary(0.0, origin)?;
        Ok(result)
    }
    fn catch_boundary(&mut self, t: f64, value: f64) -> Result<(), Error> {
        let out = self.options.min.is_some_and(|v| value < v)
            || self.options.max.is_some_and(|v| value > v);
        if !out {
            return Ok(());
        }
        let boundary = match (self.options.min, self.options.max) {
            (Some(a), Some(b)) => {
                if (a - value).abs() < (b - value).abs() {
                    a
                } else {
                    b
                }
            }
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => unreachable!(),
        };
        let options = SpringOptions::default()
            .stiffness(self.options.bounce_stiffness)
            .damping(self.options.bounce_damping)
            .velocity(
                self.amplitude * (-t / self.options.time_constant).exp()
                    / self.options.time_constant
                    * 1000.0,
            )
            .rest_delta(self.options.rest_delta);
        let options = SpringOptions {
            rest_speed: self.options.rest_speed,
            ..options
        };
        self.bounce = Some((t, Spring::new(value, boundary, options)?));
        Ok(())
    }
    /// Boundary capture follows Motion: the first sampled crossing seeds the bounce spring.
    /// Seek-before-capture still reads the original friction curve.
    pub fn sample(&mut self, t: f64) -> Sample {
        if let Some((start, spring)) = &self.bounce
            && t >= *start
        {
            return spring.sample(t - start);
        }
        let delta = -self.amplitude * (-t / self.options.time_constant).exp();
        let done = delta.abs() <= self.options.rest_delta;
        let value = if done {
            self.target
        } else if t == 0.0 {
            self.origin
        } else {
            self.target + delta
        };
        if self.bounce.is_none() {
            // Construction validates every option used to create a boundary spring.
            self.catch_boundary(t, value)
                .expect("validated inertia bounce");
            if let Some((start, spring)) = &self.bounce {
                return spring.sample(t - start);
            }
        }
        Sample {
            value,
            velocity: -delta / self.options.time_constant * 1000.0,
            done,
        }
    }
}
