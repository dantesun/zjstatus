use crate::config::ZellijState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickButton {
    Left,
    Right,
}

/// A mouse press inside the bar: `position` is the horizontal cell inside the
/// clicked widget, `line` is the row the press happened on (needed to place a
/// context menu) and `button` says which mouse button was used.
#[derive(Clone, Copy, Debug)]
pub struct Click {
    pub position: usize,
    pub line: usize,
    pub button: ClickButton,
}

pub trait Widget {
    fn process(&self, name: &str, state: &ZellijState) -> String;
    fn process_click(&self, name: &str, state: &ZellijState, click: Click);
}
