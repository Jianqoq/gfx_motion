use crate::{Ease, Error, Generator, finite};

/// Sequence springs become normalized easing functions before tracks are merged.
#[derive(Clone, Debug)]
pub(super) enum Curve {
    Ease(Ease),
    Generated {
        generator: Box<Generator>,
        duration: f64,
        origin: f64,
        scale: f64,
    },
    Reversed(Box<Curve>),
}
impl Curve {
    pub fn sample(&mut self, p: f64) -> Result<f64, Error> {
        match self {
            Self::Ease(ease) => ease.sample(p),
            Self::Generated {
                generator,
                duration,
                origin,
                scale,
            } => {
                if *scale == 0.0 {
                    return Ok(p);
                }
                finite((generator.sample(*duration * p)?.value - *origin) / *scale)
            }
            Self::Reversed(curve) => finite(1.0 - curve.sample(1.0 - p)?),
        }
    }
    pub fn reverse_function(&self) -> Self {
        match self {
            Self::Ease(Ease::Custom(_)) | Self::Generated { .. } | Self::Reversed(_) => {
                Self::Reversed(Box::new(self.clone()))
            }
            // Named easings remain names until the final keyframe generator resolves them.
            Self::Ease(_) => self.clone(),
        }
    }
}
