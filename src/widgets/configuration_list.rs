use crate::messages::{ConfigurationDropPosition, Message};
use crate::models::{ConfigurationType, RunConfiguration};
use crate::utils::{
    ICON_MORE, ICON_PLAY, ICON_TYPE_APPLICATION, ICON_TYPE_COMPOUND, ICON_TYPE_KOTLIN,
    ICON_TYPE_NODE, ICON_TYPE_SHELL, ICON_TYPE_SPRING_BOOT, truncate_text,
};
use crate::widgets::style;
use iced::{
    Alignment::{self},
    Background, Border, Color, Element, Length, Padding, Shadow, Theme, Vector,
    alignment::Horizontal,
    widget::text::Wrapping,
    widget::{
        Column, Space, button, column, container, mouse_area, row, scrollable, svg, text, tooltip,
    },
};

const LIST_ITEM_CONTENT_HEIGHT: f32 = 36.0;
const LIST_ITEM_HEIGHT: f32 = LIST_ITEM_CONTENT_HEIGHT + 2.0 * style::CARD_INSET;

pub fn configuration_list(
    configurations: &[RunConfiguration],
    selected_config_index: Option<usize>,
    name_max_width: usize,
    actions_for: Option<uuid::Uuid>,
    dragging_config_index: Option<usize>,
    hovered_drop_target: Option<(usize, ConfigurationDropPosition)>,
) -> Element<'_, Message> {
    let mut list_items = Column::new()
        .spacing(1)
        .padding(Padding::new(6.0).left(0.0).right(6.0));

    for (index, config) in configurations.iter().enumerate() {
        let item_state = ConfigurationItemState {
            index,
            is_selected: selected_config_index == Some(index),
            is_dragging: dragging_config_index == Some(index),
            is_drop_target: dragging_config_index.is_some()
                && hovered_drop_target.is_some_and(|(hovered_index, _)| hovered_index == index),
            dragging_config_index,
            hovered_drop_target,
            name_max_width,
            actions_open: actions_for == Some(config.id),
        };

        list_items = list_items.push(view_configuration_item(config, item_state));
    }

    if dragging_config_index
        .is_some_and(|dragging_index| dragging_index + 1 != configurations.len())
    {
        let trailing_drop_target =
            hovered_drop_target == Some((configurations.len(), ConfigurationDropPosition::Before));

        list_items = list_items.push(view_trailing_drop_target(
            configurations.len(),
            trailing_drop_target,
        ));
    }

    scrollable(list_items)
        .style(style::scrollable_style)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::default()
                .width(4)
                .scroller_width(4)
                .spacing(0.0),
        ))
        .into()
}

#[derive(Clone, Copy)]
struct ConfigurationItemState {
    actions_open: bool,
    index: usize,
    is_selected: bool,
    is_dragging: bool,
    is_drop_target: bool,
    dragging_config_index: Option<usize>,
    hovered_drop_target: Option<(usize, ConfigurationDropPosition)>,
    name_max_width: usize,
}

fn view_configuration_item(
    config: &RunConfiguration,
    item_state: ConfigurationItemState,
) -> Element<'_, Message> {
    let content_row = row![
        selection_bar(item_state.is_selected, item_state.is_dragging),
        view_configuration_summary(config, item_state.is_selected, item_state.name_max_width,),
        action_button(
            ICON_PLAY,
            16,
            Message::RunConfiguration(Some(item_state.index)),
        ),
        action_button(
            ICON_MORE,
            16,
            if item_state.actions_open {
                Message::DismissConfigurationActions(config.id)
            } else {
                Message::ShowConfigurationActions(config.id)
            },
        ),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .height(Length::Fixed(LIST_ITEM_CONTENT_HEIGHT));

    let item_area: Element<'_, Message> = mouse_area(
        container(content_row)
            .width(Length::Fill)
            .padding(style::CARD_INSET)
            .style(move |theme| {
                configuration_item_style(
                    theme,
                    item_state.is_selected,
                    item_state.is_dragging,
                    item_state.is_drop_target,
                )
            }),
    )
    .on_press(Message::StartConfigurationDrag(item_state.index))
    .on_move(move |point| {
        Message::ConfigurationDragHovered(
            item_state.index,
            if point.y < LIST_ITEM_HEIGHT / 2.0 {
                ConfigurationDropPosition::Before
            } else {
                ConfigurationDropPosition::After
            },
        )
    })
    .on_exit(Message::ConfigurationDragExited(item_state.index))
    .into();

    let preview_position = drop_preview_position(
        item_state.dragging_config_index,
        item_state.hovered_drop_target,
        item_state.index,
        item_state.is_drop_target,
    );

    Column::new()
        .push(preview_position.is_before.then(drop_gap))
        .push(item_area)
        .push(item_state.actions_open.then(|| {
            row![
                Space::new().width(Length::Fill),
                button(text("Duplicate").size(12))
                    .height(style::SMALL.height)
                    .padding(style::SMALL.padding)
                    .style(menu_action_style)
                    .on_press(Message::CloneConfiguration(Some(item_state.index))),
                button(text("Delete…").size(12))
                    .height(style::SMALL.height)
                    .padding(style::SMALL.padding)
                    .style(menu_action_style)
                    .on_press(Message::RequestDeleteConfiguration(Some(item_state.index))),
            ]
            .spacing(4)
            .padding([2, 4])
        }))
        .push(preview_position.is_after.then(drop_gap))
        .spacing(0)
        .into()
}

fn view_trailing_drop_target(drop_index: usize, is_active: bool) -> Element<'static, Message> {
    let gap = if is_active {
        drop_gap()
    } else {
        trailing_drop_hit_area()
    };

    mouse_area(gap)
        .on_enter(Message::ConfigurationDragHovered(
            drop_index,
            ConfigurationDropPosition::Before,
        ))
        .on_move(move |_point| {
            Message::ConfigurationDragHovered(drop_index, ConfigurationDropPosition::Before)
        })
        .on_exit(Message::ConfigurationDragExited(drop_index))
        .into()
}

fn trailing_drop_hit_area() -> Element<'static, Message> {
    container(Space::new().height(0))
        .height(LIST_ITEM_HEIGHT)
        .width(Length::Fill)
        .style(|_theme: &Theme| container::Style::default())
        .into()
}

struct DropPreviewPosition {
    is_before: bool,
    is_after: bool,
}

fn drop_preview_position(
    dragging_config_index: Option<usize>,
    hovered_drop_target: Option<(usize, ConfigurationDropPosition)>,
    index: usize,
    is_drop_target: bool,
) -> DropPreviewPosition {
    if !is_drop_target
        || dragging_config_index.is_some_and(|dragging_index| {
            is_same_configuration_position(dragging_index, index, hovered_drop_target)
        })
    {
        return DropPreviewPosition {
            is_before: false,
            is_after: false,
        };
    }

    let is_after = hovered_drop_target == Some((index, ConfigurationDropPosition::After));

    DropPreviewPosition {
        is_before: !is_after,
        is_after,
    }
}

fn is_same_configuration_position(
    dragging_index: usize,
    index: usize,
    hovered_drop_target: Option<(usize, ConfigurationDropPosition)>,
) -> bool {
    hovered_drop_target.is_some_and(|(_, position)| {
        dragging_index == index
            || (dragging_index + 1 == index && position == ConfigurationDropPosition::Before)
            || (dragging_index == index + 1 && position == ConfigurationDropPosition::After)
    })
}

fn drop_gap() -> Element<'static, Message> {
    container(Space::new().height(0))
        .height(LIST_ITEM_HEIGHT)
        .width(Length::Fill)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();

            container::Style {
                background: Some(Background::Color(Color {
                    a: 0.14,
                    ..palette.primary.base.color
                })),
                border: Border {
                    width: 1.0,
                    color: Color {
                        a: 0.42,
                        ..palette.primary.strong.color
                    },
                    radius: style::CARD_RADIUS.into(),
                },
                ..container::Style::default()
            }
        })
        .into()
}

fn view_configuration_summary(
    config: &RunConfiguration,
    is_selected: bool,
    name_max_width: usize,
) -> Element<'_, Message> {
    let display_name = truncate_text(&config.name, name_max_width);

    // 툴팁 박스 폭을 이름 영역 폭과 맞춰, 중앙 정렬 overlay의 좌측 가장자리가
    // 이름 시작점과 정렬되도록 한다 (iced tooltip은 anchor 중앙 정렬만 지원).
    // themed_name_text의 size(14)와 동일한 폰트 크기로 폭을 계산해야 정확하다.
    const NAME_FONT_SIZE: f32 = 14.0;
    let tooltip_width = name_max_width as f32 * crate::utils::monospace_char_width(NAME_FONT_SIZE);

    let name_area: Element<'_, Message> = container(
        column![
            themed_name_text(display_name, is_selected),
            text(config.config_type().to_string()).size(11)
        ]
        .spacing(2),
    )
    .width(Length::Fill)
    .center_y(Length::Fill)
    .into();

    let name_with_tooltip = tooltip(
        name_area,
        view_name_tooltip(&config.name, tooltip_width, NAME_FONT_SIZE),
        tooltip::Position::Top,
    )
    .gap(4);

    container(
        row![
            container(type_icon(config.config_type(), is_selected)).center_y(Length::Fill),
            Space::new().width(6),
            name_with_tooltip,
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// 구성 타입을 나타내는 아이콘 뱃지. 배경 없이 아이콘 자체에 타입별 색을 입혀
/// (APP=primary, SH=success, Node=danger, Kotlin=#7F52FF, Spring Boot=#6DB33F,
/// Multi=secondary) 한눈에 구분되게 한다.
fn type_icon(
    config_type: ConfigurationType,
    is_selected: bool,
) -> iced::widget::Container<'static, Message> {
    const ICON_SIZE: u16 = 14;
    // 박스는 아이콘과 동일 크기(여백 없음). 둘을 같이 키우려면 ICON_SIZE만 조정한다.
    const BOX_SIZE: u16 = ICON_SIZE;

    let icon = match config_type {
        ConfigurationType::Application => ICON_TYPE_APPLICATION,
        ConfigurationType::ShellScript => ICON_TYPE_SHELL,
        ConfigurationType::Node => ICON_TYPE_NODE,
        ConfigurationType::Kotlin => ICON_TYPE_KOTLIN,
        ConfigurationType::SpringBoot => ICON_TYPE_SPRING_BOOT,
        ConfigurationType::Compound => ICON_TYPE_COMPOUND,
    };

    container(
        svg(svg::Handle::from_memory(icon))
            .width(u32::from(ICON_SIZE))
            .height(u32::from(ICON_SIZE))
            .style(move |theme: &Theme, _status| {
                let palette = theme.extended_palette();
                let base_color = match config_type {
                    ConfigurationType::Application => palette.primary.base.color,
                    ConfigurationType::ShellScript => palette.success.base.color,
                    ConfigurationType::Node => palette.danger.base.color,
                    // Kotlin 브랜드 퍼플 (#7F52FF) — 팔레트 4슬롯이 모두 사용 중이라 고정색 사용
                    ConfigurationType::Kotlin => Color::from_rgb8(0x7F, 0x52, 0xFF),
                    // Spring Boot 브랜드 그린 (#6DB33F) — 팔레트 슬롯이 모두 사용 중이라 Kotlin처럼 고정색 사용
                    ConfigurationType::SpringBoot => Color::from_rgb8(0x6D, 0xB3, 0x3F),
                    ConfigurationType::Compound => palette.secondary.base.color,
                };

                svg::Style {
                    color: Some(Color {
                        a: if is_selected { 0.95 } else { 0.72 },
                        ..base_color
                    }),
                }
            }),
    )
    .width(u32::from(BOX_SIZE))
    .height(u32::from(BOX_SIZE))
}

/// 이름 전체를 보여주는 hover 툴팁. `box_width`는 anchor 이름 영역 폭과 맞춰
/// 중앙 정렬 overlay의 좌측 가장자리가 이름 시작점과 정렬되게 한다.
/// 구성 리스트와 세션 리스트가 공유한다.
pub(crate) fn view_name_tooltip(
    name: &str,
    box_width: f32,
    font_size: f32,
) -> iced::widget::Container<'_, Message> {
    // 툴팁 텍스트 시작점을 anchor(이름)의 시작점과 정렬한다.
    // iced tooltip은 anchor 중앙 정렬만 지원하므로, 박스 폭 W에 대해
    // 텍스트 시작 x = box.x + PADDING = (anchor.center - W/2) + PADDING.
    // 이를 anchor.x(= anchor.center - anchor.width/2)와 같게 두면 W = anchor.width + 2*PADDING.
    // box_width가 anchor(이름 영역) 폭이므로 좌우 padding 합을 더한다.
    const PADDING: f32 = 8.0;
    let outer_width = box_width.max(48.0) + 2.0 * PADDING;

    container(
        text(name)
            .font(crate::UI_FONT)
            .size(font_size)
            .align_x(Horizontal::Left)
            .width(Length::Fill)
            // 공백 없는 긴 이름도 박스를 벗어나지 않도록 단어 우선, 안 되면 글자 단위로 줄바꿈
            .wrapping(Wrapping::WordOrGlyph),
    )
    .width(Length::Fixed(outer_width))
    .padding(PADDING)
    .style(name_tooltip_style)
}

fn action_button(
    icon: &'static [u8],
    icon_size: u16,
    on_press: Message,
) -> iced::widget::Button<'static, Message> {
    button(icon_container(icon, icon_size))
        .width(style::SMALL.height)
        .height(style::SMALL.height)
        .padding(0)
        .on_press(on_press)
        .style(action_button_style)
}

fn icon_container(
    icon: &'static [u8],
    icon_size: u16,
) -> iced::widget::Container<'static, Message> {
    container(
        svg(svg::Handle::from_memory(icon))
            .width(u32::from(icon_size))
            .height(u32::from(icon_size))
            .style(|theme: &Theme, _status| svg::Style {
                color: Some(Color {
                    a: 0.60,
                    ..theme.extended_palette().background.base.text
                }),
            }),
    )
    .center_x(Length::Fill)
    .center_y(Length::Fill)
}

fn selection_bar(
    is_selected: bool,
    is_dragging: bool,
) -> iced::widget::Container<'static, Message> {
    let bar = container(Space::new().width(0))
        .width(2)
        .height(Length::Fixed(24.0));

    if is_dragging {
        bar.style(|theme| selection_bar_style(theme, true))
    } else if is_selected {
        bar.style(|theme| selection_bar_style(theme, false))
    } else {
        bar
    }
}

fn themed_name_text(label: String, is_selected: bool) -> iced::widget::Text<'static, Theme> {
    text(label)
        .font(crate::UI_FONT)
        .align_x(Horizontal::Left)
        .width(Length::Fill)
        .size(14)
        .line_height(1.0)
        .wrapping(Wrapping::None)
        .style(move |theme: &Theme| iced::widget::text::Style {
            color: Some(Color {
                a: if is_selected { 0.94 } else { 0.74 },
                ..theme.extended_palette().background.base.text
            }),
        })
}

fn name_tooltip_style(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(palette.background.base.text),
        // 뒷배경(base)과 구분되도록 더 밝은 surface 색 + 그림자로 떠 있는 느낌을 준다.
        background: Some(Background::Color(palette.background.strong.color)),
        border: Border {
            width: 1.0,
            color: Color {
                a: 0.5,
                ..palette.background.strong.color
            },
            radius: style::MEDIUM.radius.into(),
        },
        shadow: Shadow {
            color: Color {
                a: 0.45,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..Default::default()
    }
}

fn selection_bar_style(theme: &Theme, is_dragging: bool) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(iced::Background::Color(if is_dragging {
            palette.primary.strong.color
        } else {
            Color {
                a: 0.88,
                ..palette.primary.base.color
            }
        })),
        border: Border {
            width: 0.0,
            color: Color::TRANSPARENT,
            radius: style::SMALL.radius.into(),
        },
        ..Default::default()
    }
}

fn configuration_item_style(
    theme: &Theme,
    is_selected: bool,
    is_dragging: bool,
    is_drop_target: bool,
) -> container::Style {
    let palette = theme.extended_palette();

    let background = if is_dragging {
        Color {
            a: 0.10,
            ..palette.primary.base.color
        }
    } else if is_drop_target {
        Color {
            a: 0.05,
            ..palette.background.weak.color
        }
    } else if is_selected {
        Color {
            a: 0.16,
            ..palette.primary.base.color
        }
    } else {
        Color::TRANSPARENT
    };

    let border_color = if is_dragging {
        Color {
            a: 0.42,
            ..palette.primary.strong.color
        }
    } else if is_drop_target {
        Color {
            a: 0.10,
            ..palette.background.strong.color
        }
    } else {
        Color::TRANSPARENT
    };

    container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            width: if is_dragging || is_drop_target {
                1.0
            } else {
                0.0
            },
            color: border_color,
            radius: style::CARD_RADIUS.into(),
        },
        ..Default::default()
    }
}

fn action_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();

    let background = match status {
        button::Status::Hovered => Color {
            a: 0.10,
            ..palette.background.strong.color
        },
        button::Status::Pressed => Color {
            a: 0.28,
            ..palette.primary.base.color
        },
        _ => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(Background::Color(background)),
        border: Border {
            radius: style::SMALL.radius.into(),
            ..Border::default()
        },
        text_color: Color {
            a: 0.66,
            ..palette.background.base.text
        },
        ..button::Style::default()
    }
}

fn menu_action_style(theme: &Theme, status: button::Status) -> button::Style {
    let mut style = button::subtle(theme, status);
    style.border.radius = style::SMALL.radius.into();
    style
}
