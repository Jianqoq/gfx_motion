// Generated from unmodified Motion 3a1eeca4692d5a01db86f70f6647af60816ec846. Do not edit samples.
use gfx_motion::{timeline::*, *};
use std::collections::BTreeMap;
fn square(p: f64) -> f64 {
    p * p
}
#[track_caller]
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < expected.abs().max(1.0) * 1e-8,
        "{actual} != {expected}"
    );
}
#[test]
fn pinned_upstream_sequence_compilation_and_sampling() {
    // Case 0
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1000.0)],
                SegmentOptions {
                    duration: 200.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                1,
                vec![Some(1000.0), Some(0.0)],
                SegmentOptions {
                    duration: 50.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Absolute(50.0),
            )
            .unwrap();
        close(sequence.duration(), 200.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 20.0);
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            500.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            500.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            500.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1000.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1000.0,
        );
    }
    // Case 1
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                1,
                vec![Some(200.0), Some(300.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Absolute(200.0),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.018685319546242956,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            0.4474615295891681,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            1.7026609651562965,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            9.346465071882482,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            31.535681257253934,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            62.186186917489,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            131.5356812572539,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            268.46431874274606,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            300.0,
        );
    }
    // Case 2
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 200.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                1,
                vec![Some(100.0), Some(50.0)],
                SegmentOptions {
                    duration: 0.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Absolute(100.0),
            )
            .unwrap();
        close(sequence.duration(), 200.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 5.0);
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            25.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            50.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            75.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            50.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            75.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 3
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 200.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                2,
                vec![Some(10.0), Some(20.0)],
                SegmentOptions {
                    duration: 50.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("<+50".into()),
            )
            .unwrap();
        close(sequence.duration(), 200.0);
        let initial = BTreeMap::from([(1, 3.0), (2, 6.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.8505170457928273,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            4.1751540147450825,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.224220404201704,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            19.85800069776565,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            37.813813082510976,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            54.05347071908789,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            68.46431874274607,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            90.65353492811752,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
        close(tracks.get_mut(&2).unwrap().sample(0.0).unwrap().value, 10.0);
        close(tracks.get_mut(&2).unwrap().sample(1.0).unwrap().value, 10.0);
        close(tracks.get_mut(&2).unwrap().sample(5.0).unwrap().value, 10.0);
        close(
            tracks.get_mut(&2).unwrap().sample(10.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(25.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(50.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(75.0).unwrap().value,
            16.846431874274607,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(100.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(150.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(200.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(250.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(300.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(350.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(500.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(750.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(1000.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(20000.0).unwrap().value,
            20.0,
        );
    }
    // Case 4
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence.label("marker", Default::default()).unwrap();
        sequence
            .keyframes(
                1,
                vec![None, Some(200.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("marker+50".into()),
            )
            .unwrap();
        close(sequence.duration(), 250.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            1.690970533395898,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            8.224220404201704,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            16.057215423753348,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            37.813813082510976,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            68.46431874274607,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.65353492811752,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            168.46431874274606,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            200.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            200.0,
        );
        close(sequence.label_time("marker").unwrap(), 100.0);
    }
    // Case 5
    {
        let mut sequence = Sequence::default();
        sequence
            .label("marker+0.05", Position::Absolute(20.0))
            .unwrap();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("marker+0.05".into()),
            )
            .unwrap();
        close(sequence.duration(), 120.00000000000001);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            0.08224220404201701,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            0.44518596747133704,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            0.7366549246260174,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            0.9377179998632676,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
        close(sequence.label_time("marker+0.05").unwrap(), 20.0);
    }
    // Case 6
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                1,
                vec![Some(300.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("-50".into()),
            )
            .unwrap();
        close(sequence.duration(), 150.00000000000003);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            113.44143924753288,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            205.39295622823812,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            299.99999999999994,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            300.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            300.0,
        );
    }
    // Case 7
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![None, Some(10.0), None, Some(20.0)],
                SegmentOptions {
                    duration: 200.0,
                    times: Some(vec![0.0, 0.25, 0.5, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::Linear, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 200.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 3.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            3.005174464183708,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            3.119186267560941,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            3.4359740009571262,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            5.207497688007775,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            16.846431874274607,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            20.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            20.0,
        );
    }
    // Case 8
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 50.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 150.00000000000003);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            0.24999999999999986,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            0.4999999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            0.9999999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 9
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: -50.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 50.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.5);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.51);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.55);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.6);
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            0.75,
        );
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value, 1.0);
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 10
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .nested(Position::Text("<+50".into()), |sequence| {
                sequence
                    .keyframes(
                        1,
                        vec![None, Some(2.0)],
                        SegmentOptions {
                            duration: 100.0,
                            times: None,
                            easing: vec![Ease::EaseOut],
                            spring: None,
                            timing: SegmentTiming {
                                delay: 0.0,
                                repeat: Some(0),
                                repeat_delay: 0.0,
                                repeat_type: Repeat::Loop,
                            },
                        },
                        Position::Absolute(0.0),
                    )
                    .unwrap();
                sequence
                    .keyframes(
                        2,
                        vec![Some(0.0), Some(10.0)],
                        SegmentOptions {
                            duration: 200.0,
                            times: None,
                            easing: vec![Ease::EaseOut],
                            spring: None,
                            timing: SegmentTiming {
                                delay: 0.0,
                                repeat: Some(0),
                                repeat_delay: 0.0,
                                repeat_type: Repeat::Loop,
                            },
                        },
                        Position::Text("<+50".into()),
                    )
                    .unwrap();
                Ok(())
            })
            .unwrap();
        sequence
            .keyframes(
                3,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 50.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0), (2, 6.0), (3, 9.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            0.7562762616502192,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            1.3692863748549209,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            1.9999999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            2.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            2.0,
        );
        close(tracks.get_mut(&2).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(50.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(75.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&2).unwrap().sample(100.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(150.0).unwrap().value,
            3.7813813082510963,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(200.0).unwrap().value,
            6.846431874274605,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(250.0).unwrap().value,
            9.065353492811749,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(300.0).unwrap().value,
            9.999999999999998,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(350.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(500.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(750.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(1000.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(20000.0).unwrap().value,
            10.0,
        );
        close(tracks.get_mut(&3).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(50.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(75.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&3).unwrap().sample(100.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(150.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(200.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(300.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 11
    {
        let mut sequence = Sequence::default();
        sequence
            .parallel(
                vec![
                    ValueSegment {
                        track: 1,
                        values: vec![Some(0.0), Some(1.0)],
                        options: SegmentOptions {
                            duration: 100.0,
                            times: None,
                            easing: vec![Ease::Linear],
                            spring: None,
                            timing: SegmentTiming {
                                delay: 0.0,
                                repeat: Some(0),
                                repeat_delay: 0.0,
                                repeat_type: Repeat::Loop,
                            },
                        },
                    },
                    ValueSegment {
                        track: 2,
                        values: vec![Some(0.0), Some(10.0)],
                        options: SegmentOptions {
                            duration: 200.0,
                            times: None,
                            easing: vec![Ease::EaseIn],
                            spring: None,
                            timing: SegmentTiming {
                                delay: 0.0,
                                repeat: Some(0),
                                repeat_delay: 0.0,
                                repeat_type: Repeat::Loop,
                            },
                        },
                    },
                ],
                Position::Absolute(50.0),
            )
            .unwrap();
        sequence
            .keyframes(
                3,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.0);
        let initial = BTreeMap::from([(1, 3.0), (2, 6.0), (3, 9.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            0.24999999999999986,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            0.4999999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            0.9999999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
        close(tracks.get_mut(&2).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&2).unwrap().sample(50.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&2).unwrap().sample(75.0).unwrap().value,
            0.2598459654508118,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(100.0).unwrap().value,
            0.9346465071882483,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(150.0).unwrap().value,
            3.1535681257253936,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(200.0).unwrap().value,
            6.218618691748903,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(250.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(300.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(350.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(500.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(750.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(1000.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(20000.0).unwrap().value,
            10.0,
        );
        close(tracks.get_mut(&3).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(1.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(5.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(10.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(25.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(50.0).unwrap().value, 0.0);
        close(tracks.get_mut(&3).unwrap().sample(75.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&3).unwrap().sample(100.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(150.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(200.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(300.0).unwrap().value,
            0.6846431874274608,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&3).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 12
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("missing".into()),
            )
            .unwrap();
        close(sequence.duration(), 100.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            1.690970533395898,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            8.224220404201704,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            16.057215423753348,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            37.813813082510976,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            68.46431874274607,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.65353492811752,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 13
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                2,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("<-200".into()),
            )
            .unwrap();
        close(sequence.duration(), 100.0);
        let initial = BTreeMap::from([(1, 3.0), (2, 6.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            1.690970533395898,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            8.224220404201704,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            16.057215423753348,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            37.813813082510976,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            68.46431874274607,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.65353492811752,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
        close(tracks.get_mut(&2).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&2).unwrap().sample(1.0).unwrap().value,
            0.01690970533395898,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(5.0).unwrap().value,
            0.08224220404201704,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(10.0).unwrap().value,
            0.1605721542375335,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(25.0).unwrap().value,
            0.3781381308251098,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(50.0).unwrap().value,
            0.6846431874274608,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(75.0).unwrap().value,
            0.9065353492811752,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(100.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(150.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 14
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(100.0)],
                SegmentOptions {
                    duration: 300.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: Some(SpringOptions {
                        stiffness: Some(260.0),
                        damping: Some(24.0),
                        ..Default::default()
                    }),
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 550.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.012896342040335185,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            0.31221302079316615,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            1.199392489512178,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            6.630486631854353,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            21.52607855133614,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            39.161831872036856,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            56.17523703570889,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            82.3408175646863,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            96.55992059845882,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            102.07733527398402,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            102.99355759503928,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            102.19507960038636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.06152979642783,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 15
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(100.0), Some(0.0)],
                SegmentOptions {
                    duration: 300.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: Some(SpringOptions {
                        stiffness: Some(260.0),
                        damping: Some(24.0),
                        velocity: 30.0,
                        ..Default::default()
                    }),
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        sequence
            .keyframes(
                2,
                vec![None, Some(10.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: None,
                    easing: vec![Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(0),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Position::Text("<+50".into()),
            )
            .unwrap();
        close(sequence.duration(), 550.0);
        let initial = BTreeMap::from([(1, 3.0), (2, 6.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(
            tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            99.95746207965207,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            99.54659056719827,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            98.53504549504832,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            92.8205890726913,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            77.68991986752542,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            60.01967325887733,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            43.086016177795436,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            17.199214946743183,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            3.2291687970112406,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            -2.1375319750659685,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            -2.9867545185053928,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            -2.170538318781027,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            -0.056129907560233505,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            0.0,
        );
        close(tracks.get_mut(&2).unwrap().sample(0.0).unwrap().value, 6.0);
        close(tracks.get_mut(&2).unwrap().sample(1.0).unwrap().value, 6.0);
        close(tracks.get_mut(&2).unwrap().sample(5.0).unwrap().value, 6.0);
        close(tracks.get_mut(&2).unwrap().sample(10.0).unwrap().value, 6.0);
        close(tracks.get_mut(&2).unwrap().sample(25.0).unwrap().value, 6.0);
        close(tracks.get_mut(&2).unwrap().sample(50.0).unwrap().value, 6.0);
        close(
            tracks.get_mut(&2).unwrap().sample(75.0).unwrap().value,
            7.512552523300439,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(100.0).unwrap().value,
            8.738572749709842,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(150.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(200.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(250.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(300.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(350.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(500.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(750.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(1000.0).unwrap().value,
            10.0,
        );
        close(
            tracks.get_mut(&2).unwrap().sample(20000.0).unwrap().value,
            10.0,
        );
    }
    // Case 16
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            59.99999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            99.99999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 17
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            79.99999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 18
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            59.99999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            99.99999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 19
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            79.99999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 20
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            69.30094016261087,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 21
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            90.63016474042941,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 22
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            26.66666666666668,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.4210854715202004e-14,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 23
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            13.333333333333353,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 24
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            26.66666666666668,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.4210854715202004e-14,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 25
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            13.333333333333353,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 26
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            33.75344316028627,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            7.105427357601002e-15,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 27
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Reverse,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            19.533960108406955,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 28
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            26.66666666666668,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.4210854715202004e-14,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 29
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            13.333333333333353,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            49.36983525957058,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 30
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            26.66666666666668,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.4210854715202004e-14,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 31
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::Custom(square)],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.06399999999999997,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            1.5999999999999996,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            6.399999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            59.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            80.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            99.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            13.333333333333353,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            46.666666666666636,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            99.99999999999991,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 32
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 300.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            20.46603989159275,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            7.105427357601002e-15,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 33
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(40.0), Some(100.0)],
                SegmentOptions {
                    duration: 100.0,
                    times: Some(vec![0.0, 0.25, 1.0]),
                    easing: vec![Ease::EaseIn, Ease::EaseOut],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(2),
                        repeat_delay: 25.0,
                        repeat_type: Repeat::Mirror,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 350.00000000000006);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.11575714896855806,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            2.4912800054692923,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            8.594437550115737,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            39.99999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value,
            69.30094016261089,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value,
            90.63016474042942,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            40.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            6.246556839713733,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            69.30094016261083,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            100.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            100.0,
        );
    }
    // Case 34
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 10.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(19),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 200.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(
            tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value,
            0.09999999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value,
            0.4999999999999999,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value,
            0.9999999999999998,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value,
            0.49999999999999983,
        );
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value, 0.5);
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            0.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            0.9999999999999971,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 35
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 10.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: Some(20),
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 10.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.1);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.5);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value, 1.0);
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
    // Case 36
    {
        let mut sequence = Sequence::default();
        sequence
            .keyframes(
                1,
                vec![Some(0.0), Some(1.0)],
                SegmentOptions {
                    duration: 10.0,
                    times: None,
                    easing: vec![Ease::Linear],
                    spring: None,
                    timing: SegmentTiming {
                        delay: 0.0,
                        repeat: None,
                        repeat_delay: 0.0,
                        repeat_type: Repeat::Loop,
                    },
                },
                Default::default(),
            )
            .unwrap();
        close(sequence.duration(), 10.0);
        let initial = BTreeMap::from([(1, 3.0)]);
        let mut tracks: BTreeMap<_, _> = sequence.compile(&initial).unwrap().into_iter().collect();
        close(tracks.get_mut(&1).unwrap().sample(0.0).unwrap().value, 0.0);
        close(tracks.get_mut(&1).unwrap().sample(1.0).unwrap().value, 0.1);
        close(tracks.get_mut(&1).unwrap().sample(5.0).unwrap().value, 0.5);
        close(tracks.get_mut(&1).unwrap().sample(10.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(25.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(50.0).unwrap().value, 1.0);
        close(tracks.get_mut(&1).unwrap().sample(75.0).unwrap().value, 1.0);
        close(
            tracks.get_mut(&1).unwrap().sample(100.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(150.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(200.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(250.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(300.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(350.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(500.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(750.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(1000.0).unwrap().value,
            1.0,
        );
        close(
            tracks.get_mut(&1).unwrap().sample(20000.0).unwrap().value,
            1.0,
        );
    }
}
