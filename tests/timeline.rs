use gfx_motion::{timeline::*, *};
fn linear(a: f64, b: f64) -> Keyframes {
    Keyframes::new([a, b], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}
#[test]
fn sequence_resolves_labels_relative_time_and_overlap_per_track() {
    let mut sequence = Sequence::default();
    sequence
        .add(
            1,
            linear(0.0, 100.0),
            Default::default(),
            Position::Absolute(0.0),
        )
        .unwrap()
        .label("overlap", Position::WithPrevious(50.0))
        .unwrap()
        .add(
            2,
            linear(0.0, 100.0),
            Default::default(),
            Position::Label("overlap".into(), 0.0),
        )
        .unwrap()
        .add(
            1,
            linear(50.0, 0.0),
            Default::default(),
            Position::WithPrevious(0.0),
        )
        .unwrap();
    let values = sequence.sample(75.0).unwrap();
    assert!((values[0].1.value - 37.5).abs() < 1e-12);
    assert!((values[1].1.value - 25.0).abs() < 1e-12);
    assert!((sequence.duration() - 150.0).abs() < 1e-12);
    assert!(
        sequence
            .sample(sequence.duration())
            .unwrap()
            .iter()
            .all(|(_, sample)| sample.done)
    );
    assert!(
        sequence
            .label("bad", Position::Label("missing".into(), 0.0))
            .is_err()
    );
}
#[test]
fn centered_stagger_is_symmetric_and_singletons_have_no_delay() {
    let options = StaggerOptions {
        from: StaggerOrigin::Center,
        ..Default::default()
    };
    assert_eq!(
        Stagger::new(10.0, 1, options).unwrap().delay(0).unwrap(),
        0.0
    );
    let plan = Stagger::new(10.0, 5, options).unwrap();
    assert_eq!(plan.delay(0).unwrap(), 20.0);
    assert_eq!(plan.delay(2).unwrap(), 0.0);
    assert_eq!(plan.delay(4).unwrap(), 20.0);
    assert!(Stagger::new(10.0, 0, options).is_err());
}
#[test]
fn eased_stagger_uses_total_count_instead_of_maximum_distance() {
    // Source stagger.ts normalizes a one-dimensional wave by total, not total - 1.
    let expected = Ease::EaseIn.sample(0.25).unwrap() * 400.0;
    let plan = Stagger::new(
        100.0,
        4,
        StaggerOptions {
            ease: Some(Ease::EaseIn),
            ..Default::default()
        },
    )
    .unwrap();
    assert!((plan.delay(1).unwrap() - expected).abs() < 1e-12);
}
