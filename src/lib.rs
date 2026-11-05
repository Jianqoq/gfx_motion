//! Native animation algorithms ported from Motion, independent of UI and operating systems.
//!
//! All times are **milliseconds**, all velocities are **units per second**, and every
//! computation uses `f64`. The host supplies timestamps; this crate never reads a clock,
//! starts a thread, requests a frame, or owns a native node.
#![doc = include_str!("../README.md")]
pub mod complex;
pub mod easing;
pub mod generators;
pub mod gestures;
pub mod interpolate;
pub mod layout;
pub mod playback;
pub mod presence;
pub mod runtime;
pub mod scroll;
pub mod svg;
pub mod timeline;
pub mod transition;
pub mod value;
pub mod variants;

pub use easing::Ease;
pub use generators::{
    Generator, Inertia, InertiaOptions, Keyframes, Sample, Spring, SpringOptions,
};
pub use playback::{Playback, PlaybackOptions, PlaybackState, Repeat};
pub use runtime::{
    AnimationGroup, AnimationHandle, CompletionStatus, CompletionToken, Runtime, Scope, Wake,
};
pub use transition::{Transition, spring, tween};
pub use value::{MotionValue, Subscription, WeakMotionValue};

/// The one upstream revision used for source, defaults, fixtures, and behavior comparisons.
pub const UPSTREAM_COMMIT: &str = "3a1eeca4692d5a01db86f70f6647af60816ec846";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NonFinite,
    InvalidDuration,
    InvalidKeyframes,
    InvalidEasing,
    InvalidBounds,
    InvalidTime,
    Retired,
    ForeignScope,
    DuplicateKey,
    MissingBinding,
    DuplicateBinding,
    WaitRequiresSingleChild,
    IncompatibleValues,
    InvalidScrollOffset,
    OutputRejected,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "motion values must be finite",
            Self::InvalidDuration => "motion duration must be finite and non-negative",
            Self::InvalidKeyframes => "motion keyframes must be finite and ordered",
            Self::InvalidEasing => "motion easing definition or result is invalid",
            Self::InvalidBounds => "motion bounds are invalid",
            Self::InvalidTime => "motion timestamps must be finite and monotonic",
            Self::Retired => "motion resource has been retired",
            Self::ForeignScope => "motion scope belongs to another runtime",
            Self::DuplicateKey => "presence children must have unique keys",
            Self::MissingBinding => "sequence track has no bound MotionValue",
            Self::DuplicateBinding => "sequence tracks must have distinct MotionValue sources",
            Self::WaitRequiresSingleChild => "wait presence supports one child",
            Self::IncompatibleValues => "motion values cannot be interpolated",
            Self::InvalidScrollOffset => "motion scroll offset syntax is invalid",
            Self::OutputRejected => "motion frame outputs were rejected by the host",
        })
    }
}
impl std::error::Error for Error {}

pub(crate) fn finite(v: f64) -> Result<f64, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NonFinite)
    }
}
