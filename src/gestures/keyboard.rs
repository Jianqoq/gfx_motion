//! The focus-scoped Enter lifetime from Motion's enableKeyboardPress helper.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressPhase {
    Start,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyboardPress {
    active: bool,
}
impl KeyboardPress {
    pub fn is_active(&self) -> bool {
        self.active
    }
    /// A focused Enter-down. Shared press state suppresses repeats and concurrent pointer press.
    /// Other keys are filtered by the host, exactly as in Motion's keyboard helper.
    pub fn enter_down(&mut self, is_pressing: bool) -> Option<PressPhase> {
        if is_pressing {
            return None;
        }
        self.active = true;
        Some(PressPhase::Start)
    }
    pub fn enter_up(&mut self) -> Option<PressPhase> {
        std::mem::take(&mut self.active).then_some(PressPhase::End)
    }
    /// Focus/window loss cancels a keyboard press once; it never completes a pointer press.
    pub fn blur(&mut self) -> Option<PressPhase> {
        std::mem::take(&mut self.active).then_some(PressPhase::Cancel)
    }
}
