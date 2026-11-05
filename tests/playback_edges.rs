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

#[test]
fn infinite_repeat_can_reverse_from_a_finite_playhead() {
    let mut playback = Playback::new(
        linear(),
        PlaybackOptions {
            repeat: None,
            ..Default::default()
        },
    )
    .unwrap();
    playback.play(0.0).unwrap();
    assert_eq!(playback.tick(175.0).unwrap().value, 75.0);
    playback.set_speed(-1.0, 175.0).unwrap();
    assert_eq!(playback.tick(200.0).unwrap().value, 50.0);
    assert_eq!(playback.tick(325.0).unwrap().value, 25.0);
    let end = playback.tick(350.0).unwrap();
    assert_eq!(end.value, 0.0);
    assert!(end.done);

    playback.play(400.0).unwrap();
    assert!(playback.tick(401.0).unwrap().done);
    assert_eq!(playback.time(401.0), 0.0);
    assert_eq!(playback.complete(402.0).unwrap().value, 0.0);
}

#[test]
fn spring_retarget_reapplies_the_authored_signed_delay() {
    for delay in [300.0, -50.0] {
        let transition = transition::spring()
            .stiffness(260.0)
            .damping(24.0)
            .delay(delay);
        let mut playback = transition.prepare(0.0, 1.0, 0.0).unwrap();
        playback.play(0.0).unwrap();
        let interrupted = playback.tick(400.0).unwrap();
        playback.retarget(0.0, 400.0).unwrap();

        let mut fresh = transition
            .prepare(interrupted.value, 0.0, interrupted.velocity)
            .unwrap();
        fresh.play(400.0).unwrap();
        assert_eq!(playback.delay_remaining(400.0), delay.max(0.0));
        for time in [400.0, 450.0, 700.0, 750.0] {
            assert_eq!(playback.tick(time).unwrap(), fresh.tick(time).unwrap());
        }
    }
}

#[test]
fn zero_duration_repeats_finish_on_the_authored_endpoint() {
    for repeat_type in [Repeat::Loop, Repeat::Reverse, Repeat::Mirror] {
        for repeat in [0, 1, 2] {
            for repeat_delay in [0.0, 100.0] {
                let mut playback = Playback::new(
                    Keyframes::new([10.0, 20.0], 0.0).unwrap(),
                    PlaybackOptions {
                        delay: 25.0,
                        repeat: Some(repeat),
                        repeat_delay,
                        repeat_type,
                        ..Default::default()
                    },
                )
                .unwrap();
                playback.play(0.0).unwrap();
                assert_eq!(playback.tick(24.0).unwrap().value, 10.0);
                let end = playback
                    .tick(25.0 + f64::from(repeat) * repeat_delay)
                    .unwrap();
                assert!(end.done);
                let odd = repeat % 2 == 1;
                let expected = if odd && repeat_type != Repeat::Loop {
                    10.0
                } else {
                    20.0
                };
                assert_eq!(
                    end.value, expected,
                    "{repeat_type:?}, {repeat}, {repeat_delay}"
                );
                assert_eq!(playback.current_phase().iteration, u64::from(repeat));
                assert_eq!(
                    playback.current_phase().mirrored,
                    odd && repeat_type == Repeat::Mirror
                );
            }
        }
    }
}
