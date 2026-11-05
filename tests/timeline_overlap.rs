use gfx_motion::{timeline::*, *};
fn linear(from: f64, to: f64, duration: f64) -> Keyframes {
    Keyframes::new([from, to], duration)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}
#[test]
fn shorter_overlapping_segments_preserve_later_original_keyframes() {
    // Pinned createAnimationsFromSequence compiles [0,1000,0,1000] at [0,.25,.5,1].
    // Selecting only the latest clip discarded the final 200ms keyframe permanently.
    let mut sequence = Sequence::default();
    sequence
        .add(
            1,
            linear(0.0, 1000.0, 200.0),
            Default::default(),
            Position::Absolute(0.0),
        )
        .unwrap();
    sequence
        .add(
            1,
            linear(1000.0, 0.0, 50.0),
            Default::default(),
            Position::Absolute(50.0),
        )
        .unwrap();
    assert_eq!(sequence.duration(), 200.0);
    assert_eq!(sequence.sample(150.0).unwrap()[0].1.value, 500.0);
}
#[test]
fn an_overlapping_segment_rewrites_the_interpolation_leading_into_its_start() {
    let mut sequence = Sequence::default();
    sequence
        .add(
            1,
            linear(0.0, 1000.0, 200.0),
            Default::default(),
            Position::Absolute(0.0),
        )
        .unwrap();
    sequence
        .add(
            1,
            linear(1000.0, 0.0, 50.0),
            Default::default(),
            Position::Absolute(50.0),
        )
        .unwrap();
    assert_eq!(
        sequence.sample(25.0).unwrap()[0].1.value,
        500.0,
        "the compiled timeline interpolates to the inserted start keyframe"
    );
}
