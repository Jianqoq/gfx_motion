use gfx_motion::layout::mix_angle;
include!("fixtures/angles.rs");
#[test]
fn shared_rotation_matches_the_unmodified_source_including_multiple_turns() {
    for &([from, to, p], expected) in ANGLES {
        assert_eq!(mix_angle(from, to, p).unwrap(), expected);
    }
    assert!(mix_angle(0.0, 1.0, f64::NAN).is_err());
    assert!(mix_angle(f64::MAX, -f64::MAX, 2.0).is_err());
}
