//! Numeric SVG path-drawing attributes from Motion's buildSVGPath helper.
//! Hosts compile path geometry separately and resolve this normalized pattern at output.
use crate::{Error, finite};
mod transform;
pub use transform::{Origin, Transform};

/// Motion sets the SVG pathLength attribute to this value, independent of geometry.
pub const NORMALIZED_PATH_LENGTH: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathStroke {
    pub pattern: [f64; 2],
    pub offset: f64,
}
impl PathStroke {
    /// Unclamped attributes: easing overshoot and negative authored input remain observable,
    /// just as the source builder writes them. Native rendering validates its own final geometry.
    pub fn normalized(length: f64, spacing: f64, offset: f64) -> Result<Self, Error> {
        finite(length)?;
        finite(spacing)?;
        finite(offset)?;
        Ok(Self {
            pattern: [length, spacing],
            offset: -offset,
        })
    }

    /// Convert normalized attributes to native curve units before committing a stroke.
    /// Negative dash lengths are invalid SVG; they never reach a renderer's dash iterator.
    pub fn resolve(self, curve_length: f64) -> Result<Self, Error> {
        finite(curve_length)?;
        finite(self.pattern[0])?;
        finite(self.pattern[1])?;
        finite(self.offset)?;
        if curve_length < 0.0 || self.pattern.iter().any(|v| *v < 0.0) {
            return Err(Error::InvalidBounds);
        }
        Ok(Self {
            pattern: [
                finite(self.pattern[0] * curve_length)?,
                finite(self.pattern[1] * curve_length)?,
            ],
            offset: finite(self.offset * curve_length)?,
        })
    }

    /// SVG renders an all-zero pattern as a solid stroke, including degenerate paths.
    pub fn is_solid(self) -> bool {
        self.pattern == [0.0, 0.0]
    }
}
