use gfx_motion::*;
#[test]
fn native_completion_ceiling_is_exact_instead_of_rounded_to_the_probe_step() {
    let spring = Spring::new(
        0.0,
        1.0,
        SpringOptions::default()
            .stiffness(400.0)
            .damping(28.8)
            .rest_delta(0.00001)
            .rest_speed(0.00001)
            .max_duration(720.0),
    )
    .unwrap();
    assert_eq!(Generator::from(spring).duration().unwrap(), 720.0);
}
#[test]
fn dormant_reusable_spring_snaps_and_retargets_from_the_new_value() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let options = SpringOptions::default();
    let handle = runtime
        .animate(
            &scope,
            &value,
            Spring::new(0.0, 0.0, options).unwrap(),
            PlaybackOptions {
                autoplay: false,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(!runtime.has_running());
    handle.jump(50.0).unwrap();
    value.set(50.0, 0.0).unwrap();
    handle.retarget(100.0).unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(value.get(), 50.0);
    runtime.update(10.0).unwrap();
    assert!(value.get() > 50.0);
}
#[test]
fn explicit_native_ceiling_remains_finite_beyond_the_upstream_probe_limit() {
    let spring = Spring::new(
        0.0,
        1.0,
        SpringOptions::default().damping(0.0).max_duration(30_000.0),
    )
    .unwrap();
    assert_eq!(Generator::from(spring).duration().unwrap(), 30_000.0);
}
