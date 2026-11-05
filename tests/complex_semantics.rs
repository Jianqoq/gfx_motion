use gfx_motion::{
    Error,
    complex::{Complex, ComplexMixer},
    interpolate::Color,
};
#[test]
fn complex_templates_validate_inputs_and_keep_environment_values_opaque() {
    let mixed =
        ComplexMixer::new("translateX(var(--x, 10px))", "translateX(var(--y, 20px))").unwrap();
    assert_eq!(mixed.sample(0.0).unwrap(), "translateX(var(--x, 10px))");
    assert_eq!(mixed.sample(0.001).unwrap(), "translateX(var(--y, 20px))");
    assert_eq!(mixed.sample(f64::NAN), Err(Error::NonFinite));
    assert_eq!(
        Complex::parse("calc(10px / 5)").unwrap().animatable_none(),
        "calc(0px / 5)"
    );
    assert!(Color::parse("currentColor").is_err());
    assert!(Color::parse("#ggg").is_err());
    assert!(Color::parse("rgb(0,0)").is_err());
    let overflowing = format!("{}px", "9".repeat(400));
    assert!(Complex::parse(overflowing).is_err());
}
#[test]
fn gamma_color_mixing_does_not_overflow_a_representable_result() {
    let color = Color {
        red: 1e308,
        green: 0.0,
        blue: 0.0,
        alpha: 1.0,
    };
    let mixed = color.mix(color, 0.5).unwrap();
    assert_eq!(mixed.red, 1e308);
    assert!(mixed.green.is_finite());
    assert!(color.mix(color, f64::INFINITY).is_err());
}
