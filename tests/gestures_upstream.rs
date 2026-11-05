// Generated from unmodified Motion 3a1eeca4692d5a01db86f70f6647af60816ec846. Do not edit samples.
use gfx_motion::{gestures::*, layout::Axis};
fn check(info: PanInfo, expected: [f64; 8]) {
    let actual = [
        info.point.x,
        info.point.y,
        info.delta.x,
        info.delta.y,
        info.offset.x,
        info.offset.y,
        info.velocity.x,
        info.velocity.y,
    ];
    for (a, b) in actual.into_iter().zip(expected) {
        assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} != {b}");
    }
}
#[test]
fn pinned_upstream_pan_sessions() {
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(1.0, 0.0), 10.0).unwrap();
        assert!(result.is_none());
        let result = pan.update(Point::new(3.0, 0.0), 20.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [3.0, 0.0, 3.0, 0.0, 3.0, 0.0, 0.0, 0.0]);
        let result = pan.update(Point::new(8.0, 2.0), 30.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [8.0, 2.0, 5.0, 2.0, 8.0, 2.0, 150.0, 0.0]);
        let result = pan.update(Point::new(20.0, 8.0), 40.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [
                20.0,
                8.0,
                12.0,
                6.0,
                20.0,
                8.0,
                266.6666666666667,
                66.66666666666667,
            ],
        );
        let end = pan.finish(Point::new(21.0, 9.0), 45.0, false).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [21.0, 9.0, 1.0, 1.0, 21.0, 9.0, 500.0, 200.0],
        );
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(1.0, 1.0), 10.0).unwrap();
        assert!(result.is_none());
        let result = pan.update(Point::new(2.0, 2.0), 20.0).unwrap();
        assert!(result.is_none());
        let result = pan.update(Point::new(2.2, 2.2), 30.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [2.2, 2.2, 2.2, 2.2, 2.2, 2.2, 0.0, 0.0]);
        let end = pan.finish(Point::new(2.5, 2.5), 35.0, false).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [
                2.5,
                2.5,
                0.2999999999999998,
                0.2999999999999998,
                2.5,
                2.5,
                73.33333333333334,
                73.33333333333334,
            ],
        );
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(5.0, 0.0), 1000.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [5.0, 0.0, 5.0, 0.0, 5.0, 0.0, 0.0, 0.0]);
        let result = pan.update(Point::new(25.0, 0.0), 1010.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [25.0, 0.0, 20.0, 0.0, 25.0, 0.0, 5.0, 0.0]);
        let result = pan.update(Point::new(45.0, 0.0), 1020.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [45.0, 0.0, 20.0, 0.0, 45.0, 0.0, 2000.0, 0.0]);
        let end = pan.finish(Point::new(45.0, 0.0), 1021.0, false).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [45.0, 0.0, 0.0, 0.0, 45.0, 0.0, 2000.0, 0.0],
        );
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(5.0, 0.0), 1000.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [5.0, 0.0, 5.0, 0.0, 5.0, 0.0, 0.0, 0.0]);
        let result = pan.update(Point::new(25.0, 0.0), 1000.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [25.0, 0.0, 20.0, 0.0, 25.0, 0.0, 5.0, 0.0]);
        let result = pan.update(Point::new(45.0, 0.0), 1000.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [45.0, 0.0, 20.0, 0.0, 45.0, 0.0, 0.0, 0.0]);
        let end = pan.finish(Point::new(45.0, 0.0), 1000.0, false).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [45.0, 0.0, 0.0, 0.0, 45.0, 0.0, 0.0, 0.0],
        );
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(5.0, 0.0), 10.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [5.0, 0.0, 5.0, 0.0, 5.0, 0.0, 0.0, 0.0]);
        let result = pan.update(Point::new(7.0, -1.0), 20.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [7.0, -1.0, 2.0, -1.0, 7.0, -1.0, 500.0, 0.0]);
        let result = pan.update(Point::new(9.0, -2.0), 30.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [9.0, -2.0, 2.0, -1.0, 9.0, -2.0, 350.0, -50.0]);
        let result = pan.update(Point::new(11.0, -3.0), 40.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [11.0, -3.0, 2.0, -1.0, 11.0, -3.0, 300.0, -66.66666666666667],
        );
        let result = pan.update(Point::new(13.0, -4.0), 50.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [13.0, -4.0, 2.0, -1.0, 13.0, -4.0, 275.0, -75.0],
        );
        let result = pan.update(Point::new(15.0, -5.0), 60.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [15.0, -5.0, 2.0, -1.0, 15.0, -5.0, 260.0, -80.0],
        );
        let result = pan.update(Point::new(17.0, -6.0), 70.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [17.0, -6.0, 2.0, -1.0, 17.0, -6.0, 250.0, -83.33333333333334],
        );
        let result = pan.update(Point::new(19.0, -7.0), 80.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [
                19.0,
                -7.0,
                2.0,
                -1.0,
                19.0,
                -7.0,
                242.85714285714283,
                -85.71428571428571,
            ],
        );
        let result = pan.update(Point::new(21.0, -8.0), 90.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [21.0, -8.0, 2.0, -1.0, 21.0, -8.0, 237.5, -87.5],
        );
        let result = pan.update(Point::new(23.0, -9.0), 100.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [
                23.0,
                -9.0,
                2.0,
                -1.0,
                23.0,
                -9.0,
                233.33333333333334,
                -88.88888888888889,
            ],
        );
        let result = pan.update(Point::new(25.0, -10.0), 110.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [25.0, -10.0, 2.0, -1.0, 25.0, -10.0, 230.0, -90.0],
        );
        let result = pan.update(Point::new(27.0, -11.0), 120.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [
                27.0,
                -11.0,
                2.0,
                -1.0,
                27.0,
                -11.0,
                227.27272727272728,
                -90.9090909090909,
            ],
        );
        let result = pan.update(Point::new(29.0, -12.0), 130.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [29.0, -12.0, 2.0, -1.0, 29.0, -12.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(31.0, -13.0), 140.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [31.0, -13.0, 2.0, -1.0, 31.0, -13.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(33.0, -14.0), 150.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [33.0, -14.0, 2.0, -1.0, 33.0, -14.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(35.0, -15.0), 160.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [35.0, -15.0, 2.0, -1.0, 35.0, -15.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(37.0, -16.0), 170.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [37.0, -16.0, 2.0, -1.0, 37.0, -16.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(39.0, -17.0), 180.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [39.0, -17.0, 2.0, -1.0, 39.0, -17.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(41.0, -18.0), 190.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [41.0, -18.0, 2.0, -1.0, 41.0, -18.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(43.0, -19.0), 200.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [43.0, -19.0, 2.0, -1.0, 43.0, -19.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(45.0, -20.0), 210.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [45.0, -20.0, 2.0, -1.0, 45.0, -20.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(47.0, -21.0), 220.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [47.0, -21.0, 2.0, -1.0, 47.0, -21.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(49.0, -22.0), 230.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [49.0, -22.0, 2.0, -1.0, 49.0, -22.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(51.0, -23.0), 240.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [51.0, -23.0, 2.0, -1.0, 51.0, -23.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(53.0, -24.0), 250.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [53.0, -24.0, 2.0, -1.0, 53.0, -24.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(55.0, -25.0), 260.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [55.0, -25.0, 2.0, -1.0, 55.0, -25.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(57.0, -26.0), 270.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [57.0, -26.0, 2.0, -1.0, 57.0, -26.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(59.0, -27.0), 280.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [59.0, -27.0, 2.0, -1.0, 59.0, -27.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(61.0, -28.0), 290.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [61.0, -28.0, 2.0, -1.0, 61.0, -28.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(63.0, -29.0), 300.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [63.0, -29.0, 2.0, -1.0, 63.0, -29.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(65.0, -30.0), 310.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [65.0, -30.0, 2.0, -1.0, 65.0, -30.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(67.0, -31.0), 320.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [67.0, -31.0, 2.0, -1.0, 67.0, -31.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(69.0, -32.0), 330.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [69.0, -32.0, 2.0, -1.0, 69.0, -32.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(71.0, -33.0), 340.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [71.0, -33.0, 2.0, -1.0, 71.0, -33.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(73.0, -34.0), 350.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [73.0, -34.0, 2.0, -1.0, 73.0, -34.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(75.0, -35.0), 360.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [75.0, -35.0, 2.0, -1.0, 75.0, -35.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(77.0, -36.0), 370.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [77.0, -36.0, 2.0, -1.0, 77.0, -36.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(79.0, -37.0), 380.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [79.0, -37.0, 2.0, -1.0, 79.0, -37.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(81.0, -38.0), 390.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [81.0, -38.0, 2.0, -1.0, 81.0, -38.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(83.0, -39.0), 400.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [83.0, -39.0, 2.0, -1.0, 83.0, -39.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(85.0, -40.0), 410.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [85.0, -40.0, 2.0, -1.0, 85.0, -40.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(87.0, -41.0), 420.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [87.0, -41.0, 2.0, -1.0, 87.0, -41.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(89.0, -42.0), 430.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [89.0, -42.0, 2.0, -1.0, 89.0, -42.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(91.0, -43.0), 440.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [91.0, -43.0, 2.0, -1.0, 91.0, -43.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(93.0, -44.0), 450.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [93.0, -44.0, 2.0, -1.0, 93.0, -44.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(95.0, -45.0), 460.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [95.0, -45.0, 2.0, -1.0, 95.0, -45.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(97.0, -46.0), 470.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [97.0, -46.0, 2.0, -1.0, 97.0, -46.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(99.0, -47.0), 480.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [99.0, -47.0, 2.0, -1.0, 99.0, -47.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(101.0, -48.0), 490.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [101.0, -48.0, 2.0, -1.0, 101.0, -48.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(103.0, -49.0), 500.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [103.0, -49.0, 2.0, -1.0, 103.0, -49.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(105.0, -50.0), 510.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [105.0, -50.0, 2.0, -1.0, 105.0, -50.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(107.0, -51.0), 520.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [107.0, -51.0, 2.0, -1.0, 107.0, -51.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(109.0, -52.0), 530.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [109.0, -52.0, 2.0, -1.0, 109.0, -52.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(111.0, -53.0), 540.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [111.0, -53.0, 2.0, -1.0, 111.0, -53.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(113.0, -54.0), 550.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [113.0, -54.0, 2.0, -1.0, 113.0, -54.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(115.0, -55.0), 560.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [115.0, -55.0, 2.0, -1.0, 115.0, -55.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(117.0, -56.0), 570.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [117.0, -56.0, 2.0, -1.0, 117.0, -56.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(119.0, -57.0), 580.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [119.0, -57.0, 2.0, -1.0, 119.0, -57.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(121.0, -58.0), 590.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [121.0, -58.0, 2.0, -1.0, 121.0, -58.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(123.0, -59.0), 600.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [123.0, -59.0, 2.0, -1.0, 123.0, -59.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(125.0, -60.0), 610.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [125.0, -60.0, 2.0, -1.0, 125.0, -60.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(127.0, -61.0), 620.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [127.0, -61.0, 2.0, -1.0, 127.0, -61.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(129.0, -62.0), 630.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [129.0, -62.0, 2.0, -1.0, 129.0, -62.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(131.0, -63.0), 640.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [131.0, -63.0, 2.0, -1.0, 131.0, -63.0, 200.0, -100.0],
        );
        let result = pan.update(Point::new(133.0, -64.0), 650.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(
            result.info,
            [133.0, -64.0, 2.0, -1.0, 133.0, -64.0, 200.0, -100.0],
        );
        let end = pan.finish(Point::new(140.0, -70.0), 661.0, false).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [140.0, -70.0, 7.0, -6.0, 140.0, -70.0, 200.0, -100.0],
        );
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(1.0, 0.0), 10.0).unwrap();
        assert!(result.is_none());
        let end = pan.finish(Point::new(500.0, 400.0), 20.0, true).unwrap();
        assert!(!end.started);
        check(end.info.unwrap(), [1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    }
    {
        let mut pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let result = pan.update(Point::new(8.0, 0.0), 10.0).unwrap();
        let result = result.unwrap();
        assert!(result.started);
        check(result.info, [8.0, 0.0, 8.0, 0.0, 8.0, 0.0, 0.0, 0.0]);
        let result = pan.update(Point::new(25.0, 5.0), 40.0).unwrap();
        let result = result.unwrap();
        assert!(!result.started);
        check(result.info, [25.0, 5.0, 17.0, 5.0, 25.0, 5.0, 800.0, 0.0]);
        let end = pan.finish(Point::new(0.0, 0.0), 50.0, true).unwrap();
        assert!(end.started);
        check(
            end.info.unwrap(),
            [25.0, 5.0, 0.0, 0.0, 25.0, 5.0, 625.0, 125.0],
        );
    }
    {
        let pan = PanSession::new(Point::ZERO, 0.0, 3.0).unwrap();
        let end = pan.finish(Point::new(30.0, 40.0), 10.0, false).unwrap();
        assert!(!end.started);
        assert!(end.info.is_none());
    }
}
#[test]
fn pinned_upstream_drag_constraints() {
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: 20.0,
                max: 120.0
            },
            Axis {
                min: 0.0,
                max: 200.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(-20.0),
            max: Some(80.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: 20.0,
                max: 120.0
            },
            Axis {
                min: 30.0,
                max: 60.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(-60.0),
            max: Some(10.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: 20.0,
                max: 120.0
            },
            Axis {
                min: -100.0,
                max: -10.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(-130.0),
            max: Some(-120.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: -50.0,
                max: 0.0
            },
            Axis {
                min: 0.0,
                max: 200.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(50.0),
            max: Some(200.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: -50.0,
                max: 0.0
            },
            Axis {
                min: 30.0,
                max: 60.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(60.0),
            max: Some(80.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis {
                min: -50.0,
                max: 0.0
            },
            Axis {
                min: -100.0,
                max: -10.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(-50.0),
            max: Some(-10.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis { min: 0.0, max: 0.0 },
            Axis {
                min: 0.0,
                max: 200.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(0.0),
            max: Some(200.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis { min: 0.0, max: 0.0 },
            Axis {
                min: 30.0,
                max: 60.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(30.0),
            max: Some(60.0)
        }
    );
    assert_eq!(
        AxisConstraints::from_viewport(
            Axis { min: 0.0, max: 0.0 },
            Axis {
                min: -100.0,
                max: -10.0
            }
        )
        .unwrap(),
        AxisConstraints {
            min: Some(-100.0),
            max: Some(-10.0)
        }
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(-50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(
                -50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -24.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(-50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -18.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(-10.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(
                -10.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(-10.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(0.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(
                0.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(0.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(20.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(
                20.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(20.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(
                50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 30.5)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(-10.0), Some(20.0))
            .unwrap()
            .apply(50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 41.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(-50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(
                -50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -11.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(-50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -2.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(-10.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(
                -10.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 3.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(-10.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 6.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(0.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(
                0.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 6.5)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(0.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 8.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(20.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(
                20.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(20.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(
                50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(Some(10.0), None)
            .unwrap()
            .apply(50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(-50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(
                -50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(-50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(-10.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(
                -10.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -16.5)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(-10.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -13.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(0.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(
                0.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -13.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(0.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -6.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(20.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(
                20.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -6.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(20.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 8.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(
                50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 4.5)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, Some(-20.0))
            .unwrap()
            .apply(50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 29.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(-50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(
                -50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(-50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(-10.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(
                -10.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(-10.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - -10.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(0.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(
                0.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(0.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 0.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(20.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(
                20.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(20.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 20.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(50.0, Elastic { min: 0.0, max: 0.0 })
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(
                50.0,
                Elastic {
                    min: 0.35,
                    max: 0.35
                }
            )
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
    assert!(
        (AxisConstraints::new(None, None)
            .unwrap()
            .apply(50.0, Elastic { min: 0.2, max: 0.7 })
            .unwrap()
            - 50.0)
            .abs()
            < 1e-10
    );
}
