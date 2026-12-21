use iced::Theme;
use iced::widget::{checkbox, overlay::menu, scrollable};

pub(crate) const BORDER_RADIUS: f32 = 8.0;

pub(crate) fn checkbox_style(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let mut style = checkbox::primary(theme, status);
    style.border.radius = BORDER_RADIUS.into();
    style
}

pub(crate) fn menu_style(theme: &Theme) -> menu::Style {
    let mut style = menu::default(theme);
    style.border.radius = BORDER_RADIUS.into();
    style
}

pub(crate) fn scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    for rail in [&mut style.horizontal_rail, &mut style.vertical_rail] {
        rail.border.radius = BORDER_RADIUS.into();
        rail.scroller.border.radius = BORDER_RADIUS.into();
    }
    style
}
