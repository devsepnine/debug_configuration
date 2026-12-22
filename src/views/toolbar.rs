use crate::messages::Message;
use crate::utils::{ICON_ADD, ICON_EXPORT, ICON_IMPORT, ICON_SAVE, ICON_SETTINGS};
use crate::views::shared::{IconButtonState, icon_button_foreground, icon_tooltip};
use crate::widgets::style;
use iced::{
    Element, Length, Theme,
    widget::{Space, button, container, row, svg, text, tooltip},
};

/// 구성 목록 하단 도구 모음.
///
/// 자주 쓰는 추가 동작은 이름을 표시하고 파일 작업을 나란히 배치한다.
/// (Import/Export는 짝 기능이므로 인접 배치)
pub fn view_toolbar() -> Element<'static, Message> {
    let add_btn = button(
        row![
            svg(svg::Handle::from_memory(ICON_ADD))
                .width(14)
                .height(14)
                .style(toolbar_icon_style),
            text("Add").size(13)
        ]
        .spacing(5)
        .align_y(iced::Alignment::Center),
    )
    .height(style::MEDIUM.height)
    .padding(style::MEDIUM.padding)
    .on_press(Message::AddConfiguration)
    .style(crate::views::glass::secondary);
    let import_btn = toolbar_button("Import", ICON_IMPORT, Message::ImportConfigurations);
    let export_btn = toolbar_button("Export", ICON_EXPORT, Message::OpenExportModal);
    let save_btn = toolbar_button("Save", ICON_SAVE, Message::SaveConfigurations);
    let settings_btn = toolbar_button("Settings", ICON_SETTINGS, Message::OpenSettingsModal);

    row![
        add_btn,
        Space::new().width(Length::Fill),
        import_btn,
        export_btn,
        save_btn,
        settings_btn
    ]
    .spacing(4)
    .into()
}

fn toolbar_button(
    label: &'static str,
    icon: &'static [u8],
    on_press: Message,
) -> Element<'static, Message> {
    let icon = container(
        svg(svg::Handle::from_memory(icon))
            .width(16)
            .height(16)
            .style(toolbar_icon_style),
    )
    .center_x(Length::Fill)
    .center_y(Length::Fill);

    let button = button(icon)
        .width(style::MEDIUM.height)
        .height(style::MEDIUM.height)
        .padding(0)
        .on_press(on_press)
        .style(|theme, status| crate::views::glass::navigation(theme, status, false));

    tooltip(button, icon_tooltip(label), tooltip::Position::Bottom).into()
}

fn toolbar_icon_style(theme: &Theme, _status: svg::Status) -> svg::Style {
    svg::Style {
        color: Some(icon_button_foreground(theme, IconButtonState::Active)),
    }
}
