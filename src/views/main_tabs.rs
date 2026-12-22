use crate::messages::{Message, ViewMode};
use crate::utils::{ICON_CONFIGURATIONS, ICON_SESSIONS};
use crate::views::glass;
use crate::widgets::style;
use iced::{
    Alignment, Border, Element, Theme,
    widget::{button, container, row, svg, text},
};

pub fn view_main_tabs(current_view: ViewMode, running: usize) -> Element<'static, Message> {
    row![
        view_main_tab_button(
            "Configurations",
            "F1",
            ICON_CONFIGURATIONS,
            current_view == ViewMode::Configuration,
            Message::SwitchView(ViewMode::Configuration),
            0
        ),
        view_main_tab_button(
            "Sessions",
            "F2",
            ICON_SESSIONS,
            current_view == ViewMode::Sessions,
            Message::SwitchView(ViewMode::Sessions),
            running
        ),
    ]
    .spacing(4)
    .into()
}

fn view_main_tab_button(
    label: &'static str,
    shortcut: &'static str,
    icon: &'static [u8],
    is_active: bool,
    on_press: Message,
    running: usize,
) -> Element<'static, Message> {
    let icon = svg(svg::Handle::from_memory(icon))
        .width(15)
        .height(15)
        .style(move |theme: &Theme, _| svg::Style {
            color: Some(if is_active {
                theme.extended_palette().primary.base.text
            } else {
                theme.palette().text
            }),
        });
    let mut content = row![icon, text(label).size(14)]
        .spacing(6)
        .align_y(Alignment::Center);
    if running > 0 {
        content = content.push(
            container(text(running.to_string()).font(glass::SECTION_FONT).size(11))
                .padding([1, 5])
                .style(|theme: &Theme| {
                    let color = theme.extended_palette().success.base;
                    container::Style::default()
                        .background(color.color)
                        .color(color.text)
                        .border(Border::default().rounded(style::SMALL.radius))
                }),
        );
    }
    button(content.push(text(shortcut).size(11)))
        .height(style::MEDIUM.height)
        .padding(style::MEDIUM.padding)
        .on_press(on_press)
        .style(move |theme, status| {
            if is_active {
                let mut style = button::primary(theme, status);
                style.border.radius = style::MEDIUM.radius.into();
                style
            } else {
                glass::navigation(theme, status, false)
            }
        })
        .into()
}
