use gfx_motion::{value::ValueGraph, *};
use std::{cell::Cell, rc::Rc};
#[test]
fn diamond_dependencies_coalesce_and_are_evaluated_after_all_inputs() {
    let x = MotionValue::new(1.0).unwrap();
    let y = MotionValue::new(2.0).unwrap();
    let mut graph = ValueGraph::default();
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let sum = graph
        .derive(&[x.clone(), y.clone()], move |v| {
            count.set(count.get() + 1);
            Ok(v[0] + v[1])
        })
        .unwrap();
    let double = graph
        .derive(std::slice::from_ref(&sum), |v| Ok(v[0] * 2.0))
        .unwrap();
    let result = graph
        .derive(&[sum.clone(), double.clone()], |v| Ok(v[0] + v[1]))
        .unwrap();
    x.set(5.0, 10.0).unwrap();
    y.set(10.0, 10.0).unwrap();
    x.set(10.0, 10.0).unwrap();
    graph.flush(10.0).unwrap();
    assert_eq!(result.get(), 60.0);
    assert_eq!(calls.get(), 2);
    graph.flush(10.0).unwrap();
    assert_eq!(calls.get(), 2);
}
#[test]
fn invalid_derived_values_preserve_last_output_and_recover() {
    let x = MotionValue::new(1.0).unwrap();
    let mut graph = ValueGraph::default();
    let result = graph
        .derive(std::slice::from_ref(&x), |v| Ok(1.0 / v[0]))
        .unwrap();
    x.set(0.0, 1.0).unwrap();
    assert!(graph.flush(1.0).is_err());
    assert_eq!(result.get(), 1.0);
    x.set(2.0, 2.0).unwrap();
    graph.flush(2.0).unwrap();
    assert_eq!(result.get(), 0.5);
}
