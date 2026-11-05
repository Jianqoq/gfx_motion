//! Configuration-time sequence compilation. Playback remains the only animation clock.
mod builder;
mod curve;
mod segment;
mod stagger;
mod track;
pub use builder::Sequence;
pub use segment::{SegmentOptions, SegmentTiming, ValueSegment};
pub use stagger::{Stagger, StaggerOptions, StaggerOrigin};
pub use track::TimelineTrack;

#[derive(Clone, Debug, PartialEq)]
pub enum Position {
    Absolute(f64),
    AfterPrevious(f64),
    WithPrevious(f64),
    Label(String, f64),
    /// Raw upstream timing syntax; exact label names win over label +/- offsets.
    Text(String),
}
impl Default for Position {
    fn default() -> Self {
        Self::AfterPrevious(0.0)
    }
}
