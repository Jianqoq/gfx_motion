use gfx_motion::*;
use std::rc::Rc;
#[test]
fn a_value_retired_by_a_registration_wake_leaves_no_orphan_task() {
    let value = MotionValue::new(0.0).unwrap();
    let retired = value.clone();
    let mut runtime = Runtime::with_wake(Some(Rc::new(move || retired.destroy())));
    let scope = runtime.scope();
    assert!(
        runtime
            .animate(
                &scope,
                &value,
                Spring::new(0.0, 1.0, Default::default()).unwrap(),
                Default::default()
            )
            .is_err()
    );
    assert_eq!(runtime.task_count(), 0);
}
#[test]
fn replacement_wake_retirement_cannot_publish_a_successful_registration() {
    use std::cell::{Cell, RefCell};
    for retire_scope in [false, true] {
        let value = MotionValue::new(0.0).unwrap();
        let retired = value.clone();
        let target = Rc::new(RefCell::new(None::<Scope>));
        let scoped = target.clone();
        let armed = Rc::new(Cell::new(0));
        let calls = armed.clone();
        let mut runtime = Runtime::with_wake(Some(Rc::new(move || {
            if calls.get() == 0 {
                return;
            }
            let call = calls.get();
            calls.set(call + 1);
            if call == 2 {
                if retire_scope {
                    scoped.borrow().as_ref().unwrap().retire();
                } else {
                    retired.destroy();
                }
            }
        })));
        let original = runtime.scope();
        let replacing = runtime.scope();
        *target.borrow_mut() = Some(replacing.clone());
        let prior = runtime
            .animate(
                &original,
                &value,
                Keyframes::new([0.0, 1.0], 100.0).unwrap(),
                Default::default(),
            )
            .unwrap();
        armed.set(1);
        assert!(
            matches!(
                runtime.animate(
                    &replacing,
                    &value,
                    Keyframes::new([0.0, 2.0], 100.0).unwrap(),
                    Default::default()
                ),
                Err(Error::Retired)
            ),
            "the displaced driver's wake invalidated the new registration"
        );
        assert!(!prior.is_alive());
        runtime.update(0.0).unwrap();
        assert_eq!(runtime.task_count(), 0);
        assert!(!runtime.has_running());
    }
}
