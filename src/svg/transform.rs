//! Motion leaf transforms use fill-box geometry; an SVG viewport supplies its own box.
use crate::{Error, finite};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    Fraction(f64),
    Pixels(f64),
}
impl Origin {
    fn resolve(self, min: f64, size: f64) -> Result<f64, Error> {
        finite(match self {
            Self::Fraction(value) => min + finite(value)? * size,
            Self::Pixels(value) => min + finite(value)?,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub x: f64,
    pub y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotate: f64,
    pub origin: [Origin; 2],
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotate: 0.0,
            origin: [Origin::Fraction(0.5); 2],
        }
    }
}
impl Transform {
    /// Affine [a,b,c,d,e,f], in Motion's translate/scale/rotate CSS order.
    /// A leaf passes its tight fill bounds; a viewport passes its own view-box rectangle.
    pub fn matrix(self, bounds: [f64; 4]) -> Result<[f64; 6], Error> {
        for value in
            bounds
                .into_iter()
                .chain([self.x, self.y, self.scale_x, self.scale_y, self.rotate])
        {
            finite(value)?;
        }
        let [x0, y0, x1, y1] = bounds;
        if x1 < x0 || y1 < y0 {
            return Err(Error::InvalidBounds);
        }
        let ox = self.origin[0].resolve(x0, x1 - x0)?;
        let oy = self.origin[1].resolve(y0, y1 - y0)?;
        let (sin, cos) = (self.rotate % 360.0).to_radians().sin_cos();
        let (a, b, c, d) = (
            self.scale_x * cos,
            self.scale_y * sin,
            -self.scale_x * sin,
            self.scale_y * cos,
        );
        let result = [
            a,
            b,
            c,
            d,
            self.x + ox - a * ox - c * oy,
            self.y + oy - b * ox - d * oy,
        ];
        for value in result {
            finite(value)?;
        }
        Ok(result)
    }
}
