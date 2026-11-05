use gfx_motion::*;
use std::{cell::Cell, rc::Rc};
fn linear() -> Keyframes {
    Keyframes::new([0.0, 100.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}

#[test]
fn a_new_animation_replaces_the_previous_driver_of_a_motion_value() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let old = runtime
        .animate(&scope, &value, linear(), Default::default())
        .unwrap();
    runtime.update(50.0).unwrap();
    let next = Keyframes::new([value.get(), 0.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap();
    let new = runtime
        .animate(&scope, &value, next, Default::default())
        .unwrap();
    assert!(!old.is_alive());
    assert!(new.is_alive());
    runtime.update(75.0).unwrap();
    assert_eq!(value.get(), 37.5);
    assert_eq!(runtime.task_count(), 1);
}

#[test]
fn failed_terminal_output_does_not_deliver_completion_and_can_retry() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let fail = Rc::new(Cell::new(true));
    let completed = Rc::new(Cell::new(false));
    let output = fail.clone();
    let done = completed.clone();
    runtime
        .register(
            &scope,
            linear(),
            Default::default(),
            move |_, _| {
                if output.get() {
                    Err(Error::NonFinite)
                } else {
                    Ok(())
                }
            },
            Some(Box::new(move || done.set(true))),
        )
        .unwrap();
    assert!(runtime.update(100.0).is_err());
    assert!(!completed.get());
    fail.set(false);
    runtime.update(101.0).unwrap();
    assert!(completed.get());
}

#[test]
fn pausing_samples_the_pause_instant_before_delivering_frozen_output() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(&scope, &value, linear(), Default::default())
        .unwrap();
    runtime.update(25.0).unwrap();
    handle.pause().unwrap();
    runtime.update(50.0).unwrap();
    assert_eq!(value.get(), 50.0);
}
