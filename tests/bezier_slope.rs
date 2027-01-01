use gfx_motion::Ease;

#[test]
fn bezier_slope_uses_the_inverted_time_axis_and_preserves_anticipation() {
    let timing = Ease::CubicBezier(0.42, 0.0, 0.58, 1.0);
    let rate = timing.cubic_bezier_slope(0.5).unwrap().unwrap();
    assert!((rate - 50.0 / 29.0).abs() < 1e-12);
    assert_eq!(timing.cubic_bezier_slope(0.0).unwrap(), Some(0.0));
    assert_eq!(timing.cubic_bezier_slope(1.0).unwrap(), Some(0.0));

    let reversing = Ease::CubicBezier(0.42, -0.84, 0.58, 1.0);
    assert_eq!(reversing.cubic_bezier_slope(0.0).unwrap(), Some(-2.0));
    assert!(reversing.sample(0.05).unwrap() < 0.0);
    let t = 0.25;
    let h = 0.000001;
    let measured =
        (reversing.sample(t + h).unwrap() - reversing.sample(t - h).unwrap()) / (2.0 * h);
    assert!((reversing.cubic_bezier_slope(t).unwrap().unwrap() - measured).abs() < 1e-8);
}

#[test]
fn bezier_slope_handles_flat_control_points_and_unavailable_tangents() {
    let tangent = Ease::CubicBezier(0.0, 0.0, 0.5, 0.25);
    assert_eq!(tangent.cubic_bezier_slope(0.0).unwrap(), Some(0.5));
    assert_eq!(Ease::Linear.cubic_bezier_slope(0.6).unwrap(), Some(1.0));
    let vertical = Ease::CubicBezier(0.0, 0.3, 0.5, 1.0);
    assert_eq!(vertical.cubic_bezier_slope(0.0).unwrap(), None);
    let cusp = Ease::CubicBezier(1.0, 0.0, 0.0, 1.0);
    assert_eq!(cusp.cubic_bezier_slope(0.5).unwrap(), None);
    let steps = Ease::Steps {
        count: 3,
        start: false,
    };
    assert_eq!(steps.cubic_bezier_slope(0.5).unwrap(), None);
    assert!(Ease::Linear.cubic_bezier_slope(f64::NAN).is_err());
    assert!(vertical.cubic_bezier_slope(-0.1).is_err());
}
