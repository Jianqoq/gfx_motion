use gfx_motion::{MotionValue, value::ValueGraph};
use std::{cell::Cell, rc::Rc};
struct Released(Rc<Cell<bool>>);
impl Drop for Released {
    fn drop(&mut self) {
        self.0.set(true);
    }
}
#[test]
fn dropping_a_derived_value_releases_its_producer_without_another_frame() {
    let flag = Rc::new(Cell::new(false));
    let released = Released(flag.clone());
    let source = MotionValue::new(1.0).unwrap();
    let mut graph = ValueGraph::default();
    let output = graph
        .derive(&[source], move |values| {
            let _ = &released;
            Ok(values[0])
        })
        .unwrap();
    drop(output);
    assert!(flag.get());
}
#[test]
fn destroying_the_graph_releases_producers_even_when_outputs_are_retained() {
    let flag = Rc::new(Cell::new(false));
    let released = Released(flag.clone());
    let source = MotionValue::new(1.0).unwrap();
    let mut graph = ValueGraph::default();
    let output = graph
        .derive(&[source], move |values| {
            let _ = &released;
            Ok(values[0])
        })
        .unwrap();
    drop(graph);
    assert!(flag.get());
    assert_eq!(output.get(), 1.0);
}
