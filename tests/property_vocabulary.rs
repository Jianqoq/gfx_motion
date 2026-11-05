use gfx_motion::variants::{Property, visual};
#[test]
fn property_indices_names_and_layout_classification_are_complete_and_unique() {
    let mut names = std::collections::BTreeSet::new();
    for (index, property) in Property::ALL.into_iter().enumerate() {
        assert_eq!(property as usize, index);
        assert!(names.insert(property.name()));
        assert!(property.initial().is_finite());
    }
    let values = visual()
        .width(100.0)
        .height(40.0)
        .padding(10.0)
        .margin(-5.0)
        .gap(4.0)
        .border_radius(8.0)
        .backdrop_blur(3.0);
    assert_eq!(values.get(Property::PaddingRight), 10.0);
    assert_eq!(values.get(Property::MarginTop), -5.0);
    assert_eq!(values.get(Property::GapX), 4.0);
    assert!(Property::Width.affects_layout());
    assert!(Property::MarginTop.affects_layout());
    assert!(!Property::BorderTopLeftRadius.affects_layout());
    assert!(values.validate().is_ok());
    assert!(visual().padding(f64::NAN).validate().is_err());
}
