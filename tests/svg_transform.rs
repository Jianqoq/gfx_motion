use gfx_motion::svg::{Origin, Transform};
fn point(m: [f64; 6], p: [f64; 2]) -> [f64; 2] {
    [
        m[0] * p[0] + m[2] * p[1] + m[4],
        m[1] * p[0] + m[3] * p[1] + m[5],
    ]
}
#[test]
fn a_leaf_rotates_about_its_fill_box_while_a_viewport_uses_its_view_box() {
    let t = Transform {
        rotate: 90.0,
        ..Default::default()
    };
    assert_eq!(
        point(t.matrix([10.0, 20.0, 30.0, 40.0]).unwrap(), [20.0, 30.0]),
        [20.0, 30.0]
    );
    let viewport = point(t.matrix([0.0, 0.0, 100.0, 100.0]).unwrap(), [20.0, 30.0]);
    assert!((viewport[0] - 70.0).abs() < 1e-12);
    assert!((viewport[1] - 20.0).abs() < 1e-12);
}
#[test]
fn css_scale_precedes_rotation_and_origins_allow_pixels_overshoot_and_zero_boxes() {
    let t = Transform {
        scale_x: 2.0,
        rotate: 90.0,
        origin: [Origin::Pixels(0.0); 2],
        ..Default::default()
    };
    let p = point(t.matrix([0.0, 0.0, 10.0, 10.0]).unwrap(), [1.0, 0.0]);
    assert!(p[0].abs() < 1e-12);
    assert!((p[1] - 1.0).abs() < 1e-12);
    assert!(
        Transform {
            scale_x: -1.0,
            origin: [Origin::Fraction(1.5); 2],
            ..t
        }
        .matrix([0.0; 4])
        .is_ok()
    );
    assert!(t.matrix([2.0, 0.0, 1.0, 0.0]).is_err());
    assert!(
        Transform {
            rotate: f64::NAN,
            ..t
        }
        .matrix([0.0; 4])
        .is_err()
    );
    assert!(
        Transform {
            origin: [Origin::Pixels(f64::INFINITY); 2],
            ..t
        }
        .matrix([0.0; 4])
        .is_err()
    );
    assert!(
        Transform {
            scale_x: f64::MAX,
            origin: [Origin::Pixels(0.0); 2],
            ..t
        }
        .matrix([0.0, 0.0, 100.0, 100.0])
        .is_ok()
    );
}
