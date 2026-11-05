// Generated from unmodified Motion 3a1eeca4692d5a01db86f70f6647af60816ec846. Do not edit samples.
use gfx_motion::scroll::*;
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < expected.abs().max(1.0) * 1e-10,
        "{actual} != {expected}"
    );
}
#[test]
fn pinned_upstream_scroll_intersections() {
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -40.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        240.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -100.0,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -200.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -90.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        120.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 200.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -80.0,
    );
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        37.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        12.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -13.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        47.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -23.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        37.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        12.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -13.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        62.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        87.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        24.5,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        237.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        137.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -63.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        12.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -3.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        157.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 50.0,
                target_offset: 37.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -33.0,
    );
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        10.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        120.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        30.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        30.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -45.0,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        180.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        80.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -120.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -20.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -60.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 100.0,
                content_length: 800.0,
                target_length: 100.0,
                target_offset: -20.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -80.0,
    );
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        400.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -80.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        480.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        400.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -100.0,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        0.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        200.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        10.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        120.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 0.0,
                content_length: 800.0,
                target_length: 400.0,
                target_offset: 0.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        80.0,
    );
    close(
        Offset::same(Edge::Fraction(0.0))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        Offset::same(Edge::Fraction(0.5))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -100.0,
    );
    close(
        Offset::same(Edge::Fraction(1.0))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -250.0,
    );
    close(
        Offset::same(Edge::Fraction(-0.2))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        110.0,
    );
    close(
        Offset::same(Edge::Fraction(1.2))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -310.0,
    );
    close(
        "start"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -100.0,
    );
    close(
        "end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -250.0,
    );
    close(
        "0.5"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "50px"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        100.0,
    );
    close(
        "-25%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        50.0,
    );
    close(
        "20vw"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        250.0,
    );
    close(
        "12.5vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        150.0,
    );
    close(
        "start end"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -250.0,
    );
    close(
        "center center"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -100.0,
    );
    close(
        "10px 50%"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -90.0,
    );
    close(
        "20vw 10vh"
            .parse::<Offset>()
            .unwrap()
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        170.0,
    );
    close(
        Offset::new(Edge::Fraction(0.2), Edge::Fraction(0.8))
            .resolve(ScrollGeometry {
                container_length: 300.0,
                content_length: 800.0,
                target_length: 0.0,
                target_offset: 50.0,
                viewport_width: 1000.0,
                viewport_height: 800.0,
                reversed: false,
            })
            .unwrap(),
        -190.0,
    );
}
#[test]
fn pinned_upstream_scroll_tracking() {
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.815);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.815);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(1.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.47);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.5325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.6575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.9075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(1.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.47);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.5325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.6575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.9075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(0.0)),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(0.0)),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.895);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.7283333333333333);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.6866666666666666);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.645);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.5616666666666666);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.395);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::new(Edge::Fraction(1.0), Edge::Fraction(0.0)),
            Offset::new(Edge::Fraction(0.0), Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.895);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.7283333333333333);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.6866666666666666);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.645);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.5616666666666666);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.395);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[437.0, -163.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "start end".parse::<Offset>().unwrap(),
            "end start".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.105);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.27166666666666667);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.31333333333333335);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.355);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.43833333333333335);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.605);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "start end".parse::<Offset>().unwrap(),
            "end start".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.105);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.27166666666666667);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.31333333333333335);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.355);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.43833333333333335);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.605);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[-163.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::same(Edge::Fraction(0.0)),
            Offset::same(Edge::Fraction(0.5)),
            Offset::same(Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.815);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            Offset::same(Edge::Fraction(0.0)),
            Offset::same(Edge::Fraction(0.5)),
            Offset::same(Edge::Fraction(1.0)),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.815);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 237.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0".parse::<Offset>().unwrap(),
            "0.5".parse::<Offset>().unwrap(),
            "1".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0".parse::<Offset>().unwrap(),
            "0.5".parse::<Offset>().unwrap(),
            "1".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0325);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.1575);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.4075);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 237.0, 437.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0px".parse::<Offset>().unwrap(),
            "0px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.565);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.815);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 1.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0px".parse::<Offset>().unwrap(),
            "0px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.565);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.815);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 1.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 1.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 37.0, 137.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "100px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
            "0px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 1.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.935);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.685);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "100px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
            "0px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 1.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.935);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.685);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[137.0, 137.0, 37.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
    }
    {
        let mut track = ScrollTrack::new(vec![]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[]);
    }
    {
        let mut track = ScrollTrack::new(vec![Offset::same(Edge::Fraction(0.0))]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![Offset::same(Edge::Fraction(0.0))]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
            "50px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                32.0,
                25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                82.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                133.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                149.0,
                200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                165.0,
                700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
    }
    {
        let mut track = ScrollTrack::new(vec![
            "0px".parse::<Offset>().unwrap(),
            "100px".parse::<Offset>().unwrap(),
            "50px".parse::<Offset>().unwrap(),
        ]);
        let info = track
            .update(
                0.0,
                100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -100.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                32.0,
                -25.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 25.0);
        close(info.progress, 0.0);
        close(info.velocity, 1562.5);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                82.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.065);
        close(info.velocity, 500.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                133.0,
                -100.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 100.0);
        close(info.progress, 0.315);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                149.0,
                -200.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 200.0);
        close(info.progress, 0.0);
        close(info.velocity, 6250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
        let info = track
            .update(
                165.0,
                -700.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 400.0,
                    target_offset: 37.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 700.0);
        close(info.progress, 0.0);
        close(info.velocity, 31250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[37.0, 137.0, 87.0]);
    }
}
#[test]
fn pinned_upstream_scroll_containers_without_offsets() {
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                -20.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                32.0,
                50.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 1.0);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                100.0,
                1000.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                20.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                32.0,
                -50.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 1.0);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                100.0,
                -1000.0,
                ScrollGeometry {
                    container_length: 0.0,
                    content_length: 0.0,
                    target_length: 0.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                -20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                32.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 1.0);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                100.0,
                1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 1.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                32.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 1.0);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
        let info = track
            .update(
                100.0,
                -1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 200.0,
                    target_length: 200.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 0.0);
        assert_eq!(track.offsets(), &[0.0, 0.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                -20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                32.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.08333333333333333);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                100.0,
                1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                32.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.08333333333333333);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
        let info = track
            .update(
                100.0,
                -1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 800.0,
                    target_length: 800.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 600.0);
        assert_eq!(track.offsets(), &[0.0, 600.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                -20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                32.0,
                50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0625);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                100.0,
                1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: false,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
    }
    {
        let mut track = ScrollTrack::default();
        let info = track
            .update(
                0.0,
                20.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, -20.0);
        close(info.progress, 0.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                16.0,
                0.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 0.0);
        close(info.progress, 0.0);
        close(info.velocity, 1250.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                32.0,
                -50.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 50.0);
        close(info.progress, 0.0625);
        close(info.velocity, 3125.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
        let info = track
            .update(
                100.0,
                -1000.0,
                ScrollGeometry {
                    container_length: 200.0,
                    content_length: 1000.0,
                    target_length: 1000.0,
                    target_offset: 0.0,
                    viewport_width: 1000.0,
                    viewport_height: 800.0,
                    reversed: true,
                },
            )
            .unwrap();
        close(info.current, 1000.0);
        close(info.progress, 1.0);
        close(info.velocity, 0.0);
        close(info.scroll_length, 800.0);
        assert_eq!(track.offsets(), &[0.0, 800.0]);
    }
}
