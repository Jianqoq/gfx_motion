use gfx_motion::*;
fn linear() -> Keyframes {
    Keyframes::new([0.0, 100.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}
#[test]
fn reverse_after_a_late_completion_starts_at_the_endpoint() {
    let mut playback = Playback::new(linear(), Default::default()).unwrap();
    playback.play(0.0).unwrap();
    playback.tick(1000.0).unwrap();
    assert_eq!(playback.time(1000.0), 100.0);
}
#[test]
fn an_initial_zero_duration_delay_keeps_the_first_value() {
    let mut playback = Playback::new(
        Keyframes::new([0.0, 1.0], 0.0).unwrap(),
        PlaybackOptions {
            delay: 100.0,
            ..Default::default()
        },
    )
    .unwrap();
    playback.play(0.0).unwrap();
    assert_eq!(playback.tick(10.0).unwrap().value, 0.0);
}
#[test]
fn a_slow_generator_finishes_with_a_finite_observed_playhead() {
    let spring = Spring::new(
        0.0,
        100.0,
        SpringOptions::default().stiffness(0.01).damping(0.2),
    )
    .unwrap();
    let mut playback = Playback::new(spring, Default::default()).unwrap();
    assert!(playback.duration().is_infinite());
    playback.play(0.0).unwrap();
    assert!(playback.tick(200_000.0).unwrap().done);
    assert_eq!(playback.time(200_000.0), 200_000.0);
}
