use gfx_motion::gestures::{KeyboardPress, PressPhase};

#[derive(Clone, Copy, Debug)]
enum Action {
    EnterDown,
    EnterUp,
    OtherDown,
    OtherUp,
    Blur,
    Focus,
    PointerStart,
    PointerEnd,
}
include!("fixtures/keyboard.rs");

#[test]
fn pinned_upstream_focus_scoped_keyboard_press() {
    for (index, scenario) in CASES.iter().enumerate() {
        let mut press = KeyboardPress::default();
        let mut focused = true;
        let mut is_pressing = false;
        for &(action, expected, pressing) in *scenario {
            let actual = match action {
                Action::EnterDown if focused => press.enter_down(is_pressing),
                Action::EnterUp if focused => press.enter_up(),
                Action::Blur => {
                    focused = false;
                    press.blur()
                }
                Action::Focus => {
                    if !focused {
                        press = KeyboardPress::default();
                    }
                    focused = true;
                    None
                }
                Action::PointerStart => {
                    is_pressing = true;
                    None
                }
                Action::PointerEnd => {
                    is_pressing = false;
                    None
                }
                _ => None,
            };
            if let Some(phase) = actual {
                is_pressing = phase == PressPhase::Start;
            }
            assert_eq!(actual, expected, "scenario {index}, {action:?}");
            assert_eq!(is_pressing, pressing, "scenario {index}, {action:?}");
        }
    }
}
