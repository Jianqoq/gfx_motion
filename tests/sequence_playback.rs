use gfx_motion::{timeline::*, *};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};
fn options(duration: f64) -> SegmentOptions {
    SegmentOptions {
        duration,
        easing: vec![Ease::Linear],
        ..Default::default()
    }
}
fn plan() -> Sequence {
    let mut sequence = Sequence::default();
    sequence
        .keyframes(
            1,
            [Some(0.0), Some(100.0)],
            options(100.0),
            Default::default(),
        )
        .unwrap();
    sequence
        .keyframes(
            2,
            [Some(0.0), Some(200.0)],
            options(100.0),
            Position::Absolute(50.0),
        )
        .unwrap();
    sequence
}
fn values() -> BTreeMap<u64, MotionValue> {
    BTreeMap::from([
        (1, MotionValue::new(0.0).unwrap()),
        (2, MotionValue::new(0.0).unwrap()),
    ])
}
fn near(value: f64, expected: f64) {
    assert!((value - expected).abs() < 1e-9, "{value} != {expected}");
}
#[test]
fn group_controls_share_the_existing_clock_and_control_drop_preserves_scope_work() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let group = runtime
        .animate_sequence(&scope, &plan(), &values, Default::default(), None)
        .unwrap();
    assert_eq!(runtime.task_count(), 2);
    group.pause().unwrap();
    group.seek(75.0).unwrap();
    runtime.update(0.0).unwrap();
    near(values[&1].get(), 75.0);
    near(values[&2].get(), 50.0);
    assert!(!runtime.has_running());
    group.set_speed(2.0).unwrap();
    group.play().unwrap();
    runtime.update(0.0).unwrap();
    drop(group);
    runtime.update(25.0).unwrap();
    near(values[&1].get(), 100.0);
    near(values[&2].get(), 150.0);
    runtime.retire(&scope).unwrap();
    assert_eq!(runtime.task_count(), 0);
    assert!(!runtime.has_running());
}
#[test]
fn group_completion_waits_for_all_derived_and_host_outputs_and_rearms_per_actual_run() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let reject = Rc::new(Cell::new(true));
    let rejecting = reject.clone();
    let sum = runtime
        .values()
        .derive(&[values[&1].clone(), values[&2].clone()], move |values| {
            let sum = values.iter().sum::<f64>();
            if sum > 299.0 && rejecting.get() {
                return Err(Error::OutputRejected);
            }
            Ok(sum)
        })
        .unwrap();
    let accepted = Rc::new(Cell::new(0.0));
    let observed = accepted.clone();
    let completed = Rc::new(Cell::new(0));
    let count = completed.clone();
    let group = runtime
        .animate_sequence(
            &scope,
            &plan(),
            &values,
            Default::default(),
            Some(Box::new(move || {
                near(observed.get(), 300.0);
                count.set(count.get() + 1);
            })),
        )
        .unwrap();
    group.complete().unwrap();
    assert!(
        runtime
            .update_with_commit(0.0, || {
                accepted.set(sum.get());
                Ok(())
            })
            .is_err()
    );
    assert_eq!(completed.get(), 0);
    reject.set(false);
    runtime
        .update_with_commit(0.0, || {
            accepted.set(sum.get());
            Ok(())
        })
        .unwrap();
    assert_eq!(completed.get(), 1);
    group.play().unwrap();
    group.complete().unwrap();
    runtime
        .update_with_commit(0.0, || {
            accepted.set(sum.get());
            Ok(())
        })
        .unwrap();
    assert_eq!(completed.get(), 2);
    group.handles()[0].play().unwrap();
    group.handles()[0].complete().unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(
        completed.get(),
        3,
        "individual replay still has a real runtime run identity"
    );
}
#[test]
fn invalid_missing_or_aliased_bindings_preserve_existing_value_drivers() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let prior = runtime
        .animate(
            &scope,
            &values[&1],
            Keyframes::new([0.0, 20.0], 100.0).unwrap(),
            Default::default(),
        )
        .unwrap();
    let missing = BTreeMap::from([(1, values[&1].clone())]);
    assert!(matches!(
        runtime.animate_sequence(&scope, &plan(), &missing, Default::default(), None),
        Err(Error::MissingBinding)
    ));
    let aliases = BTreeMap::from([(1, values[&1].clone()), (2, values[&1].clone())]);
    assert!(matches!(
        runtime.animate_sequence(&scope, &plan(), &aliases, Default::default(), None),
        Err(Error::DuplicateBinding)
    ));
    assert!(values[&1].ptr_eq(&values[&1].clone()));
    assert!(!values[&1].ptr_eq(&values[&2]));
    assert!(prior.is_alive());
    assert_eq!(runtime.task_count(), 1);
    let invalid = PlaybackOptions {
        repeat_delay: -1.0,
        ..Default::default()
    };
    assert!(
        runtime
            .animate_sequence(&scope, &plan(), &values, invalid, None)
            .is_err()
    );
    assert!(prior.is_alive());
}
#[test]
fn reentrant_retirement_during_registration_rolls_back_every_new_group_driver() {
    let values = values();
    let retired = values[&2].clone();
    let armed = Rc::new(Cell::new(false));
    let enabled = armed.clone();
    let mut runtime = Runtime::with_wake(Some(Rc::new(move || {
        if enabled.replace(false) {
            retired.destroy();
        }
    })));
    let scope = runtime.scope();
    armed.set(true);
    assert!(matches!(
        runtime.animate_sequence(&scope, &plan(), &values, Default::default(), None),
        Err(Error::Retired)
    ));
    assert_eq!(runtime.task_count(), 0);
    assert!(!runtime.has_running());
}
#[test]
fn retirement_or_replacement_cannot_complete_a_stale_group() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let completed = Rc::new(Cell::new(0));
    let observed = completed.clone();
    let group = runtime
        .animate_sequence(
            &scope,
            &plan(),
            &values,
            Default::default(),
            Some(Box::new(move || observed.set(observed.get() + 1))),
        )
        .unwrap();
    let replacement = runtime
        .animate(
            &scope,
            &values[&1],
            Keyframes::new([0.0, 30.0], 100.0).unwrap(),
            Default::default(),
        )
        .unwrap();
    assert!(!group.handles()[0].is_alive());
    assert!(group.is_alive());
    group.complete().unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(completed.get(), 0);
    assert!(replacement.is_alive());
    runtime.retire(&scope).unwrap();
    assert!(!group.is_alive());
    assert!(matches!(group.play(), Err(Error::Retired)));
    assert!(!runtime.has_running());
}
#[test]
fn scope_validation_precedes_sequence_registration_and_infinite_complete_is_atomic() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let mut other = Runtime::new();
    assert!(matches!(
        other.animate_sequence(&scope, &plan(), &values, Default::default(), None),
        Err(Error::ForeignScope)
    ));
    let group = runtime
        .animate_sequence(
            &scope,
            &plan(),
            &values,
            PlaybackOptions {
                repeat: None,
                ..Default::default()
            },
            None,
        )
        .unwrap();
    assert!(matches!(group.complete(), Err(Error::InvalidDuration)));
    assert!(!group.has_pending());
    group.stop().unwrap();
    runtime.update(0.0).unwrap();
    assert!(!runtime.has_running());
    runtime.retire(&scope).unwrap();
    assert!(matches!(
        runtime.animate_sequence(&scope, &plan(), &values, Default::default(), None),
        Err(Error::Retired)
    ));
}
#[test]
fn reversed_and_mirrored_group_repeats_reuse_compiled_tracks() {
    for mode in [Repeat::Reverse, Repeat::Mirror] {
        let mut runtime = Runtime::new();
        let scope = runtime.scope();
        let values = values();
        let group = runtime
            .animate_sequence(
                &scope,
                &plan(),
                &values,
                PlaybackOptions {
                    repeat: Some(1),
                    repeat_type: mode,
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        group.complete().unwrap();
        runtime.update(0.0).unwrap();
        near(values[&1].get(), 0.0);
        near(values[&2].get(), 0.0);
        assert!(group.is_finished());
        assert!(!runtime.has_running());
    }
}
#[test]
fn commands_from_another_completion_do_not_suppress_an_already_accepted_group_run() {
    use std::cell::RefCell;
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let values = values();
    let controls = Rc::new(RefCell::new(None::<AnimationGroup>));
    let deferred = controls.clone();
    let earlier = runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || {
                deferred.borrow().as_ref().unwrap().pause().unwrap();
            })),
        )
        .unwrap();
    let completed = Rc::new(Cell::new(0));
    let observed = completed.clone();
    let group = runtime
        .animate_sequence(
            &scope,
            &plan(),
            &values,
            Default::default(),
            Some(Box::new(move || observed.set(observed.get() + 1))),
        )
        .unwrap();
    *controls.borrow_mut() = Some(group.clone());
    earlier.complete().unwrap();
    group.complete().unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(
        completed.get(),
        1,
        "callbacks queue next-frame commands; the accepted terminal outputs still complete this run"
    );
    runtime.update(0.0).unwrap();
    assert_eq!(completed.get(), 1);
}
