use gfx_motion::{Error, MotionValue, WeakMotionValue};
use std::{cell::Cell, rc::Rc};
struct Source {
    output: WeakMotionValue,
    dropped: Rc<Cell<usize>>,
}
impl Drop for Source {
    fn drop(&mut self) {
        if let Some(value) = self.output.upgrade() {
            assert!(value.get().is_finite());
        }
        self.dropped.set(self.dropped.get() + 1);
    }
}
#[test]
fn source_replacement_and_destroy_drop_resources_outside_the_value_borrow() {
    let value = MotionValue::new(10.0).unwrap();
    let dropped = Rc::new(Cell::new(0));
    for _ in 0..2 {
        value
            .attach_source(Rc::new(Source {
                output: value.downgrade(),
                dropped: dropped.clone(),
            }))
            .unwrap();
    }
    assert_eq!(dropped.get(), 1);
    value.destroy();
    assert_eq!(dropped.get(), 2);
    assert_eq!(
        value.attach_source(Rc::new(Source {
            output: value.downgrade(),
            dropped: dropped.clone()
        })),
        Err(Error::Retired)
    );
    assert_eq!(dropped.get(), 3);
}
#[test]
fn last_output_drop_retires_its_source_without_a_frame_or_strong_cycle() {
    let value = MotionValue::new(10.0).unwrap();
    let dropped = Rc::new(Cell::new(0));
    let weak = value.downgrade();
    value
        .attach_source(Rc::new(Source {
            output: weak.clone(),
            dropped: dropped.clone(),
        }))
        .unwrap();
    let other = value.clone();
    drop(value);
    assert_eq!(dropped.get(), 0);
    drop(other);
    assert!(weak.upgrade().is_none());
    assert_eq!(dropped.get(), 1);
}
#[test]
fn host_attachment_time_seeds_velocity_and_rejects_earlier_updates() {
    let value = MotionValue::new_at(10.0, 1000.0).unwrap();
    assert_eq!(value.set(20.0, 999.0), Err(Error::InvalidTime));
    value.set(20.0, 1010.0).unwrap();
    assert_eq!(value.velocity(1010.0), 1000.0);
    value.set(20.0, 1010.0).unwrap();
    assert_eq!(value.velocity(1011.0), 1000.0);
    assert!(MotionValue::new_at(0.0, f64::NAN).is_err());
}
