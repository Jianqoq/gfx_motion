//! Typed native equivalents of Motion's projection scale correctors.
use super::Box2;
use crate::{Error, finite, interpolate::mix_number};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radius {
    Pixels(f64),
    Percent(f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorrectedRadius {
    pub x_percent: f64,
    pub y_percent: f64,
}
impl Radius {
    pub fn mix(self, lead: Self, p: f64) -> Result<Self, Error> {
        finite(p)?;
        let value = |v| match v {
            Self::Pixels(v) | Self::Percent(v) => v,
        };
        let (from, to) = (finite(value(self))?, finite(value(lead))?);
        // A numeric zero can adopt either unit; a percentage string of zero is still
        // a percentage in Motion's strict equality test and cannot adopt pixels.
        if self != Self::Pixels(0.0)
            && lead != Self::Pixels(0.0)
            && std::mem::discriminant(&self) != std::mem::discriminant(&lead)
        {
            return Ok(lead);
        }
        let value = finite(mix_number(from, to, p))?.max(0.0);
        Ok(
            if matches!(self, Self::Percent(_)) || matches!(lead, Self::Percent(_)) {
                Self::Percent(value)
            } else {
                Self::Pixels(value)
            },
        )
    }

    pub fn correct(self, target: Box2) -> Result<CorrectedRadius, Error> {
        let pixels = match self {
            Self::Percent(p) => {
                finite(p)?;
                return Ok(CorrectedRadius {
                    x_percent: p,
                    y_percent: p,
                });
            }
            Self::Pixels(p) => finite(p)?,
        };
        let percent = |axis: super::Axis| {
            finite(axis.min)?;
            finite(axis.max)?;
            if axis.max < axis.min {
                return Err(Error::InvalidBounds);
            }
            if axis.max == axis.min {
                Ok(0.0)
            } else {
                finite(pixels / axis.length() * 100.0)
            }
        };
        Ok(CorrectedRadius {
            x_percent: percent(target.x)?,
            y_percent: percent(target.y)?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowGeometry {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
}
impl ShadowGeometry {
    /// Scale is the complete projection scale including projecting ancestors.
    pub fn correct(self, x_scale: f64, y_scale: f64) -> Result<Self, Error> {
        finite(x_scale)?;
        finite(y_scale)?;
        let average = mix_number(x_scale, y_scale, 0.5);
        if x_scale == 0.0 || y_scale == 0.0 || average == 0.0 {
            return Err(Error::InvalidBounds);
        }
        Ok(Self {
            x: finite(self.x / x_scale)?,
            y: finite(self.y / y_scale)?,
            blur: finite(self.blur / average)?,
            spread: finite(self.spread / average)?,
        })
    }
}
