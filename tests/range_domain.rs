use gfx_motion::Ease;
use gfx_motion::interpolate::{InterpolationRange, Interpolator, RangeSample};

#[test]
fn range_indices_keep_the_original_payload_order() {
    let range = InterpolationRange::new([10.0, 5.0, 0.0]).unwrap();
    assert_eq!(
        range.sample(7.5).unwrap(),
        RangeSample {
            from: 1,
            to: 0,
            progress: 0.5
        }
    );
    assert_eq!(
        range.sample(2.5).unwrap(),
        RangeSample {
            from: 2,
            to: 1,
            progress: 0.5
        }
    );
    assert_eq!(range.sample(100.0).unwrap().progress, 1.0);
}

#[test]
fn range_steps_and_extrapolation_follow_the_pinned_interpolator() {
    let range = InterpolationRange::new([0.0, 0.0, 1.0])
        .unwrap()
        .clamp(false);
    assert_eq!(
        range.sample(-1.0).unwrap(),
        RangeSample {
            from: 0,
            to: 0,
            progress: 0.0
        }
    );
    assert_eq!(
        range.sample(0.0).unwrap(),
        RangeSample {
            from: 1,
            to: 2,
            progress: 0.0
        }
    );
    assert_eq!(range.sample(2.0).unwrap().progress, 2.0);
    assert_eq!(
        InterpolationRange::new([4.0])
            .unwrap()
            .sample(-3.0)
            .unwrap()
            .from,
        0
    );
}

#[test]
fn domains_validate_configuration_and_nonfinite_samples() {
    assert!(InterpolationRange::new([]).is_err());
    assert!(InterpolationRange::new([0.0, f64::NAN]).is_err());
    assert!(InterpolationRange::new([0.0, 2.0, 1.0]).is_err());
    assert!(
        InterpolationRange::new([0.0, 1.0])
            .unwrap()
            .sample(f64::INFINITY)
            .is_err()
    );
}

#[test]
fn local_easing_preserves_offsets_precision_and_overshoot() {
    let values = Interpolator::new([0.0, 0.5, 1.0], [-1.0, 1.0, -1.0])
        .unwrap()
        .easing(Ease::BackOut)
        .unwrap();
    assert_eq!(values.sample(0.5).unwrap(), 1.0);
    assert!(values.sample(0.25).unwrap() > 1.0);
    let linear = Interpolator::new([0.0, 1.0], [-1.0, 1.0]).unwrap();
    assert!((linear.sample(0.500001).unwrap() - 0.000002).abs() < 1e-15);
}
