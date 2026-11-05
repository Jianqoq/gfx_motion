//! Pan history, drag constraints and keyboard press state from Motion's gesture layer.
//!
//! The host coalesces input once per frame and supplies monotonic milliseconds.
//! No listeners, pointer capture, clocks or UI nodes are owned by this module.
mod constraints;
mod keyboard;
mod pan;

pub use constraints::{AxisConstraints, Constraints, DragAxis, Elastic};
pub use keyboard::{KeyboardPress, PressPhase};
pub use pan::{PanEnd, PanInfo, PanSession, PanUpdate, Point};
