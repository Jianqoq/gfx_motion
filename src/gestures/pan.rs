use crate::{Error, finite};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl Point {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn validate(self) -> Result<Self, Error> {
        finite(self.x)?;
        finite(self.y)?;
        Ok(self)
    }
    fn subtract(self, other: Self) -> Result<Self, Error> {
        Self::new(self.x - other.x, self.y - other.y).validate()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanInfo {
    pub point: Point,
    pub delta: Point,
    pub offset: Point,
    /// Units per second, sampled from movement history before this update.
    pub velocity: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanUpdate {
    pub info: PanInfo,
    /// True only for the update crossing the pan threshold.
    pub started: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanEnd {
    /// No pointer movement means no session-end or pan-end notification.
    pub info: Option<PanInfo>,
    /// A sub-threshold session can end without having started a pan.
    pub started: bool,
    pub cancelled: bool,
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    point: Point,
    timestamp: f64,
}

/// A single pointer transaction. The default upstream pan threshold is 3 units.
#[derive(Debug)]
pub struct PanSession {
    origin: Sample,
    history: VecDeque<Sample>,
    last_move: Option<Point>,
    last_timestamp: f64,
    threshold: f64,
    started: bool,
}
impl PanSession {
    pub fn new(point: Point, timestamp: f64, threshold: f64) -> Result<Self, Error> {
        point.validate()?;
        finite(timestamp)?;
        finite(threshold)?;
        if threshold < 0.0 {
            return Err(Error::InvalidBounds);
        }
        Ok(Self {
            origin: Sample { point, timestamp },
            history: VecDeque::new(),
            last_move: None,
            last_timestamp: timestamp,
            threshold,
            started: false,
        })
    }

    /// Call once per prepared movement frame, including the final pending move
    /// before release. Rejected input leaves the session unchanged.
    pub fn update(&mut self, point: Point, timestamp: f64) -> Result<Option<PanUpdate>, Error> {
        self.validate_time(timestamp)?;
        let info = self.info(point)?;
        let starts = !self.started && info.offset.x.hypot(info.offset.y) >= self.threshold;
        self.last_move = Some(point);
        self.last_timestamp = timestamp;
        if !self.started && !starts {
            return Ok(None);
        }
        self.started = true;
        self.history.push_back(Sample { point, timestamp });
        // Keep the origin and the last sample older than the velocity window.
        // Older movement samples can never be selected by upstream's reverse scan.
        while self.history.len() > 2 && timestamp - self.history[1].timestamp > 100.0 {
            self.history.pop_front();
        }
        Ok(Some(PanUpdate {
            info,
            started: starts,
        }))
    }

    /// Ancestor scrolling moves the gesture origin in the opposite direction.
    /// The host supplies the scroll delta in the same coordinates as pointer input.
    pub fn compensate_scroll(&mut self, delta: Point) -> Result<(), Error> {
        delta.validate()?;
        let origin = self.origin.point.subtract(delta)?;
        if let Some(point) = self.last_move {
            point.subtract(origin)?;
        }
        self.origin.point = origin;
        Ok(())
    }

    /// Cancellation uses the last movement coordinates, not a platform's often
    /// meaningless cancel-event position. Release coordinates never add history.
    pub fn finish(self, point: Point, timestamp: f64, cancelled: bool) -> Result<PanEnd, Error> {
        self.validate_time(timestamp)?;
        let info = self
            .last_move
            .map(|last| self.info(if cancelled { last } else { point }))
            .transpose()?;
        Ok(PanEnd {
            info,
            started: self.started,
            cancelled,
        })
    }

    fn validate_time(&self, timestamp: f64) -> Result<(), Error> {
        if !timestamp.is_finite() || timestamp < self.last_timestamp {
            Err(Error::InvalidTime)
        } else {
            Ok(())
        }
    }
    fn info(&self, point: Point) -> Result<PanInfo, Error> {
        point.validate()?;
        Ok(PanInfo {
            point,
            delta: point.subtract(self.history.back().unwrap_or(&self.origin).point)?,
            offset: point.subtract(self.origin.point)?,
            velocity: self.velocity(),
        })
    }
    fn velocity(&self) -> Point {
        let Some(last) = self.history.back() else {
            return Point::ZERO;
        };
        let selected = self
            .history
            .iter()
            .rev()
            .find(|sample| last.timestamp - sample.timestamp > 100.0)
            .unwrap_or_else(|| {
                // A long pointer-down hold must not dilute a subsequent flick.
                if self.history.len() > 1 && last.timestamp - self.origin.timestamp > 200.0 {
                    self.history.front().unwrap()
                } else {
                    &self.origin
                }
            });
        let seconds = (last.timestamp - selected.timestamp) / 1000.0;
        if seconds == 0.0 {
            return Point::ZERO;
        }
        let finite_velocity = |a: f64, b: f64| {
            let velocity = (a - b) / seconds;
            if velocity.is_finite() { velocity } else { 0.0 }
        };
        Point::new(
            finite_velocity(last.point.x, selected.point.x),
            finite_velocity(last.point.y, selected.point.y),
        )
    }
}
