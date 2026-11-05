use gfx_motion::{Error, scroll::*};
fn geometry() -> ScrollGeometry {
    ScrollGeometry {
        container_length: 200.0,
        content_length: 1000.0,
        target_length: 1000.0,
        target_offset: 0.0,
        viewport_width: 1000.0,
        viewport_height: 800.0,
        reversed: false,
    }
}
#[test]
fn edges_and_intersections_preserve_numeric_string_and_unit_semantics() {
    let g = geometry();
    assert_eq!(Offset::same(Edge::Fraction(0.5)).resolve(g).unwrap(), 400.0);
    assert_eq!("0.5".parse::<Offset>().unwrap().resolve(g).unwrap(), 500.0);
    assert_eq!(
        "center".parse::<Offset>().unwrap().resolve(g).unwrap(),
        400.0
    );
    assert_eq!(
        "50px end".parse::<Offset>().unwrap().resolve(g).unwrap(),
        -150.0
    );
    assert_eq!(
        "20vw 50vh".parse::<Offset>().unwrap().resolve(g).unwrap(),
        -200.0
    );
    assert!("50qu".parse::<Edge>().is_err());
    assert!("start center end".parse::<Offset>().is_err());
    assert!("".parse::<Offset>().is_err());
    assert!("NaNpx".parse::<Edge>().is_err());
}
#[test]
fn geometry_changes_recompile_offsets_and_scroll_velocity_has_a_fifty_ms_window() {
    let mut track = ScrollTrack::new(Preset::All.offsets().into());
    let mut g = geometry();
    assert_eq!(track.update(0.0, 0.0, g).unwrap().progress, 0.0);
    let first = track.update(10.0, 80.0, g).unwrap();
    assert_eq!(first.progress, 0.1);
    assert_eq!(first.velocity, 8000.0);
    assert_eq!(track.update(60.0, 160.0, g).unwrap().velocity, 1600.0);
    assert_eq!(track.update(111.0, 200.0, g).unwrap().velocity, 0.0);
    g.target_offset = 100.0;
    assert_eq!(track.update(112.0, 200.0, g).unwrap().progress, 0.125);
    assert_eq!(track.offsets(), &[100.0, 900.0]);
    g.reversed = true;
    assert_eq!(track.update(113.0, -200.0, g).unwrap().current, 200.0);
    assert_eq!(
        track.update(114.0, -0.0, g).unwrap().current.to_bits(),
        0.0_f64.to_bits()
    );
}
#[test]
fn duplicate_descending_empty_and_degenerate_ranges_follow_scroll_source() {
    assert_eq!(offset_progress(&[0.0, 0.0], 0.0).unwrap(), 1.0);
    assert_eq!(offset_progress(&[0.0, 0.0], -1.0).unwrap(), 0.0);
    assert_eq!(offset_progress(&[0.0, 0.0, 100.0], 25.0).unwrap(), 0.625);
    assert_eq!(offset_progress(&[100.0, 100.0, 0.0], -1.0).unwrap(), 1.0);
    assert_eq!(offset_progress(&[100.0, 0.0], 25.0).unwrap(), 0.75);
    assert_eq!(offset_progress(&[], 25.0).unwrap(), 0.0);
    assert_eq!(offset_progress(&[1.0], 25.0).unwrap(), 0.0);
    assert_eq!(
        ScrollTrack::default()
            .update(0.0, 0.0, ScrollGeometry::default())
            .unwrap()
            .progress,
        1.0
    );
    assert_eq!(
        ScrollTrack::new(Vec::new())
            .update(0.0, 0.0, geometry())
            .unwrap()
            .progress,
        0.0
    );
}
#[test]
fn invalid_inputs_leave_all_accepted_scroll_state_unchanged() {
    let mut track = ScrollTrack::default();
    let g = geometry();
    let info = track.update(10.0, 80.0, g).unwrap();
    let offsets = track.offsets().to_vec();
    assert_eq!(track.update(9.0, 100.0, g), Err(Error::InvalidTime));
    assert_eq!(track.update(11.0, f64::NAN, g), Err(Error::NonFinite));
    let bad = ScrollGeometry {
        target_length: -1.0,
        ..g
    };
    assert_eq!(track.update(11.0, 100.0, bad), Err(Error::InvalidBounds));
    assert_eq!(track.info(), info);
    assert_eq!(track.offsets(), offsets);
    assert_eq!(track.update(20.0, 160.0, g).unwrap().velocity, 8000.0);
    assert!(
        Edge::Fraction(f64::MAX)
            .resolve(f64::MAX, 0.0, (100.0, 100.0))
            .is_err()
    );
}
#[test]
fn extreme_finite_overscroll_clamps_after_the_range_division() {
    assert_eq!(offset_progress(&[0.0, 1e-300], f64::MAX).unwrap(), 1.0);
    assert_eq!(offset_progress(&[0.0, 1e-300], -f64::MAX).unwrap(), 0.0);
    assert_eq!(offset_progress(&[1e-300, 0.0], f64::MAX).unwrap(), 0.0);
}
#[test]
fn jumping_a_scroll_source_resets_velocity_without_advancing_a_separate_clock() {
    let mut track = ScrollTrack::default();
    let g = geometry();
    assert_eq!(track.jump(1.0, 400.0, g).unwrap().velocity, 0.0);
    assert_eq!(track.update(11.0, 420.0, g).unwrap().velocity, 2000.0);
    assert_eq!(track.jump(12.0, 100.0, g).unwrap().velocity, 0.0);
    assert_eq!(track.update(22.0, 110.0, g).unwrap().velocity, 1000.0);
}
#[test]
fn frame_measurements_share_one_history_and_reject_stale_epochs_atomically() {
    let mut track = ScrollTrack::default();
    let mut g = geometry();
    track.jump(0.0, 0.0, g).unwrap();
    assert_eq!(
        track.sample_frame(1, 10.0, 20.0, g).unwrap().velocity,
        2000.0
    );
    g.viewport_width = 1200.0;
    let info = track.sample_frame(1, 12.0, 20.0, g).unwrap();
    assert_eq!(info.velocity, 2000.0);
    assert_eq!(info.time, 10.0);
    assert_eq!(
        track.sample_frame(1, 13.0, 30.0, g).unwrap().velocity,
        3000.0
    );
    assert_eq!(
        track.sample_frame(2, 20.0, 50.0, g).unwrap().velocity,
        2000.0
    );
    let info = track.info();
    assert_eq!(
        track.sample_frame(1, 21.0, 60.0, g),
        Err(Error::InvalidTime)
    );
    assert_eq!(
        track.sample_frame(2, 19.0, 60.0, g),
        Err(Error::InvalidTime)
    );
    assert_eq!(track.info(), info);
    assert_eq!(
        track.sample_frame(2, 22.0, f64::NAN, g),
        Err(Error::NonFinite)
    );
    assert_eq!(track.info(), info);
    assert_eq!(
        track.sample_frame(2, 23.0, 60.0, g).unwrap().velocity,
        3000.0
    );
}
