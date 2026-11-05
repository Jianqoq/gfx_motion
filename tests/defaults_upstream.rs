use gfx_motion::{
    Generator, Keyframes,
    transition::{Animation, default_layout_transition, default_transition},
};
include!("fixtures/defaults.rs");
#[test]
fn omitted_property_transitions_match_upstream_values_and_rest_thresholds() {
    for &(key, values, time, expected, done) in SAMPLES {
        let transition = default_transition(key, values);
        let mut generator = if values.len() > 2 {
            let Animation::Tween { duration, ease } = transition.animation else {
                panic!("keyframe default")
            };
            Generator::from(
                Keyframes::new(values.to_vec(), duration)
                    .unwrap()
                    .easing(ease)
                    .unwrap(),
            )
        } else {
            transition.generator(values[0], values[1], 0.0).unwrap()
        };
        let actual = generator.sample(time).unwrap();
        assert!(
            (actual.value - expected).abs() < 1e-9,
            "{key} {values:?} {time}: {} != {expected}",
            actual.value
        );
        assert_eq!(actual.done, done, "{key} {values:?} {time}");
    }
}
#[test]
fn layout_uses_its_distinct_default_curve_and_duration() {
    let transition = default_layout_transition();
    let Animation::Tween { duration, ease } = transition.animation else {
        panic!("layout default")
    };
    assert_eq!(duration, 450.0);
    assert_eq!(ease, gfx_motion::Ease::CubicBezier(0.4, 0.0, 0.1, 1.0));
}
