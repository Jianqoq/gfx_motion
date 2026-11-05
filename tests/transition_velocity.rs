use gfx_motion::spring;
#[test]
fn explicit_velocity_moves_equal_endpoints_and_validates_before_sampling() {
    let mut playback = spring().velocity(20.0).prepare(0.0, 0.0, 0.0).unwrap();
    assert!(playback.seek(50.0, 0.0).unwrap().value > 0.0);
    assert!(spring().velocity(f64::NAN).prepare(0.0, 0.0, 0.0).is_err());
}
