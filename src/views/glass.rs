use crate::messages::Message;
use crate::services::AccentColor;
use crate::widgets::style;
use iced::theme::palette::mix;
use iced::widget::{button, container, text, text_input};
use iced::{Border, Color, Degrees, Element, Font, Length, Theme, border, font, gradient};
use std::sync::OnceLock;

impl AccentColor {
    pub(crate) const ALL: [Self; 6] = [
        Self::Blue,
        Self::Lavender,
        Self::Mint,
        Self::Peach,
        Self::Rose,
        Self::Red,
    ];

    pub(crate) fn swatch(self, light_mode: bool) -> (&'static str, Color) {
        let (name, light, dark) = match self {
            Self::Blue => ("Blue", iced::color!(0x166284), iced::color!(0x80cede)),
            Self::Lavender => ("Lavender", iced::color!(0x6b518f), iced::color!(0xb6a5d4)),
            Self::Mint => ("Mint", iced::color!(0x166c60), iced::color!(0x8bc6b7)),
            Self::Peach => ("Peach", iced::color!(0x93552e), iced::color!(0xd7ab83)),
            Self::Rose => ("Rose", iced::color!(0x974563), iced::color!(0xd3a0b5)),
            Self::Red => ("Red", iced::color!(0xa33229), iced::color!(0xed8978)),
        };
        (name, if light_mode { light } else { dark })
    }
}

pub(crate) fn accent_theme(accent: AccentColor, light_mode: bool) -> Theme {
    static THEMES: [[OnceLock<Theme>; AccentColor::ALL.len()]; 2] =
        [const { [const { OnceLock::new() }; AccentColor::ALL.len()] }; 2];
    THEMES[usize::from(light_mode)][accent as usize]
        .get_or_init(|| {
            let (name, primary) = accent.swatch(light_mode);
            let (background, text, base) = if light_mode {
                (
                    iced::color!(0xedeae2),
                    iced::color!(0x363341),
                    Theme::CatppuccinLatte,
                )
            } else {
                (
                    iced::color!(0x201f2a),
                    iced::color!(0xd5d1d6),
                    Theme::CatppuccinMocha,
                )
            };
            Theme::custom(
                format!("{base} {name}"),
                iced::theme::Palette {
                    primary,
                    background,
                    text,
                    ..base.palette()
                },
            )
        })
        .clone()
}

fn surface_tint(theme: &Theme) -> Color {
    if theme.extended_palette().is_dark {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

pub(crate) fn warning_color(theme: &Theme) -> Color {
    if theme.extended_palette().is_dark {
        iced::color!(0xf2a633)
    } else {
        iced::color!(0x914400)
    }
}

pub(crate) fn backdrop(theme: &Theme) -> gradient::Linear {
    let p = theme.palette();
    let strength = if theme.extended_palette().is_dark {
        0.085
    } else {
        0.19
    };
    let band = mix(p.background, p.primary, strength);
    let edge = mix(p.background, p.primary, strength * 0.75);
    gradient::Linear::new(Degrees(115.0))
        .add_stop(0.0, p.background)
        .add_stop(0.31, p.background)
        .add_stop(0.311, band)
        .add_stop(0.49, mix(p.background, p.primary, strength * 0.45))
        .add_stop(0.491, p.background)
        .add_stop(0.516, p.background)
        .add_stop(0.517, edge)
        .add_stop(0.524, p.background)
}

fn panel_fill(theme: &Theme, translucent: bool) -> gradient::Linear {
    let p = theme.palette();
    let opacity = if translucent { 0.96 } else { 1.0 };
    gradient::Linear::new(Degrees(105.0))
        .add_stop(
            0.0,
            mix(p.background, p.primary, 0.035).scale_alpha(opacity),
        )
        .add_stop(0.55, p.background.scale_alpha(opacity))
        .add_stop(1.0, p.background.scale_alpha(opacity))
}

fn surface_border(theme: &Theme, radius: f32) -> Border {
    Border {
        color: theme.palette().text.scale_alpha(0.25),
        width: 1.0,
        radius: radius.into(),
    }
}

pub(crate) fn panel(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(theme.palette().background.scale_alpha(0.18))
        .border(surface_border(theme, style::PANEL_RADIUS))
}

pub(crate) fn dialog(theme: &Theme) -> container::Style {
    // 뒤쪽 편집기의 글자가 대화상자 본문을 통해 비치지 않게 한다.
    container::Style::default()
        .background(panel_fill(theme, false))
        .border(surface_border(theme, style::WINDOW_RADIUS))
}

pub(crate) const SECTION_FONT: Font = Font {
    weight: font::Weight::Bold,
    ..crate::UI_FONT
};

pub(crate) fn heading(label: &str) -> Element<'_, Message> {
    text(label)
        .font(SECTION_FONT)
        .size(25)
        .width(Length::Fill)
        .into()
}

fn signal_color(theme: &Theme) -> Color {
    if theme.extended_palette().is_dark {
        iced::color!(0xe6cb74)
    } else {
        iced::color!(0xe4c668)
    }
}

pub(crate) fn launch_button(theme: &Theme, status: button::Status) -> button::Style {
    let mut base = button::primary(theme, status);
    let signal = signal_color(theme);
    base.background = Some(
        match status {
            button::Status::Pressed => mix(signal, Color::BLACK, 0.22),
            button::Status::Hovered => mix(signal, Color::WHITE, 0.24),
            _ => signal,
        }
        .into(),
    );
    base.text_color = iced::color!(0x252229);
    base.border.radius = style::LARGE.radius.into();
    base
}

pub(crate) fn header_band(theme: &Theme) -> container::Style {
    let p = theme.palette();
    let field = mix(p.background, p.primary, 0.055);
    let edge = p.primary.scale_alpha(0.13);
    container::Style::default()
        .background(
            gradient::Linear::new(Degrees(115.0))
                .add_stop(0.0, field)
                .add_stop(0.68, field)
                .add_stop(0.681, edge)
                .add_stop(0.70, edge)
                .add_stop(0.701, p.background)
                .add_stop(0.74, p.background)
                .add_stop(0.741, field)
                .add_stop(1.0, field),
        )
        .border(Border::default().rounded(border::Radius::default().top(style::PANEL_RADIUS)))
}

pub(crate) fn muted(theme: &Theme) -> text::Style {
    let p = theme.palette();
    text::Style {
        color: Some(mix(
            p.text,
            p.background,
            if theme.extended_palette().is_dark {
                0.14
            } else {
                0.045
            },
        )),
    }
}

pub(crate) fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = theme.palette();
    let mut style = text_input::default(theme, status);
    let (color, width) = match status {
        text_input::Status::Focused { .. } => (p.primary, 2.0),
        text_input::Status::Hovered => (mix(p.background, p.primary, 0.65), 1.0),
        text_input::Status::Active => (p.text.scale_alpha(0.32), 1.0),
        text_input::Status::Disabled => (p.text.scale_alpha(0.2), 1.0),
    };
    style.background = mix(p.background, surface_tint(theme), 0.45).into();
    style.border = Border {
        color,
        width,
        radius: style::MEDIUM.radius.into(),
    };
    style.placeholder = mix(
        p.text,
        p.background,
        if theme.extended_palette().is_dark {
            0.48
        } else {
            0.08
        },
    );
    style
}

pub(crate) fn secondary(theme: &Theme, status: button::Status) -> button::Style {
    let p = theme.palette();
    let fill = match status {
        button::Status::Hovered => mix(p.background, p.primary, 0.18).into(),
        button::Status::Pressed => mix(p.background, p.primary, 0.28).into(),
        button::Status::Active => panel_fill(theme, true).into(),
        button::Status::Disabled => p.background.scale_alpha(0.4).into(),
    };
    let mut border = surface_border(theme, style::MEDIUM.radius);
    if status == button::Status::Disabled {
        border.color = border.color.scale_alpha(0.4);
    }
    button::Style {
        background: Some(fill),
        text_color: if status == button::Status::Disabled {
            p.text.scale_alpha(0.4)
        } else {
            p.text
        },
        border,
        ..Default::default()
    }
}

pub(crate) fn navigation(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let p = theme.palette();
    let tint = match status {
        button::Status::Pressed => 0.14,
        button::Status::Hovered => 0.10,
        _ if selected => 0.075,
        _ => 0.0,
    };
    button::Style {
        background: (tint > 0.0).then(|| mix(p.background, p.primary, tint).into()),
        text_color: p.text,
        border: Border {
            color: if selected {
                p.primary.scale_alpha(0.68)
            } else {
                Color::TRANSPARENT
            },
            width: 1.0,
            radius: style::MEDIUM.radius.into(),
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::{Background, Gradient};

    fn themes() -> impl Iterator<Item = Theme> {
        [false, true]
            .into_iter()
            .flat_map(|light| AccentColor::ALL.map(|accent| accent_theme(accent, light)))
    }

    #[test]
    fn layout_scale_preserves_surface_and_control_radii() {
        for theme in themes() {
            assert_eq!(dialog(&theme).border.radius, 12.0.into());
            assert_eq!(panel(&theme).border.radius, 10.0.into());
            assert_eq!(
                header_band(&theme).border.radius,
                border::Radius::default().top(10.0)
            );
            assert_eq!(
                input(&theme, text_input::Status::Active).border.radius,
                6.0.into()
            );
            for status in [
                button::Status::Active,
                button::Status::Hovered,
                button::Status::Pressed,
                button::Status::Disabled,
            ] {
                assert_eq!(launch_button(&theme, status).border.radius, 8.0.into());
                assert_eq!(secondary(&theme, status).border.radius, 6.0.into());
                assert_eq!(navigation(&theme, status, true).border.radius, 6.0.into());
            }
        }
    }

    #[test]
    fn muted_text_stays_readable_across_the_window_band() {
        for theme in themes() {
            let text = muted(&theme).color.unwrap();
            for stop in backdrop(&theme).stops.iter().flatten() {
                let contrast = stop.color.relative_contrast(text);
                assert!(
                    contrast >= 4.5,
                    "{theme} backdrop text contrast: {contrast}"
                );
            }
        }
    }

    #[test]
    fn dialog_text_stays_readable_over_each_opaque_stop() {
        for theme in themes() {
            let Some(Background::Gradient(Gradient::Linear(fill))) = dialog(&theme).background
            else {
                panic!("expected a glass dialog gradient");
            };
            for stop in fill.stops.iter().flatten() {
                assert_eq!(stop.color.a, 1.0);
                let contrast = stop.color.relative_contrast(muted(&theme).color.unwrap());
                assert!(contrast >= 4.5, "{theme} dialog text contrast: {contrast}");
            }
        }
    }

    #[test]
    fn input_focus_and_placeholder_remain_visible() {
        for theme in themes() {
            let field = input(&theme, text_input::Status::Active);
            let focus = input(&theme, text_input::Status::Focused { is_hovered: false });
            let Background::Color(fill) = field.background else {
                panic!("expected an opaque input surface");
            };
            assert!(fill.relative_contrast(field.placeholder) >= 4.5);
            assert!(fill.relative_contrast(focus.border.color) >= 3.0);
            assert!(focus.border.width > field.border.width);
        }
    }
}
