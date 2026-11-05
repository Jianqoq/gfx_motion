//! Scroll measurements and compiled intersections from the pinned Motion scroll tracker.
//! Hosts supply real geometry, viewport dimensions, direction and monotonic milliseconds.
mod offset;
use crate::{Error, finite, interpolate::progress};
pub use offset::{Edge, Offset, Preset};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollGeometry {
    pub container_length: f64,
    pub content_length: f64,
    pub target_length: f64,
    pub target_offset: f64,
    pub viewport_width: f64,
    pub viewport_height: f64,
    /// The host normalizes its writing/flex direction instead of inferring it from overscroll.
    pub reversed: bool,
}
impl ScrollGeometry {
    fn validate(self) -> Result<(), Error> {
        for length in [
            self.container_length,
            self.content_length,
            self.target_length,
            self.viewport_width,
            self.viewport_height,
        ] {
            finite(length)?;
            if length < 0.0 {
                return Err(Error::InvalidBounds);
            }
        }
        finite(self.target_offset)?;
        finite(self.content_length - self.container_length)?;
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisInfo {
    pub time: f64,
    pub current: f64,
    pub progress: f64,
    pub scroll_length: f64,
    pub velocity: f64,
    pub target_offset: f64,
    pub target_length: f64,
    pub container_length: f64,
}

#[derive(Clone, Copy, Debug)]
struct FrameOrigin {
    id: u64,
    time: f64,
    previous_time: f64,
    previous_current: f64,
}
/// Ordered intersections compile only when geometry changes; position-only updates allocate nothing.
#[derive(Clone, Debug, Default)]
pub struct ScrollTrack {
    definition: Option<Vec<Offset>>,
    geometry: Option<ScrollGeometry>,
    offsets: Vec<f64>,
    info: AxisInfo,
    observed_time: f64,
    frame: Option<FrameOrigin>,
}
impl ScrollTrack {
    pub fn new(definition: Vec<Offset>) -> Self {
        Self {
            definition: Some(definition),
            geometry: None,
            offsets: Vec::new(),
            info: AxisInfo::default(),
            observed_time: 0.0,
            frame: None,
        }
    }
    pub fn offsets(&self) -> &[f64] {
        &self.offsets
    }
    pub fn info(&self) -> AxisInfo {
        self.info
    }
    /// Invalid input leaves geometry, offsets, velocity history and the accepted snapshot unchanged.
    pub fn update(
        &mut self,
        time: f64,
        reported_position: f64,
        geometry: ScrollGeometry,
    ) -> Result<AxisInfo, Error> {
        self.validate_observed(time)?;
        let info = self.update_inner(
            time,
            reported_position,
            geometry,
            true,
            (self.info.time, self.info.current),
        )?;
        self.observed_time = time;
        self.frame = None;
        Ok(info)
    }
    /// Seed a newly attached or discontinuously positioned host source without inventing velocity.
    pub fn jump(
        &mut self,
        time: f64,
        reported_position: f64,
        geometry: ScrollGeometry,
    ) -> Result<AxisInfo, Error> {
        self.validate_observed(time)?;
        let info = self.update_inner(
            time,
            reported_position,
            geometry,
            false,
            (self.info.time, self.info.current),
        )?;
        self.observed_time = time;
        self.frame = None;
        Ok(info)
    }
    /// Reconcile repeated geometry passes against one previous-frame velocity baseline.
    /// Frame identities and observed timestamps must be monotonic; the first sample's
    /// timestamp stays fixed while a host finishes that frame's measurements.
    pub fn sample_frame(
        &mut self,
        frame: u64,
        time: f64,
        reported_position: f64,
        geometry: ScrollGeometry,
    ) -> Result<AxisInfo, Error> {
        self.validate_observed(time)?;
        let origin = match self.frame {
            Some(origin) if frame < origin.id => return Err(Error::InvalidTime),
            Some(origin) if frame == origin.id => origin,
            _ => FrameOrigin {
                id: frame,
                time,
                previous_time: self.info.time,
                previous_current: self.info.current,
            },
        };
        let info = self.update_inner(
            origin.time,
            reported_position,
            geometry,
            true,
            (origin.previous_time, origin.previous_current),
        )?;
        self.observed_time = time;
        self.frame = Some(origin);
        Ok(info)
    }
    fn validate_observed(&self, time: f64) -> Result<(), Error> {
        if !time.is_finite() || time < self.observed_time {
            Err(Error::InvalidTime)
        } else {
            Ok(())
        }
    }
    fn update_inner(
        &mut self,
        time: f64,
        reported_position: f64,
        geometry: ScrollGeometry,
        track_velocity: bool,
        previous: (f64, f64),
    ) -> Result<AxisInfo, Error> {
        if !time.is_finite() || time < self.info.time {
            return Err(Error::InvalidTime);
        }
        finite(reported_position)?;
        geometry.validate()?;
        let compiled = if self.geometry != Some(geometry) {
            Some(if let Some(definition) = &self.definition {
                definition
                    .iter()
                    .map(|offset| offset.resolve(geometry))
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                vec![0.0, geometry.content_length - geometry.container_length]
            })
        } else {
            None
        };
        let offsets = compiled.as_deref().unwrap_or(&self.offsets);
        let current = if geometry.reversed {
            if reported_position == 0.0 {
                0.0
            } else {
                -reported_position
            }
        } else {
            reported_position
        };
        let elapsed = time - previous.0;
        let velocity = if !track_velocity || elapsed == 0.0 || elapsed > 50.0 {
            0.0
        } else {
            finite((current - previous.1) * (1000.0 / elapsed))?
        };
        let info = AxisInfo {
            time,
            current,
            progress: if self.definition.is_some() {
                offset_progress(offsets, current)?
            } else {
                container_progress(current, geometry.content_length - geometry.container_length)?
            },
            scroll_length: geometry.content_length - geometry.container_length,
            velocity,
            target_offset: geometry.target_offset,
            target_length: geometry.target_length,
            container_length: geometry.container_length,
        };
        if let Some(compiled) = compiled {
            self.offsets = compiled;
            self.geometry = Some(geometry);
        }
        self.info = info;
        Ok(info)
    }
}

/// Motion's scroll progress supports descending and repeated offsets and clamps overscroll.
pub fn offset_progress(offsets: &[f64], value: f64) -> Result<f64, Error> {
    finite(value)?;
    for &offset in offsets {
        finite(offset)?;
    }
    let Some(n) = offsets.len().checked_sub(1).filter(|n| *n > 0) else {
        return Ok(0.0);
    };
    let reverse = offsets[0] > offsets[n];
    let at = |index| offsets[if reverse { n - index } else { index }];
    if offsets[0] == offsets[1] && value < at(0) {
        return Ok(if reverse { 1.0 } else { 0.0 });
    }
    let mut index = 0;
    while index < n - 1 && value >= at(index + 1) {
        index += 1;
    }
    let p = (index as f64 + progress(at(index), at(index + 1), value)) / n as f64;
    // Finite input can overflow the intermediate ratio. Upstream clamps that
    // infinity to its endpoint; only a NaN result remains invalid.
    finite((if reverse { 1.0 - p } else { p }).clamp(0.0, 1.0))
}
/// The container-only path differs from explicit offsets on a zero-length overscrolled range.
pub fn container_progress(value: f64, scroll_length: f64) -> Result<f64, Error> {
    finite(value)?;
    finite(scroll_length)?;
    finite(progress(0.0, scroll_length, value).clamp(0.0, 1.0))
}
