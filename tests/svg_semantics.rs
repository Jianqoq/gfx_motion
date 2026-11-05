use gfx_motion::{
    complex::{Complex, Token},
    svg::PathStroke,
};

#[test]
fn normalized_strokes_resolve_curve_units_without_clipping_overshoot() {
    let stroke = PathStroke::normalized(1.25, 0.5, -0.25)
        .unwrap()
        .resolve(80.0)
        .unwrap();
    assert_eq!(
        stroke,
        PathStroke {
            pattern: [100.0, 40.0],
            offset: 20.0
        }
    );
    assert!(
        PathStroke::normalized(0.0, 0.0, 1.0)
            .unwrap()
            .resolve(80.0)
            .unwrap()
            .is_solid()
    );
    assert!(
        PathStroke::normalized(1.0, 1.0, 1.0)
            .unwrap()
            .resolve(0.0)
            .unwrap()
            .is_solid()
    );
}

#[test]
fn invalid_native_strokes_do_not_reach_a_renderer_dash_iterator() {
    assert!(PathStroke::normalized(f64::NAN, 1.0, 0.0).is_err());
    let stroke = PathStroke::normalized(1.0, 1.0, 0.0).unwrap();
    for length in [-1.0, f64::INFINITY] {
        assert!(stroke.resolve(length).is_err());
    }
    assert!(
        PathStroke::normalized(-1.0, 1.0, 0.0)
            .unwrap()
            .resolve(0.0)
            .is_err()
    );
    assert!(
        PathStroke::normalized(1e308, 1.0, 0.0)
            .unwrap()
            .resolve(100.0)
            .is_err()
    );
}

#[test]
fn typed_template_parts_preserve_motion_decimal_grammar_and_opaque_tokens() {
    let value = Complex::parse("M+1e-2,3L4,5Z").unwrap();
    let parts = value.parts().collect::<Vec<_>>();
    assert_eq!(
        parts,
        vec![
            ("M+", Some(&Token::Number(1.0))),
            ("e", Some(&Token::Number(-2.0))),
            (",", Some(&Token::Number(3.0))),
            ("L", Some(&Token::Number(4.0))),
            (",", Some(&Token::Number(5.0))),
            ("Z", None)
        ]
    );
    let opaque = Complex::parse("var(--point, 10px) 2px").unwrap();
    assert!(matches!(
        opaque.parts().next().unwrap().1,
        Some(Token::Variable(_))
    ));
    assert_eq!(
        Complex::parse("").unwrap().parts().collect::<Vec<_>>(),
        vec![("", None)]
    );
}
