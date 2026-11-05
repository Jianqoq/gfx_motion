use gfx_motion::{Generator, Inertia, InertiaOptions};
#[test]
fn resolved_target_matches_the_source_modifier_path_and_rejects_invalid_output() {
    let options = InertiaOptions {
        velocity: 500.0,
        ..Default::default()
    };
    let resolved = Inertia::with_resolved_target(10.0, options, 400.0).unwrap();
    let modified = Inertia::new(
        10.0,
        InertiaOptions {
            modify_target: Some(|_| 400.0),
            ..options
        },
    )
    .unwrap();
    let mut resolved = Generator::from(resolved);
    let mut modified = Generator::from(modified);
    for time in [0.0, 1.0, 100.0, 500.0, 2000.0, 100000.0] {
        assert_eq!(
            resolved.sample(time).unwrap(),
            modified.sample(time).unwrap()
        );
    }
    assert!(Inertia::with_resolved_target(10.0, options, f64::NAN).is_err());
}
