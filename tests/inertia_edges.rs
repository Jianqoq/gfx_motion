use gfx_motion::{Error, Inertia, InertiaOptions};

#[test]
fn finite_options_cannot_hide_an_overflowing_boundary_capture() {
    for (origin, options) in [
        (
            -f64::MAX,
            InertiaOptions {
                velocity: 1.0,
                modify_target: Some(|_| f64::MAX),
                min: Some(-f64::MAX),
                max: Some(100.0),
                ..Default::default()
            },
        ),
        (
            0.0,
            InertiaOptions {
                velocity: 1e200,
                time_constant: 1e-200,
                max: Some(100.0),
                ..Default::default()
            },
        ),
    ] {
        assert!(matches!(
            Inertia::new(origin, options),
            Err(Error::NonFinite)
        ));
    }
}
