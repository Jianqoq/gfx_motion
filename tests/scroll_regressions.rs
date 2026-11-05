// Generated from unmodified Motion 3a1eeca4692d5a01db86f70f6647af60816ec846.
#[test]
fn pinned_scroll_progress_clamps_and_handles_empty_ranges() {
    assert_eq!(gfx_motion::layout::scroll_progress(0.0, 0.0).unwrap(), 1.0);
    assert_eq!(
        gfx_motion::layout::scroll_progress(-20.0, 0.0).unwrap(),
        1.0
    );
    assert_eq!(
        gfx_motion::layout::scroll_progress(-20.0, 100.0).unwrap(),
        0.0
    );
    assert_eq!(
        gfx_motion::layout::scroll_progress(150.0, 100.0).unwrap(),
        1.0
    );
    assert_eq!(
        gfx_motion::layout::scroll_progress(50.0, 100.0).unwrap(),
        0.5
    );
}
