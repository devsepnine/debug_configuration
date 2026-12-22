use iced::Theme;
use iced::widget::{checkbox, overlay::menu, scrollable};

pub(crate) struct ControlSize {
    pub height: f32,
    pub padding: [u16; 2],
    pub radius: f32,
}

pub(crate) const SMALL: ControlSize = ControlSize {
    height: 24.0,
    padding: [4, 6],
    radius: 4.0,
};
pub(crate) const MEDIUM: ControlSize = ControlSize {
    height: 28.0,
    padding: [5, 8],
    radius: 6.0,
};
pub(crate) const LARGE: ControlSize = ControlSize {
    height: 36.0,
    padding: [8, 14],
    radius: 8.0,
};

pub(crate) const FIELD_PADDING: [u16; 2] = [7, 10];
pub(crate) const CARD_RADIUS: f32 = 8.0;
pub(crate) const PANEL_RADIUS: f32 = 10.0;
pub(crate) const WINDOW_RADIUS: f32 = 12.0;
pub(crate) const CARD_INSET: f32 = 8.0;
pub(crate) const PANEL_INSET: f32 = 12.0;
pub(crate) const WINDOW_INSET: f32 = 16.0;

pub(crate) fn checkbox_style(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let mut style = checkbox::primary(theme, status);
    style.border.radius = SMALL.radius.into();
    style
}

pub(crate) fn menu_style(theme: &Theme) -> menu::Style {
    let mut style = menu::default(theme);
    style.border.radius = MEDIUM.radius.into();
    style
}

pub(crate) fn scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    for rail in [&mut style.horizontal_rail, &mut style.vertical_rail] {
        rail.border.radius = SMALL.radius.into();
        rail.scroller.border.radius = SMALL.radius.into();
    }
    style
}
