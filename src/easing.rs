//! Easing definitions from the pinned Motion source. Native bindings use this same type.
//!
//! Removed compatibility easing functions are intentionally unavailable:
//! ```compile_fail
//! use gfx_motion::easing::legacy;
//! ```
use crate::{Error, finite};

#[derive(Clone, Copy, Debug, Default)]
pub enum Ease {
    Linear,
    EaseIn,
    EaseOut,
    #[default]
    EaseInOut,
    CircIn,
    CircOut,
    CircInOut,
    BackIn,
    BackOut,
    BackInOut,
    Anticipate,
    CubicBezier(f64, f64, f64, f64),
    Steps {
        count: u32,
        start: bool,
    },
    Custom(fn(f64) -> f64),
}
impl PartialEq for Ease {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (Self::CubicBezier(a, b, c, d), Self::CubicBezier(w, x, y, z)) => {
                [a, b, c, d] == [w, x, y, z]
            }
            (Self::Steps { count: a, start: b }, Self::Steps { count: c, start: d }) => {
                a == c && b == d
            }
            (Self::Custom(a), Self::Custom(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::CubicBezier(..) | Self::Steps { .. } | Self::Custom(_), _) => false,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}

impl Ease {
    pub fn validate(self) -> Result<(), Error> {
        match self {
            Self::CubicBezier(x1, y1, x2, y2) => {
                if ![x1, y1, x2, y2].iter().all(|v| v.is_finite())
                    || !(0.0..=1.0).contains(&x1)
                    || !(0.0..=1.0).contains(&x2)
                {
                    return Err(Error::InvalidEasing);
                }
            }
            Self::Steps { count: 0, .. } => return Err(Error::InvalidEasing),
            _ => {}
        }
        Ok(())
    }
    pub fn sample(self, t: f64) -> Result<f64, Error> {
        finite(t)?;
        self.validate()?;
        finite(self.at(t)).map_err(|_| Error::InvalidEasing)
    }
    pub(crate) fn at(self, t: f64) -> f64 {
        match self {
            Self::Linear => t,
            Self::EaseIn => cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
            Self::EaseOut => cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
            Self::EaseInOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
            // Motion's circular preset is the circle arc, not a sinusoidal ease.
            Self::CircIn => 1.0 - t.acos().sin(),
            Self::CircOut => 1.0 - Self::CircIn.at(1.0 - t),
            Self::CircInOut => mirror(Self::CircIn, t),
            Self::BackOut => cubic_bezier(0.33, 1.53, 0.69, 0.99, t),
            Self::BackIn => 1.0 - Self::BackOut.at(1.0 - t),
            Self::BackInOut => mirror(Self::BackIn, t),
            Self::Anticipate => {
                if t >= 1.0 {
                    1.0
                } else if t * 2.0 < 1.0 {
                    0.5 * Self::BackIn.at(t * 2.0)
                } else {
                    0.5 * (2.0 - 2.0f64.powf(-10.0 * (t * 2.0 - 1.0)))
                }
            }
            Self::CubicBezier(a, b, c, d) => cubic_bezier(a, b, c, d, t),
            Self::Steps { count, start } => {
                let n = f64::from(count);
                let x = if start { t.max(0.001) } else { t.min(0.999) } * n;
                (if start { x.ceil() } else { x.floor() } / n).clamp(0.0, 1.0)
            }
            Self::Custom(f) => f(t),
        }
    }
}
fn mirror(ease: Ease, t: f64) -> f64 {
    if t <= 0.5 {
        ease.at(t * 2.0) / 2.0
    } else {
        (2.0 - ease.at(2.0 * (1.0 - t))) / 2.0
    }
}

/// Safeguarded Newton solver from the pinned upstream. Exact endpoints avoid a final jump.
pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
    if x1 == y1 && x2 == y2 {
        return x;
    }
    let calc = |t: f64, a: f64, b: f64| t * (3.0 * (1.0 - t) * ((1.0 - t) * a + t * b) + t * t);
    let (mut low, mut high, mut t) = (0.0, 1.0, x);
    for i in 0..=40 {
        if !(t >= low && t <= high) {
            t = (low + high) / 2.0;
        }
        let current = calc(t, x1, x2) - x;
        if current * current < 1e-28 || i == 40 {
            break;
        }
        if current > 0.0 {
            high = t;
        } else {
            low = t;
        }
        t -= current * 1e-7 / (calc(t + 1e-7, x1, x2) - x - current);
    }
    calc(t, y1, y2)
}
