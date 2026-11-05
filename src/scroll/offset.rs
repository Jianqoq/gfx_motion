use super::ScrollGeometry;
use crate::{Error, finite};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Start,
    Center,
    End,
    Fraction(f64),
    Pixels(f64),
    Percent(f64),
    ViewportWidth(f64),
    ViewportHeight(f64),
}
impl Edge {
    pub fn resolve(self, length: f64, inset: f64, viewport: (f64, f64)) -> Result<f64, Error> {
        for value in [length, inset, viewport.0, viewport.1] {
            finite(value)?;
        }
        if length < 0.0 || viewport.0 < 0.0 || viewport.1 < 0.0 {
            return Err(Error::InvalidBounds);
        }
        let delta = match self {
            Self::Start => 0.0,
            Self::Center => length * 0.5,
            Self::End => length,
            Self::Fraction(value) => {
                finite(value)?;
                length * value
            }
            Self::Pixels(value) => finite(value)?,
            Self::Percent(value) => {
                finite(value)?;
                length * (value / 100.0)
            }
            Self::ViewportWidth(value) => {
                finite(value)?;
                (value / 100.0) * viewport.0
            }
            Self::ViewportHeight(value) => {
                finite(value)?;
                (value / 100.0) * viewport.1
            }
        };
        finite(inset + delta)
    }
}
impl FromStr for Edge {
    type Err = Error;
    fn from_str(text: &str) -> Result<Self, Error> {
        let text = text.trim();
        match text {
            "start" => return Ok(Self::Start),
            "center" => return Ok(Self::Center),
            "end" => return Ok(Self::End),
            _ => {}
        }
        for (unit, wrap) in [
            ("px", Self::Pixels as fn(f64) -> Self),
            ("%", Self::Percent),
            ("vw", Self::ViewportWidth),
            ("vh", Self::ViewportHeight),
            ("", Self::Fraction),
        ] {
            if let Some(value) = text.strip_suffix(unit) {
                let value = value
                    .parse::<f64>()
                    .map_err(|_| Error::InvalidScrollOffset)?;
                return Ok(wrap(finite(value)?));
            }
        }
        Err(Error::InvalidScrollOffset)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offset {
    pub target: Edge,
    pub container: Edge,
}
impl Offset {
    pub const fn new(target: Edge, container: Edge) -> Self {
        Self { target, container }
    }
    pub const fn same(edge: Edge) -> Self {
        Self::new(edge, edge)
    }
    pub const fn target(edge: Edge) -> Self {
        Self::new(edge, Edge::Start)
    }
    pub fn resolve(self, geometry: ScrollGeometry) -> Result<f64, Error> {
        geometry.validate()?;
        let viewport = (geometry.viewport_width, geometry.viewport_height);
        let target =
            self.target
                .resolve(geometry.target_length, geometry.target_offset, viewport)?;
        let container = self
            .container
            .resolve(geometry.container_length, 0.0, viewport)?;
        finite(target - container)
    }
}
impl FromStr for Offset {
    type Err = Error;
    fn from_str(text: &str) -> Result<Self, Error> {
        let mut words = text.split_whitespace();
        let target = words
            .next()
            .ok_or(Error::InvalidScrollOffset)?
            .parse::<Edge>()?;
        let container = words.next().map(Edge::from_str).transpose()?;
        if words.next().is_some() {
            return Err(Error::InvalidScrollOffset);
        }
        Ok(if let Some(container) = container {
            Self::new(target, container)
        } else if matches!(target, Edge::Start | Edge::Center | Edge::End) {
            Self::same(target)
        } else {
            Self::target(target)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Enter,
    Exit,
    Any,
    All,
}
impl Preset {
    pub const fn offsets(self) -> [Offset; 2] {
        use Edge::{End, Start};
        match self {
            Self::Enter => [Offset::new(Start, End), Offset::new(End, End)],
            Self::Exit => [Offset::new(Start, Start), Offset::new(End, Start)],
            Self::Any => [Offset::new(End, Start), Offset::new(Start, End)],
            Self::All => [Offset::new(Start, Start), Offset::new(End, End)],
        }
    }
}
