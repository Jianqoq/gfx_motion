use gfx_motion::*;
use std::{cell::Cell, rc::Rc};
#[test]
fn failed_derived_output_defers_completion_without_resampling_accepted_task_outputs() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let bad = Rc::new(Cell::new(false));
    let reject = bad.clone();
    let derived = runtime
        .values()
        .derive(std::slice::from_ref(&value), move |v| {
            if reject.get() {
                Err(Error::NonFinite)
            } else {
                Ok(v[0] * 2.0)
            }
        })
        .unwrap();
    let completed = Rc::new(Cell::new(0));
    let callback = completed.clone();
    let published = Rc::new(Cell::new(0));
    let output_count = published.clone();
    let output = value.clone();
    runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            move |sample, time| {
                output_count.set(output_count.get() + 1);
                output.set(sample.value, time)?;
                Ok(())
            },
            Some(Box::new(move || callback.set(callback.get() + 1))),
        )
        .unwrap();
    bad.set(true);
    assert_eq!(runtime.update(100.0), Err(Error::NonFinite));
    assert_eq!(
        completed.get(),
        0,
        "a rejected value graph is still an unaccepted frame output"
    );
    assert_eq!(derived.get(), 0.0);
    assert_eq!(published.get(), 1);
    assert!(runtime.has_running());
    bad.set(false);
    runtime.update(101.0).unwrap();
    assert_eq!(derived.get(), 2.0);
    assert_eq!(completed.get(), 1);
    assert_eq!(published.get(), 1);
    runtime.update(102.0).unwrap();
    assert_eq!(completed.get(), 1);
    assert!(!runtime.has_running());
}
#[test]
fn host_commit_precedes_completion_and_failed_commits_retry_without_resampling() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let published = Rc::new(Cell::new(0));
    let outputs = published.clone();
    let committed = Rc::new(Cell::new(false));
    let state = committed.clone();
    let completed = Rc::new(Cell::new(0));
    let callback = completed.clone();
    runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            move |_, _| {
                outputs.set(outputs.get() + 1);
                Ok(())
            },
            Some(Box::new(move || {
                assert!(state.get());
                callback.set(callback.get() + 1);
            })),
        )
        .unwrap();
    assert_eq!(
        runtime.update_with_commit(100.0, || Err(Error::OutputRejected)),
        Err(Error::OutputRejected)
    );
    assert_eq!(published.get(), 1);
    assert_eq!(completed.get(), 0);
    assert!(runtime.has_running());
    runtime
        .update_with_commit(101.0, || {
            committed.set(true);
            Ok(())
        })
        .unwrap();
    assert_eq!(published.get(), 1);
    assert_eq!(completed.get(), 1);
    assert!(!runtime.has_running());
}
#[test]
fn retirement_and_new_runs_cannot_deliver_stale_rejected_completions() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let completed = Rc::new(Cell::new(0));
    let count = completed.clone();
    let handle = runtime
        .register(
            &scope,
            Spring::new(0.0, 1.0, Default::default()).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || count.set(count.get() + 1))),
        )
        .unwrap();
    handle.complete().unwrap();
    assert!(
        runtime
            .update_with_commit(1.0, || Err(Error::OutputRejected))
            .is_err()
    );
    handle.retarget(2.0).unwrap();
    runtime.update(2.0).unwrap();
    assert_eq!(completed.get(), 0);
    handle.complete().unwrap();
    assert!(
        runtime
            .update_with_commit(3.0, || Err(Error::OutputRejected))
            .is_err()
    );
    runtime.retire(&scope).unwrap();
    assert!(!runtime.has_running());
    runtime.update(4.0).unwrap();
    assert_eq!(completed.get(), 0);
}
#[test]
fn seeking_away_from_a_rejected_terminal_sample_cannot_deliver_its_completion() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let completed = Rc::new(Cell::new(0));
    let count = completed.clone();
    let handle = runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || count.set(count.get() + 1))),
        )
        .unwrap();
    assert!(
        runtime
            .update_with_commit(100.0, || Err(Error::OutputRejected))
            .is_err()
    );
    handle.seek(50.0).unwrap();
    runtime.update(101.0).unwrap();
    assert_eq!(completed.get(), 0);
    handle.complete().unwrap();
    runtime.update(102.0).unwrap();
    assert_eq!(completed.get(), 1);
}
