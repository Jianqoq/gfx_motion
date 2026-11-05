use gfx_motion::*;
use std::{cell::Cell, rc::Rc};

#[test]
fn owner_retirement_preserves_other_owners_pending_commands() {
    let mut runtime = Runtime::new();
    let a = runtime.scope();
    let b = runtime.scope();
    let va = MotionValue::new(0.0).unwrap();
    let vb = MotionValue::new(0.0).unwrap();
    let generator = Keyframes::new([0.0, 100.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap();
    let options = PlaybackOptions {
        autoplay: false,
        ..Default::default()
    };
    let ha = runtime
        .animate(&a, &va, generator.clone(), options)
        .unwrap();
    let hb = runtime.animate(&b, &vb, generator, options).unwrap();
    ha.seek(50.0).unwrap();
    hb.seek(25.0).unwrap();
    runtime.retire(&a).unwrap();
    assert!(runtime.has_running());
    runtime.update(1.0).unwrap();
    assert_eq!(va.get(), 0.0);
    assert_eq!(vb.get(), 25.0);
    assert!(!runtime.has_running());
}

#[test]
fn actual_owner_retirement_clears_queued_commands_without_an_extra_frame() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(
            &scope,
            &value,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
        )
        .unwrap();
    handle.seek(50.0).unwrap();
    runtime.retire(&scope).unwrap();
    assert!(!handle.is_alive());
    assert_eq!(runtime.task_count(), 0);
    assert!(!runtime.has_running());
    assert_eq!(value.get(), 0.0);
}

#[test]
fn retiring_a_foreign_scope_cannot_remove_an_unrelated_local_scope() {
    let mut a = Runtime::new();
    let mut b = Runtime::new();
    let sa = a.scope();
    let sb = b.scope();
    let va = MotionValue::new(0.0).unwrap();
    let vb = MotionValue::new(0.0).unwrap();
    let generator = Keyframes::new([0.0, 1.0], 100.0).unwrap();
    let ha = a
        .animate(&sa, &va, generator.clone(), Default::default())
        .unwrap();
    let hb = b.animate(&sb, &vb, generator, Default::default()).unwrap();
    assert_eq!(a.retire(&sb), Err(Error::ForeignScope));
    assert!(ha.is_alive());
    assert!(hb.is_alive());
    assert!(sa.is_alive());
    assert!(sb.is_alive());
    assert_eq!(a.task_count(), 1);
    assert_eq!(b.task_count(), 1);
}

#[test]
fn a_failed_retarget_cannot_rearm_completion_of_the_finished_track() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let count = Rc::new(Cell::new(0));
    let completed = count.clone();
    let handle = runtime
        .register(
            &scope,
            Spring::new(0.0, 1.0, Default::default()).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || completed.set(completed.get() + 1))),
        )
        .unwrap();
    runtime.update(5000.0).unwrap();
    assert_eq!(count.get(), 1);
    handle.retarget(f64::MAX).unwrap();
    assert!(runtime.update(5001.0).is_err());
    handle.seek(1_000_000.0).unwrap();
    runtime.update(5002.0).unwrap();
    assert_eq!(count.get(), 1);
}
