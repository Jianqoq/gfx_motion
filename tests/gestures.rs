use gfx_motion::{
    Error,
    gestures::*,
    layout::{Axis, Box2},
};

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

#[test]
fn threshold_delta_and_pre_update_velocity_match_motion() {
    let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
    assert!(pan.update(point(2.0, 0.0), 10.0).unwrap().is_none());
    let first = pan.update(point(3.0, 0.0), 20.0).unwrap().unwrap();
    assert!(first.started);
    assert_eq!(first.info.delta.x, 3.0);
    assert_eq!(first.info.velocity.x, 0.0);
    let second = pan.update(point(8.0, 0.0), 30.0).unwrap().unwrap();
    assert!(!second.started);
    assert_eq!(second.info.delta.x, 5.0);
    assert_eq!(second.info.velocity.x, 150.0);
    let end = pan.finish(point(10.0, 0.0), 40.0, false).unwrap();
    let info = end.info.unwrap();
    assert!(end.started);
    assert_eq!(info.delta.x, 2.0);
    assert_eq!(info.offset.x, 10.0);
    assert_eq!(info.velocity.x, 8.0 / 0.03);
}

#[test]
fn hold_then_flick_and_velocity_window_keep_the_correct_boundary() {
    let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
    pan.update(point(5.0, 0.0), 1000.0).unwrap();
    pan.update(point(25.0, 0.0), 1010.0).unwrap();
    let fast = pan.update(point(45.0, 0.0), 1020.0).unwrap().unwrap();
    assert_eq!(fast.info.velocity.x, 2000.0);
    for i in 1..=1000 {
        pan.update(point(45.0 + i as f64, 0.0), 1020.0 + i as f64 * 10.0)
            .unwrap();
    }
    let end = pan.finish(point(1045.0, 0.0), 11030.0, false).unwrap();
    assert!((end.info.unwrap().velocity.x - 100.0).abs() < 1e-10);
}

#[test]
fn cancellation_click_and_subthreshold_session_have_distinct_end_semantics() {
    let click = PanSession::new(Point::ZERO, 0.0, 3.0)
        .unwrap()
        .finish(point(50.0, 0.0), 1.0, false)
        .unwrap();
    assert_eq!(click.info, None);
    let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
    pan.update(point(1.0, 0.0), 1.0).unwrap();
    let end = pan.finish(point(f64::NAN, f64::NAN), 2.0, true).unwrap();
    assert!(end.cancelled);
    assert!(!end.started);
    assert_eq!(end.info.unwrap().point, point(1.0, 0.0));
}

#[test]
fn scroll_compensation_and_invalid_updates_are_atomic() {
    let mut pan = PanSession::new(point(10.0, 20.0), 5.0, 3.0).unwrap();
    pan.compensate_scroll(point(5.0, 10.0)).unwrap();
    assert_eq!(pan.update(point(f64::NAN, 0.0), 6.0), Err(Error::NonFinite));
    assert_eq!(pan.update(point(10.0, 20.0), 4.0), Err(Error::InvalidTime));
    let first = pan.update(point(10.0, 20.0), 6.0).unwrap().unwrap();
    assert_eq!(first.info.offset, point(5.0, 10.0));
    assert_eq!(first.info.velocity, Point::ZERO);
    assert!(PanSession::new(Point::ZERO, 0.0, -1.0).is_err());
    let mut extreme = PanSession::new(point(-f64::MAX, 0.0), 0.0, 3.0).unwrap();
    assert_eq!(
        extreme.update(point(f64::MAX, 0.0), 1.0),
        Err(Error::NonFinite)
    );
    assert!(
        extreme
            .update(point(-f64::MAX, 0.0), 1.0)
            .unwrap()
            .is_none()
    );
}

#[test]
fn constraints_are_per_edge_and_smaller_containers_flip_bounds() {
    let bounds = AxisConstraints::new(Some(-10.0), Some(20.0)).unwrap();
    assert_eq!(bounds.apply(-30.0, Elastic::default()).unwrap(), -17.0);
    assert_eq!(bounds.apply(40.0, Elastic::RIGID).unwrap(), 20.0);
    assert_eq!(
        bounds.apply(40.0, Elastic { min: 0.0, max: 0.5 }).unwrap(),
        30.0
    );
    let axis = |min, max| Axis { min, max };
    let big = AxisConstraints::from_viewport(axis(20.0, 120.0), axis(0.0, 200.0)).unwrap();
    assert_eq!(
        big,
        AxisConstraints {
            min: Some(-20.0),
            max: Some(80.0)
        }
    );
    let small = AxisConstraints::from_viewport(axis(20.0, 120.0), axis(30.0, 60.0)).unwrap();
    assert_eq!(
        small,
        AxisConstraints {
            min: Some(-60.0),
            max: Some(10.0)
        }
    );
    assert!(
        Constraints::from_viewport(
            Box2 {
                x: axis(1.0, 0.0),
                y: axis(0.0, 1.0)
            },
            Box2 {
                x: axis(0.0, 1.0),
                y: axis(0.0, 1.0)
            }
        )
        .is_err()
    );
    assert!(AxisConstraints::new(Some(2.0), Some(1.0)).is_err());
    assert!(bounds.apply(1.0, Elastic::uniform(f64::NAN)).is_err());
}

#[test]
fn direction_lock_checks_y_first_and_threshold_is_strict() {
    assert_eq!(DragAxis::lock(point(10.0, 10.0), 10.0).unwrap(), None);
    assert_eq!(
        DragAxis::lock(point(11.0, 10.0), 10.0).unwrap(),
        Some(DragAxis::X)
    );
    assert_eq!(
        DragAxis::lock(point(50.0, -11.0), 10.0).unwrap(),
        Some(DragAxis::Y)
    );
    assert!(DragAxis::lock(Point::ZERO, -1.0).is_err());
}
