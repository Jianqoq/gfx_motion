use gfx_motion::variants::*;
use std::collections::BTreeSet;
#[test]
fn labels_merge_in_order_unknown_labels_skip_and_scope_reset_is_explicit() {
    let variants = [
        ("a".into(), visual().x(10.0).opacity(0.2)),
        ("b".into(), visual().x(20.0)),
    ]
    .into();
    let result = resolve_variants(&variants, &["a".into(), "unknown".into(), "b".into()]).unwrap();
    assert_eq!(result.get(Property::X), 20.0);
    assert_eq!(result.get(Property::Opacity), 0.2);
    let mut context = VariantContext::default();
    context.extend(
        &[(AnimationType::Animate, vec!["a".into()])].into(),
        Some(&["initial".into()]),
        &BTreeSet::from([AnimationType::Hover]),
        true,
    );
    assert!(context.active.contains(&AnimationType::Hover));
    context.extend(
        &[(AnimationType::Animate, vec!["b".into()])].into(),
        None,
        &BTreeSet::new(),
        true,
    );
    assert_eq!(context.labels[&AnimationType::Animate], ["b"]);
    assert!(context.active.is_empty());
    assert_eq!(context.initial, None);
    context.extend(&VariantLabels::new(), None, &BTreeSet::new(), false);
    assert!(context.labels.is_empty());
}
#[test]
fn function_variants_mix_snapshots_with_typed_custom_data_and_validate_before_returning() {
    let resolver = VariantResolver::new(|inputs| {
        let scale = inputs
            .custom::<f64>()
            .ok_or(gfx_motion::Error::IncompatibleValues)?;
        Ok(visual().x(inputs.current.get(Property::X) + inputs.velocity.get(Property::X) * scale))
    });
    let data = VariantData::new(0.1_f64);
    let current = visual().x(20.0);
    let velocity = visual().x(100.0);
    let inputs = VariantInputs {
        custom: Some(&data),
        current: &current,
        velocity: &velocity,
    };
    let dynamic = [("open".into(), resolver.clone())].into();
    assert_eq!(
        resolve_variants_with(
            &Variants::new(),
            &dynamic,
            &["unknown".into(), "open".into()],
            inputs
        )
        .unwrap()
        .get(Property::X),
        30.0
    );
    assert!(resolver == resolver.clone());
    assert!(resolver != VariantResolver::new(|_| Ok(visual().x(30.0))));
    let bad = VariantResolver::new(|_| Ok(visual().opacity(f64::NAN)));
    assert!(bad.resolve(inputs).is_err());
    assert!(
        resolver
            .resolve(VariantInputs {
                custom: None,
                ..inputs
            })
            .is_err()
    );
}
