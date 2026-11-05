use gfx_motion::*;
#[test]
fn global_pause_resume_respects_queued_commands_before_the_next_frame() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(
            &scope,
            &value,
            Keyframes::new(vec![0.0, 1.0], 100.0)
                .unwrap()
                .easing(Ease::Linear)
                .unwrap(),
            Default::default(),
        )
        .unwrap();
    runtime.update(20.0).unwrap();
    runtime.pause_all().unwrap();
    runtime.resume_all().unwrap();
    runtime.update(30.0).unwrap();
    assert_eq!(handle.state(), Some(PlaybackState::Running));
    runtime.update(40.0).unwrap();
    assert!((value.get() - 0.4).abs() < 1e-12);
    handle.pause().unwrap();
    runtime.update(50.0).unwrap();
    handle.play().unwrap();
    runtime.pause_all().unwrap();
    runtime.update(60.0).unwrap();
    assert_eq!(handle.state(), Some(PlaybackState::Paused));
    handle.stop().unwrap();
    runtime.resume_all().unwrap();
    runtime.update(70.0).unwrap();
    assert_eq!(handle.state(), Some(PlaybackState::Stopped));
    assert!(!runtime.has_running());
}
#[test]
fn global_controls_ignore_drivers_already_retired_by_value_destruction() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    runtime
        .animate(
            &scope,
            &value,
            Spring::new(0.0, 1.0, Default::default()).unwrap(),
            Default::default(),
        )
        .unwrap();
    value.destroy();
    assert!(runtime.pause_all().is_ok());
    assert!(runtime.resume_all().is_ok());
    assert!(runtime.cancel_all().is_ok());
    runtime.update(1.0).unwrap();
    assert!(!runtime.has_running());
}
