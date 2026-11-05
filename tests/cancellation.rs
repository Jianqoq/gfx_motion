use gfx_motion::*;
fn linear() -> Keyframes {
    Keyframes::new([0.0, 100.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}
#[test]
fn retirement_never_overwrites_a_value_published_after_the_last_frame() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(&scope, &value, linear(), Default::default())
        .unwrap();
    runtime.update(25.0).unwrap();
    handle.retire();
    value.set(500.0, 25.0).unwrap();
    runtime.update(26.0).unwrap();
    assert_eq!(value.get(), 500.0);
    assert!(!runtime.has_running());
}
#[test]
fn motion_cancel_rewinds_to_the_initial_keyframe() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(&scope, &value, linear(), Default::default())
        .unwrap();
    runtime.update(25.0).unwrap();
    handle.cancel().unwrap();
    runtime.update(26.0).unwrap();
    assert_eq!(value.get(), 0.0);
    assert!(!runtime.has_running());
}
#[test]
fn stop_cannot_be_undone_by_cancel_or_retarget() {
    let mut playback = Playback::new(linear(), Default::default()).unwrap();
    playback.play(0.0).unwrap();
    playback.stop(10.0).unwrap();
    playback.cancel().unwrap();
    playback.play(20.0).unwrap();
    assert_eq!(playback.state(), PlaybackState::Stopped);
}
