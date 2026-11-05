use gfx_motion::{
    Ease, Error,
    timeline::{Stagger, StaggerOptions, StaggerOrigin},
};
include!("fixtures/stagger.rs");
#[test]
fn ordered_grid_edges_easing_and_injected_random_staggers_match_upstream() {
    for &(interval, count, origin, grid, ease, expected) in PLANS {
        let from = match origin {
            0 => StaggerOrigin::First,
            1 => StaggerOrigin::Last,
            2 => StaggerOrigin::Center,
            3 => StaggerOrigin::Edges,
            4 => StaggerOrigin::Index(1.0),
            5 => StaggerOrigin::Index(-2.0),
            _ => StaggerOrigin::Random,
        };
        let options = StaggerOptions {
            from,
            grid,
            start_delay: 12.5,
            ease: match ease {
                0 => None,
                1 => Some(Ease::EaseIn),
                _ => Some(Ease::BackOut),
            },
        };
        let mut seed = 0x12345678_u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(seed) / 4294967296.0
        };
        let plan = Stagger::with_random(interval, count, options, &mut random).unwrap();
        for (index, &expected) in expected.iter().enumerate() {
            assert!(
                (plan.delay(index).unwrap() - expected).abs() < 1e-9,
                "{interval} {count} {origin} {grid:?} {ease} {index}"
            );
            let accepted = plan.delay(index);
            assert_eq!(accepted, plan.delay(index)); // Re-evaluation must not reshuffle.
        }
    }
}
#[test]
fn invalid_stagger_plans_and_random_values_reject_before_publication() {
    let options = StaggerOptions::default();
    for interval in [f64::NAN, f64::INFINITY] {
        assert!(Stagger::new(interval, 3, options).is_err());
    }
    assert!(Stagger::new(1.0, 0, options).is_err());
    assert!(
        Stagger::new(
            1.0,
            3,
            StaggerOptions {
                grid: Some([0, 3]),
                ..options
            }
        )
        .is_err()
    );
    assert!(
        Stagger::new(
            1.0,
            3,
            StaggerOptions {
                from: StaggerOrigin::Index(f64::NAN),
                ..options
            }
        )
        .is_err()
    );
    assert!(
        Stagger::new(
            1.0,
            3,
            StaggerOptions {
                from: StaggerOrigin::Random,
                ..options
            }
        )
        .is_err()
    );
    for invalid in [f64::NAN, -0.1, 1.0, 2.0] {
        assert!(
            Stagger::with_random(
                1.0,
                3,
                StaggerOptions {
                    from: StaggerOrigin::Random,
                    ..options
                },
                &mut || invalid
            )
            .is_err()
        );
    }
    let plan = Stagger::new(1.0, 3, options).unwrap();
    assert_eq!(plan.delay(3), Err(Error::InvalidBounds));
    assert_eq!(plan.len(), 3);
    assert!(!plan.is_empty());
}
