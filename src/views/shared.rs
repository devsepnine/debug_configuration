use crate::messages::Message;
use crate::widgets::style;
use iced::{
    Background, Border, Color, Shadow, Theme,
    widget::{button, container, text},
};
use uuid::Uuid;

/// 세션 출력 검색바 입력 위젯의 안정적 Id (세션별 고유). Ctrl+F 포커스(app)와
/// text_input `.id()`(pane_view)가 동일 Id를 공유하도록 한 곳에서 생성한다.
pub(crate) fn session_search_input_id(session_id: Uuid) -> iced::advanced::widget::Id {
    iced::advanced::widget::Id::from(format!("session-search-{session_id}"))
}

/// 세션 stdin 입력바 위젯의 안정적 Id (세션별 고유). Cmd+I 포커스(app)와
/// text_input `.id()`(pane_view)가 동일 Id를 공유한다.
pub(crate) fn session_stdin_input_id(session_id: Uuid) -> iced::advanced::widget::Id {
    iced::advanced::widget::Id::from(format!("session-stdin-{session_id}"))
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum IconButtonState {
    Active,
    Inactive,
    Disabled,
}

pub(crate) fn icon_button_style(
    theme: &Theme,
    status: button::Status,
    state: IconButtonState,
) -> button::Style {
    let mut style =
        if matches!(state, IconButtonState::Inactive) && status != button::Status::Disabled {
            super::glass::navigation(theme, status, false)
        } else {
            super::glass::secondary(theme, status)
        };
    if status != button::Status::Disabled {
        style.text_color = icon_button_foreground(theme, state);
    }
    style
}

pub(crate) fn icon_button_foreground(theme: &Theme, state: IconButtonState) -> Color {
    match state {
        IconButtonState::Active => theme.palette().primary,
        IconButtonState::Inactive | IconButtonState::Disabled => {
            theme.palette().text.scale_alpha(0.78)
        }
    }
}

pub(crate) fn chrome_border_color(theme: &Theme) -> Color {
    Color {
        a: 0.10,
        ..theme.extended_palette().background.base.text
    }
}

pub fn icon_tooltip(label: &'static str) -> iced::widget::Container<'static, Message> {
    container(text(label).size(12))
        .padding(style::MEDIUM.padding)
        .style(icon_tooltip_style)
}

fn icon_tooltip_style(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(Background::Color(palette.background.strong.color)),
        text_color: Some(palette.background.strong.text),
        border: Border {
            width: 1.0,
            color: Color {
                a: 0.18,
                ..palette.background.base.text
            },
            radius: style::MEDIUM.radius.into(),
        },
        shadow: Shadow {
            color: Color {
                a: 0.24,
                ..palette.background.base.text
            },
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 12.0,
        },
        ..container::Style::default()
    }
}
