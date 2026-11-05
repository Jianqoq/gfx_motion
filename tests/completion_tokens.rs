use gfx_motion::{CompletionStatus as Status, *};
use std::{cell::Cell, rc::Rc};
fn register(runtime: &mut Runtime, scope: &Scope) -> AnimationHandle {
    runtime
        .register(
            scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            None,
        )
        .unwrap()
}
#[test]
fn tokens_wait_for_host_acceptance_and_remain_resolved_across_replay() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let handle = register(&mut runtime, &scope);
    let first = handle.completion().unwrap();
    assert_eq!(
        runtime.update_with_commit(100.0, || Err(Error::OutputRejected)),
        Err(Error::OutputRejected)
    );
    assert_eq!(first.status(), Status::Pending);
    runtime.update(200.0).unwrap();
    assert!(first.is_complete());
    handle.play().unwrap();
    runtime.update(200.0).unwrap();
    let second = handle.completion().unwrap();
    assert_eq!(second.status(), Status::Pending);
    assert!(first.is_complete());
    runtime.update(300.0).unwrap();
    assert!(second.is_complete());
    assert!(first.is_complete());
}
#[test]
fn pause_resume_and_redundant_play_preserve_the_pending_run() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let handle = register(&mut runtime, &scope);
    let token = handle.completion().unwrap();
    runtime.update(20.0).unwrap();
    handle.pause().unwrap();
    runtime.update(20.0).unwrap();
    assert_eq!(token.status(), Status::Pending);
    handle.play().unwrap();
    runtime.update(40.0).unwrap();
    handle.play().unwrap();
    runtime.update(40.0).unwrap();
    runtime.update(120.0).unwrap();
    assert!(token.is_complete());
}
#[test]
fn pending_tokens_cancel_on_stop_cancel_retarget_and_immediate_scope_retirement() {
    for action in 0..4 {
        let mut runtime = Runtime::new();
        let scope = runtime.scope();
        let handle = runtime
            .register(
                &scope,
                Spring::new(0.0, 10.0, Default::default()).unwrap(),
                Default::default(),
                |_, _| Ok(()),
                None,
            )
            .unwrap();
        let token = handle.completion().unwrap();
        match action {
            0 => handle.stop().unwrap(),
            1 => handle.cancel().unwrap(),
            2 => handle.retarget(20.0).unwrap(),
            _ => scope.retire(),
        }
        if action == 3 {
            assert_eq!(token.status(), Status::Cancelled);
        } else {
            runtime.update(0.0).unwrap();
            assert_eq!(token.status(), Status::Cancelled);
        }
    }
}
#[test]
fn completion_callbacks_observe_accepted_tokens_before_their_next_frame_commands() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let token_slot = Rc::new(std::cell::RefCell::new(None::<CompletionToken>));
    let read = token_slot.clone();
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let handle = runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 0.0).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || {
                assert!(read.borrow().as_ref().unwrap().is_complete());
                count.set(count.get() + 1);
            })),
        )
        .unwrap();
    *token_slot.borrow_mut() = handle.completion();
    runtime.update(0.0).unwrap();
    assert_eq!(calls.get(), 1);
}

#[test]
fn jump_cancels_the_old_run_and_prepares_a_new_dormant_completion() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let handle = runtime
        .register(
            &scope,
            Spring::new(0.0, 10.0, Default::default()).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || count.set(count.get() + 1))),
        )
        .unwrap();
    let old = handle.completion().unwrap();
    handle.jump(3.0).unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(old.status(), Status::Cancelled);
    let next = handle.completion().unwrap();
    assert_eq!(next.status(), Status::Pending);
    assert_eq!(calls.get(), 0);
    handle.play().unwrap();
    runtime.update(0.0).unwrap();
    assert!(next.is_complete());
    assert_eq!(calls.get(), 1);
    handle.jump(4.0).unwrap();
    runtime.update(0.0).unwrap();
    handle.play().unwrap();
    runtime.update(0.0).unwrap();
    assert!(next.is_complete());
    assert_eq!(calls.get(), 2);
}
