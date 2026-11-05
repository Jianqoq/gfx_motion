use gfx_motion::gestures::{KeyboardPress, PressPhase};

#[test]
fn enter_press_repeats_focus_loss_and_pointer_overlap_follow_one_focus_lifetime() {
    let mut press = KeyboardPress::default();
    assert_eq!(press.enter_up(), None);
    assert_eq!(press.enter_down(true), None);
    assert!(!press.is_active());
    assert_eq!(press.enter_down(false), Some(PressPhase::Start));
    for _ in 0..100 {
        assert_eq!(press.enter_down(true), None);
    }
    assert!(press.is_active());
    assert_eq!(press.blur(), Some(PressPhase::Cancel));
    assert!(!press.is_active());
    assert_eq!(press.blur(), None);
    assert_eq!(press.enter_up(), None);
    assert_eq!(press.enter_down(false), Some(PressPhase::Start));
    assert_eq!(press.enter_up(), Some(PressPhase::End));
    assert_eq!(press.enter_up(), None);
    // A different gesture can clear shared press state while Enter is held. Upstream permits
    // a subsequent down to start again; it does not add a second, conflicting repeat flag.
    assert_eq!(press.enter_down(false), Some(PressPhase::Start));
    assert_eq!(press.enter_down(false), Some(PressPhase::Start));
    assert_eq!(press.enter_up(), Some(PressPhase::End));
}
