use gfx_motion::{timeline::*, *};
use std::collections::BTreeMap;
fn options(duration: f64) -> SegmentOptions {
    SegmentOptions {
        duration,
        easing: vec![Ease::Linear],
        ..Default::default()
    }
}
fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-10, "{actual} != {expected}");
}
#[test]
fn repeat_boundaries_keep_the_upstream_time_domain_without_epsilon_snapping() {
    let mut sequence = Sequence::default();
    let mut options = options(100.0);
    options.timing.repeat = Some(2);
    sequence
        .keyframes(1, [Some(0.0), Some(100.0)], options, Default::default())
        .unwrap();
    assert_eq!(sequence.duration(), (0.1_f64 * 3.0) * 1000.0);
    near(sequence.sample(100.0).unwrap()[0].1.value, 100.0);
    assert!(
        sequence
            .sample(f64::from_bits(100.0_f64.to_bits() + 2))
            .unwrap()[0]
            .1
            .value
            < 1e-10
    );
}
#[test]
fn failed_segments_and_nested_or_parallel_plans_preserve_the_accepted_timeline() {
    let mut sequence = Sequence::default();
    sequence
        .keyframes(
            1,
            [Some(0.0), Some(100.0)],
            options(100.0),
            Default::default(),
        )
        .unwrap();
    let before = sequence.sample(50.0).unwrap()[0].1;
    assert!(
        sequence
            .keyframes(
                2,
                [Some(f64::NAN), Some(2.0)],
                options(100.0),
                Default::default()
            )
            .is_err()
    );
    assert!(
        sequence
            .keyframes(
                2,
                [Some(0.0), Some(1.0)],
                options(f64::MAX),
                Position::Absolute(f64::MAX)
            )
            .is_err()
    );
    assert!(
        sequence
            .nested(Position::Absolute(50.0), |nested| {
                nested.keyframes(
                    2,
                    [Some(0.0), Some(1.0)],
                    options(100.0),
                    Default::default(),
                )?;
                Err(Error::OutputRejected)
            })
            .is_err()
    );
    assert!(
        sequence
            .parallel(
                [
                    ValueSegment {
                        track: 2,
                        values: vec![Some(0.0), Some(1.0)],
                        options: options(100.0)
                    },
                    ValueSegment {
                        track: 3,
                        values: vec![Some(f64::INFINITY), Some(1.0)],
                        options: options(100.0)
                    },
                ],
                Default::default()
            )
            .is_err()
    );
    assert_eq!(sequence.duration(), 100.0);
    assert_eq!(sequence.sample(50.0).unwrap(), &[(1, before)]);
}
#[test]
fn invalid_timing_rejects_before_clamping_and_exact_labels_precede_offset_parsing() {
    let mut sequence = Sequence::default();
    sequence.label("start", Position::Absolute(20.0)).unwrap();
    sequence.label("start+5", Position::Absolute(30.0)).unwrap();
    for position in [
        Position::AfterPrevious(f64::NAN),
        Position::WithPrevious(f64::NEG_INFINITY),
        Position::Label("start".into(), f64::NAN),
    ] {
        assert!(sequence.label("invalid", position).is_err());
        assert_eq!(sequence.label_time("invalid"), None);
    }
    sequence
        .label("exact", Position::Text("start+5".into()))
        .unwrap();
    assert_eq!(sequence.label_time("exact"), Some(30.0));
    sequence
        .label("offset", Position::Text("start-50".into()))
        .unwrap();
    assert_eq!(sequence.label_time("offset"), Some(0.0));
    sequence
        .label("unrecognized", Position::Text("start+1e3".into()))
        .unwrap();
    assert_eq!(sequence.label_time("unrecognized"), Some(0.0));
}
#[test]
fn wildcards_hydrate_from_the_binding_then_previous_absolute_keyframes() {
    let mut sequence = Sequence::default();
    sequence
        .keyframes(
            1,
            [None, Some(100.0), None],
            options(100.0),
            Default::default(),
        )
        .unwrap();
    assert!(sequence.compile(&BTreeMap::new()).is_err());
    let mut compiled = sequence.compile(&BTreeMap::from([(1, 20.0)])).unwrap();
    near(compiled[0].1.sample(25.0).unwrap().value, 60.0);
    near(compiled[0].1.sample(100.0).unwrap().value, 100.0);
}
#[test]
fn compiled_tracks_use_existing_runtime_controls_and_owner_retirement() {
    let mut sequence = Sequence::default();
    sequence
        .keyframes(
            1,
            [Some(0.0), Some(100.0)],
            options(100.0),
            Position::Absolute(50.0),
        )
        .unwrap();
    let (_, track) = sequence.compile(&BTreeMap::new()).unwrap().pop().unwrap();
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(&scope, &value, track, PlaybackOptions::default())
        .unwrap();
    runtime.update(25.0).unwrap();
    assert_eq!(value.get(), 0.0);
    handle.pause().unwrap();
    handle.seek(100.0).unwrap();
    runtime.update(25.0).unwrap();
    near(value.get(), 50.0);
    handle.set_speed(-1.0).unwrap();
    handle.play().unwrap();
    runtime.update(25.0).unwrap();
    runtime.update(75.0).unwrap();
    assert_eq!(value.get(), 0.0);
    runtime.retire(&scope).unwrap();
    assert!(!handle.is_alive());
    assert!(!runtime.has_running());
}
