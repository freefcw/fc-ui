use gpui::*;

pub trait StyledExt: Styled + Sized {
    fn center(self) -> Self {
        self.flex().items_center().justify_center()
    }
}

impl<T: Styled + Sized> StyledExt for T {}
