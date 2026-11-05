use Radius::{Percent, Pixels};
use gfx_motion::layout::{Axis, AxisDelta, Box2, Crossfade, NodeStack, Radius, ShadowGeometry};

#[derive(Clone, Copy, Debug)]
enum Action {
    Add(u8),
    Promote(u8),
    Remove(u8),
    Relegate(u8),
    Connected(u8, bool),
    Present(u8, bool),
    Snapshot(u8, bool),
}
type StackSample = (Action, &'static [u8], i16, i16);
include!("fixtures/layout.rs");

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-10 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}
#[test]
fn axis_projection_matches_unmodified_source() {
    for &([min, max, old_min, old_max, origin], expected) in AXES {
        let result = AxisDelta::between(
            Axis { min, max },
            Axis {
                min: old_min,
                max: old_max,
            },
            origin,
        )
        .unwrap();
        for (actual, expected) in [
            result.translate,
            result.scale,
            result.origin,
            result.origin_point,
        ]
        .into_iter()
        .zip(expected)
        {
            close(actual, expected);
        }
    }
}
#[test]
fn shared_crossfades_match_unmodified_source() {
    for &([follow, lead, p], [lead_alpha, follow_alpha]) in CROSSFADE {
        let actual = Crossfade::sample(follow, lead, p).unwrap();
        close(actual.lead, lead_alpha);
        close(actual.follow, follow_alpha);
    }
}
#[test]
fn radius_mixing_and_scale_correction_match_unmodified_source() {
    for &(from, to, p, expected) in RADIUS_MIX {
        assert_eq!(from.mix(to, p).unwrap(), expected);
    }
    for &(radius, [width, height], [x, y]) in RADIUS_CORRECTION {
        let result = radius
            .correct(Box2 {
                x: Axis {
                    min: 20.0,
                    max: 20.0 + width,
                },
                y: Axis {
                    min: 10.0,
                    max: 10.0 + height,
                },
            })
            .unwrap();
        close(result.x_percent, x);
        close(result.y_percent, y);
    }
}
#[test]
fn shadow_geometry_matches_source_serialization() {
    for &([x, y], expected) in SHADOW {
        let result = ShadowGeometry {
            x: 1.0,
            y: 2.0,
            blur: 3.0,
            spread: 4.0,
        }
        .correct(x, y)
        .unwrap();
        // The upstream string transformer serializes at five decimals. Typed native geometry
        // retains f64 precision until its renderer boundary instead of parsing that string.
        for (actual, expected) in [result.x, result.y, result.blur, result.spread]
            .into_iter()
            .zip(expected)
        {
            assert!(
                (actual - expected).abs() <= 0.0000051,
                "{actual} != {expected}"
            );
        }
    }
}
#[test]
fn ordered_layout_stacks_match_unmodified_source() {
    for plan in STACK_PLANS {
        let mut stack = NodeStack::<u8>::default();
        let (mut connected, mut present, mut snapshot) = ([true; 5], [true; 5], [false; 5]);
        for &(action, members, lead, previous) in *plan {
            let promotion = match action {
                Action::Add(id) => {
                    stack.add(id);
                    stack.prune_disconnected(id, |v| {
                        !connected[v as usize] && !snapshot[v as usize]
                    });
                    None
                }
                Action::Promote(id) => stack.promote(id),
                Action::Remove(id) => stack.remove(id),
                Action::Relegate(id) => {
                    stack.relegate(id, |v| connected[v as usize] && present[v as usize])
                }
                Action::Connected(id, value) => {
                    connected[id as usize] = value;
                    None
                }
                Action::Present(id, value) => {
                    present[id as usize] = value;
                    None
                }
                Action::Snapshot(id, value) => {
                    snapshot[id as usize] = value;
                    None
                }
            };
            // Snapshot ownership belongs to the native host, just as NodeStack's calls into
            // IProjectionNode do. Carry it here so later disconnected pruning sees source state.
            if let Some(promotion) = promotion
                && let Some(follow) = promotion.previous
                && snapshot[follow as usize]
            {
                snapshot[promotion.lead as usize] = true;
            }
            assert_eq!(stack.members(), members, "{action:?}");
            assert_eq!(stack.lead().map_or(-1, i16::from), lead, "{action:?}");
            assert_eq!(
                stack.previous_lead().map_or(-1, i16::from),
                previous,
                "{action:?}"
            );
        }
    }
}
