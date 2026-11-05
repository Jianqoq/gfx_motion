use gfx_motion::MotionValue;
#[test]
fn dropping_a_listener_can_drop_another_listener_on_the_same_value() {
    let value = MotionValue::new(0.0).unwrap();
    let first = value.subscribe(|_| {}).unwrap();
    let second = value
        .subscribe(move |_| {
            let _held = &first;
        })
        .unwrap();
    drop(second);
    value.set(1.0, 1.0).unwrap();
}
