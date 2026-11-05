use super::Point;
use crate::{
    Error, finite,
    layout::{Axis, Box2},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAxis {
    X,
    Y,
}
impl DragAxis {
    /// Motion checks Y first and requires a strictly greater-than threshold.
    pub fn lock(offset: Point, threshold: f64) -> Result<Option<Self>, Error> {
        for value in [offset.x, offset.y, threshold] {
            finite(value)?;
        }
        if threshold < 0.0 {
            return Err(Error::InvalidBounds);
        }
        Ok(if offset.y.abs() > threshold {
            Some(Self::Y)
        } else if offset.x.abs() > threshold {
            Some(Self::X)
        } else {
            None
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisConstraints {
    pub min: Option<f64>,
    pub max: Option<f64>,
}
impl AxisConstraints {
    pub fn new(min: Option<f64>, max: Option<f64>) -> Result<Self, Error> {
        for v in min.into_iter().chain(max) {
            finite(v)?;
        }
        if min.zip(max).is_some_and(|(a, b)| a > b) {
            return Err(Error::InvalidBounds);
        }
        Ok(Self { min, max })
    }
    pub fn from_viewport(layout: Axis, container: Axis) -> Result<Self, Error> {
        for axis in [layout, container] {
            finite(axis.min)?;
            finite(axis.max)?;
            finite(axis.length())?;
            if axis.length() < 0.0 {
                return Err(Error::InvalidBounds);
            }
        }
        let mut min = finite(container.min - layout.min)?;
        let mut max = finite(container.max - layout.max)?;
        if container.length() < layout.length() {
            std::mem::swap(&mut min, &mut max);
        }
        Self::new(Some(min), Some(max))
    }
    pub fn apply(self, value: f64, elastic: Elastic) -> Result<f64, Error> {
        Self::new(self.min, self.max)?;
        finite(value)?;
        elastic.validate()?;
        finite(crate::layout::constrain(
            value,
            self.min,
            self.max,
            elastic.min,
            elastic.max,
        ))
    }
}

/// Leading/trailing elasticity; 0 is rigid and Motion's default is 0.35.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elastic {
    pub min: f64,
    pub max: f64,
}
impl Elastic {
    pub const RIGID: Self = Self { min: 0.0, max: 0.0 };
    pub const fn uniform(value: f64) -> Self {
        Self {
            min: value,
            max: value,
        }
    }
    fn validate(self) -> Result<(), Error> {
        finite(self.min)?;
        finite(self.max)?;
        Ok(())
    }
}
impl Default for Elastic {
    fn default() -> Self {
        Self::uniform(0.35)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Constraints {
    pub x: AxisConstraints,
    pub y: AxisConstraints,
}
impl Constraints {
    pub fn from_viewport(layout: Box2, container: Box2) -> Result<Self, Error> {
        Ok(Self {
            x: AxisConstraints::from_viewport(layout.x, container.x)?,
            y: AxisConstraints::from_viewport(layout.y, container.y)?,
        })
    }
}
