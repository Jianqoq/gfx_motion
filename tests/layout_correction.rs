use gfx_motion::layout::{Axis, Box2, Crossfade, NodeStack, Radius, ShadowGeometry};

#[test]
fn layout_helpers_reject_invalid_samples_and_collapsed_shadow_divisors() {
    assert!(Crossfade::sample(1.0, 1.0, f64::NAN).is_err());
    let shadow = ShadowGeometry {
        x: 1.0,
        y: 2.0,
        blur: 3.0,
        spread: 4.0,
    };
    for scale in [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (f64::NAN, 1.0)] {
        assert!(shadow.correct(scale.0, scale.1).is_err());
    }
    assert!(
        Radius::Pixels(10.0)
            .correct(Box2 {
                x: Axis {
                    min: 10.0,
                    max: 0.0
                },
                y: Axis {
                    min: 0.0,
                    max: 10.0
                }
            })
            .is_err()
    );
    assert!(
        Radius::Pixels(0.0)
            .mix(Radius::Percent(10.0), f64::INFINITY)
            .is_err()
    );
}

#[test]
fn pruning_keeps_handoff_participants_and_retires_other_members_in_source_order() {
    let mut stack = NodeStack::default();
    for id in 0..5 {
        stack.add(id);
    }
    stack.promote(0);
    stack.promote(1);
    assert_eq!(stack.prune_disconnected(4, |_| true), vec![3, 2]);
    assert_eq!(stack.members(), &[0, 1, 4]);
    assert!(stack.relegate(4, |_| false).is_none());
    assert!(
        stack.relegate(4, |_| true).is_none(),
        "the earlier eligible member already leads"
    );
    assert_eq!(stack.lead(), Some(1));
}
