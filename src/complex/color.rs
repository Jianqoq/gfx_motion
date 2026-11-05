use super::{number, tokens::numbers};
use crate::{Error, interpolate::Color};

impl Color {
    /// Motion's resolved color domain: hexadecimal, RGB(A), and HSL(A).
    /// Named/environment-dependent colors must be resolved by the host first.
    pub fn parse(source: &str) -> Result<Self, Error> {
        let source = source.trim();
        if let Some(hex) = source.strip_prefix('#') {
            if !matches!(hex.len(), 3 | 4 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(Error::IncompatibleValues);
            }
            let short = hex.len() <= 4;
            let channel = |index: usize| -> Result<f64, Error> {
                let range = if short {
                    index..index + 1
                } else {
                    index * 2..index * 2 + 2
                };
                let text = &hex[range];
                let value = u8::from_str_radix(text, 16).map_err(|_| Error::IncompatibleValues)?;
                Ok(f64::from(if short { value * 17 } else { value }))
            };
            return Ok(Self {
                red: channel(0)?,
                green: channel(1)?,
                blue: channel(2)?,
                alpha: if matches!(hex.len(), 4 | 8) {
                    channel(3)? / 255.0
                } else {
                    1.0
                },
            });
        }
        let Some((name, body)) = source.split_once('(') else {
            return Err(Error::IncompatibleValues);
        };
        let body = body.strip_suffix(')').ok_or(Error::IncompatibleValues)?;
        let channels = numbers(body)?;
        if !(3..=4).contains(&channels.len()) {
            return Err(Error::IncompatibleValues);
        }
        let alpha = channels.get(3).copied().unwrap_or(1.0);
        if name.eq_ignore_ascii_case("rgb") || name.eq_ignore_ascii_case("rgba") {
            return Ok(Self {
                red: channels[0],
                green: channels[1],
                blue: channels[2],
                alpha,
            });
        }
        if !name.eq_ignore_ascii_case("hsl") && !name.eq_ignore_ascii_case("hsla") {
            return Err(Error::IncompatibleValues);
        }
        let (h, s, l) = (
            channels[0] / 360.0,
            channels[1] / 100.0,
            channels[2] / 100.0,
        );
        let channel = |mut t: f64| {
            if t < 0.0 {
                t += 1.0;
            }
            if t > 1.0 {
                t -= 1.0;
            }
            let q = if l < 0.5 {
                l * (1.0 + s)
            } else {
                l + s - l * s
            };
            let p = 2.0 * l - q;
            let value = if s == 0.0 {
                l
            } else if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            };
            (value * 255.0 + 0.5).floor()
        };
        Ok(Self {
            red: channel(h + 1.0 / 3.0),
            green: channel(h),
            blue: channel(h - 1.0 / 3.0),
            alpha,
        })
    }
    pub fn to_rgba(self) -> String {
        format!(
            "rgba({}, {}, {}, {})",
            number((self.red.clamp(0.0, 255.0) + 0.5).floor()),
            number((self.green.clamp(0.0, 255.0) + 0.5).floor()),
            number((self.blue.clamp(0.0, 255.0) + 0.5).floor()),
            number(self.alpha.clamp(0.0, 1.0))
        )
    }
}
