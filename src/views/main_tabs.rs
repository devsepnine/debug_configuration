use crate::messages::{Message, ViewMode};
use crate::utils::{ICON_CONFIGURATIONS, ICON_SESSIONS};
use crate::views::glass;
use crate::widgets::style::BORDER_RADIUS;
use iced::{
    Background, Border, Element, Length, Theme,
    widget::{Space, button, container, row, stack, svg, text},
};

/// 메인 네비게이션 탭 렌더링
///
/// 구성 관리와 실행 세션 간 전환을 위한 탭 버튼
///
/// # Arguments
/// * `current_view` - 현재 활성화된 뷰 모드
/// * `has_sessions` - 목록에 세션이 있는지 여부
pub fn view_main_tabs(current_view: ViewMode, has_sessions: bool) -> Element<'static, Message> {
    let config_btn = view_main_tab_button(
        "Configurations",
        "F1",
        ICON_CONFIGURATIONS,
        current_view == ViewMode::Configuration,
        Message::SwitchView(ViewMode::Configuration),
        false,
    );
    let sessions_btn = view_main_tab_button(
        "Sessions",
        "F2",
        ICON_SESSIONS,
        current_view == ViewMode::Sessions,
        Message::SwitchView(ViewMode::Sessions),
        has_sessions,
    );

    row![config_btn, sessions_btn].spacing(4).into()
}

fn view_main_tab_button(
    label: &'static str,
    shortcut: &'static str,
    icon: &'static [u8],
    is_active: bool,
    on_press: Message,
    show_indicator: bool,
) -> Element<'static, Message> {
    button(
        row![
            main_tab_icon(icon, is_active, show_indicator),
            text(label).size(14),
            text(shortcut).font(crate::D2CODING).size(11)
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    )
    .padding([5, 8])
    .on_press(on_press)
    .style(move |theme, status| {
        if is_active {
            let mut style = button::primary(theme, status);
            style.border.radius = BORDER_RADIUS.into();
            style
        } else {
            glass::navigation(theme, status, false)
        }
    })
    .into()
}

fn main_tab_icon(
    icon: &'static [u8],
    is_active: bool,
    show_indicator: bool,
) -> Element<'static, Message> {
    let icon = container(
        svg(svg::Handle::from_memory(icon))
            .width(15)
            .height(15)
            .style(move |theme: &Theme, status| main_tab_icon_style(theme, status, is_active)),
    )
    .center_x(18)
    .center_y(18);

    if show_indicator {
        stack![
            icon,
            container(live_session_dot())
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Top)
                .padding(0),
        ]
        .width(18)
        .height(18)
        .into()
    } else {
        icon.into()
    }
}

fn live_session_dot() -> iced::widget::Container<'static, Message> {
    container(Space::new())
        .width(7)
        .height(7)
        .style(live_session_dot_style)
}

fn main_tab_icon_style(theme: &Theme, _status: svg::Status, is_active: bool) -> svg::Style {
    svg::Style {
        color: Some(if is_active {
            theme.extended_palette().primary.base.text
        } else {
            theme.palette().text
        }),
    }
}

fn live_session_dot_style(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(Background::Color(palette.success.base.color)),
        border: Border {
            radius: BORDER_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}
