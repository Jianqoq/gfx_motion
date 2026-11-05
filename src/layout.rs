//! Layout projection and native scroll math; no DOM or layout-engine dependency.
use crate::{Error, finite, interpolate::mix_number};
mod correction;
mod shared;
pub use correction::{CorrectedRadius, Radius, ShadowGeometry};
pub use shared::{Crossfade, NodeStack, Promotion, mix_angle};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub min: f64,
    pub max: f64,
}
impl Axis {
    pub fn length(self) -> f64 {
        self.max - self.min
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box2 {
    pub x: Axis,
    pub y: Axis,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisDelta {
    pub translate: f64,
    pub scale: f64,
    pub origin: f64,
    pub origin_point: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projection {
    pub x: AxisDelta,
    pub y: AxisDelta,
}
impl AxisDelta {
    pub fn between(current: Axis, previous: Axis, origin: f64) -> Result<Self, Error> {
        for value in [current.min, current.max, previous.min, previous.max, origin] {
            finite(value)?;
        }
        if current.length() < 0.0 || previous.length() < 0.0 {
            return Err(Error::InvalidBounds);
        }
        let origin_point = mix_number(current.min, current.max, origin);
        let target_origin = mix_number(previous.min, previous.max, origin);
        let mut scale = if current.length() == 0.0 {
            1.0
        } else {
            previous.length() / current.length()
        };
        if (scale - 1.0).abs() <= 0.0001 {
            scale = 1.0;
        }
        let mut translate = target_origin - origin_point;
        if translate.abs() <= 0.01 {
            translate = 0.0;
        }
        Ok(Self {
            translate,
            scale,
            origin,
            origin_point,
        })
    }
    pub fn at(self, p: f64) -> Self {
        Self {
            translate: mix_number(self.translate, 0.0, p),
            scale: mix_number(self.scale, 1.0, p),
            ..self
        }
    }
    pub fn apply(self, value: f64) -> f64 {
        (value - self.origin_point) * self.scale + self.origin_point + self.translate
    }
}
impl Projection {
    pub fn between(current: Box2, previous: Box2, position_only: bool) -> Result<Self, Error> {
        let mut result = Self {
            x: AxisDelta::between(current.x, previous.x, 0.5)?,
            y: AxisDelta::between(current.y, previous.y, 0.5)?,
        };
        if position_only {
            result.x.scale = 1.0;
            result.y.scale = 1.0;
            result.x.translate = previous.x.min - current.x.min;
            result.y.translate = previous.y.min - current.y.min;
        }
        Ok(result)
    }
    pub fn at(self, p: f64) -> Self {
        Self {
            x: self.x.at(p),
            y: self.y.at(p),
        }
    }
    pub fn apply(self, rect: Box2) -> Box2 {
        Box2 {
            x: Axis {
                min: self.x.apply(rect.x.min),
                max: self.x.apply(rect.x.max),
            },
            y: Axis {
                min: self.y.apply(rect.y.min),
                max: self.y.apply(rect.y.max),
            },
        }
    }
    pub fn inverse_scale(self) -> Result<(f64, f64), Error> {
        if self.x.scale == 0.0 || self.y.scale == 0.0 {
            return Err(Error::InvalidBounds);
        }
        Ok((1.0 / self.x.scale, 1.0 / self.y.scale))
    }
}
pub fn scroll_progress(offset: f64, scroll_length: f64) -> Result<f64, Error> {
    finite(offset)?;
    finite(scroll_length)?;
    if scroll_length < 0.0 {
        return Err(Error::InvalidBounds);
    }
    // Container-only progress includes the completed zero-length range. Explicit
    // offset intersections intentionally have different leading-edge semantics.
    crate::scroll::container_progress(offset, scroll_length)
}
/// Elastic drag constraints use independent leading/trailing factors, as Motion does.
pub fn constrain(
    value: f64,
    min: Option<f64>,
    max: Option<f64>,
    leading: f64,
    trailing: f64,
) -> f64 {
    if let Some(min) = min
        && value < min
    {
        return mix_number(min, value, leading);
    }
    if let Some(max) = max
        && value > max
    {
        return mix_number(max, value, trailing);
    }
    value
}
