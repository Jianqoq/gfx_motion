use gfx_motion::svg::{NORMALIZED_PATH_LENGTH, PathStroke};
include!("fixtures/svg.rs");
#[test]
fn normalized_path_drawing_matches_both_upstream_attribute_spellings() {
    assert_eq!(NORMALIZED_PATH_LENGTH, 1.0);
    for &([length, spacing, offset], [dash, gap, phase]) in SAMPLES {
        let actual = PathStroke::normalized(length, spacing, offset).unwrap();
        assert_eq!(actual.pattern, [dash, gap]);
        assert_eq!(actual.offset, phase);
    }
}
