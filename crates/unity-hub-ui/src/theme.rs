use std::sync::OnceLock;

use iced::border::Radius;
use iced::theme::palette::Seed;
use iced::widget::{self as widget, button, container, overlay, rule, text};
use iced::{Background, Border, Color, Shadow, Theme};

use crate::tokens::{radius, TOKENS};

pub use unity_hub_model::Tone;

pub fn tone_color(tone: Tone) -> Color {
    let palette = &TOKENS.palette;
    match tone {
        Tone::Neutral => palette.muted,
        Tone::Accent => palette.text,
        Tone::Success => palette.success,
        Tone::Warning => palette.warning,
        Tone::Danger => palette.danger,
        Tone::Info => palette.info,
        Tone::Highlight => palette.highlight,
    }
}

fn alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

fn border(color: Color, width: f32, radius: impl Into<Radius>) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

fn surface(background: Color, border_color: Color, corner: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(background)),
        border: border(
            border_color,
            if border_color.a > 0.0 { 1.0 } else { 0.0 },
            corner,
        ),
        ..Default::default()
    }
}

pub fn app_theme() -> Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    THEME
        .get_or_init(|| {
            let palette = &TOKENS.palette;
            Theme::custom(
                "Unity Rust Hub",
                Seed {
                    background: palette.background,
                    text: palette.text,
                    primary: palette.accent,
                    success: palette.success,
                    warning: palette.warning,
                    danger: palette.danger,
                },
            )
        })
        .clone()
}

// ---------------------------------------------------------------------------
// Surfaces

pub fn page(_theme: &Theme) -> container::Style {
    surface(TOKENS.palette.background, Color::TRANSPARENT, 0.0)
}

pub fn sidebar(_theme: &Theme) -> container::Style {
    surface(TOKENS.sidebar_background, Color::TRANSPARENT, 0.0)
}

/// The 1 px column between the sidebar and the page.
pub fn vertical_line(_theme: &Theme) -> container::Style {
    surface(TOKENS.palette.border, Color::TRANSPARENT, 0.0)
}

pub fn card(_theme: &Theme) -> container::Style {
    surface(TOKENS.palette.panel, TOKENS.palette.border, radius::CARD)
}

/// A raised block inside a card: breaking-change items, version strips.
pub fn raised(_theme: &Theme) -> container::Style {
    surface(
        TOKENS.palette.panel_raised,
        Color::TRANSPARENT,
        radius::TILE,
    )
}

/// A recessed surface inside a card: logs, previews, code.
pub fn inset(_theme: &Theme) -> container::Style {
    surface(
        TOKENS.palette.sunken,
        TOKENS.palette.border,
        radius::CONTROL,
    )
}

/// A hairline-bordered box without fill: module lists, the sidebar status.
pub fn outline(_theme: &Theme) -> container::Style {
    surface(Color::TRANSPARENT, TOKENS.palette.border, radius::CONTROL)
}

/// A pill-shaped outline holding a segmented control.
pub fn segmented(_theme: &Theme) -> container::Style {
    surface(
        Color::TRANSPARENT,
        TOKENS.palette.border_strong,
        radius::PILL,
    )
}

/// Delayed tooltip bubble for icon-only actions.
pub fn tooltip(_theme: &Theme) -> container::Style {
    let palette = &TOKENS.palette;
    container::Style {
        background: Some(Background::Color(palette.panel_raised)),
        border: border(palette.border_strong, 1.0, radius::CONTROL),
        text_color: Some(palette.text),
        ..Default::default()
    }
}

pub fn modal(_theme: &Theme) -> container::Style {
    // No drop shadow: dialog cards stay flat at the design radius, and the
    // software fallback looks identical to the GPU path.
    surface(TOKENS.palette.panel, TOKENS.palette.border, radius::MODAL)
}

/// Full-window background for dialog screens. Dialogs replace the shell instead
/// of being stacked over it.
pub fn modal_screen(_theme: &Theme) -> container::Style {
    surface(TOKENS.backdrop, Color::TRANSPARENT, 0.0)
}

pub fn notice_card(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let color = tone_color(tone);
        surface(alpha(color, 0.08), alpha(color, 0.35), radius::NOTICE)
    }
}

pub fn badge(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let (background, text_color) = match tone {
            Tone::Neutral | Tone::Accent => (TOKENS.palette.panel_raised, TOKENS.palette.muted),
            _ => {
                let color = tone_color(tone);
                (alpha(color, 0.14), color)
            }
        };
        container::Style {
            background: Some(Background::Color(background)),
            border: border(Color::TRANSPARENT, 0.0, radius::PILL),
            text_color: Some(text_color),
            ..Default::default()
        }
    }
}

/// A rounded square behind an icon or initial. The icon takes the tone color;
/// the tile stays grey.
pub fn icon_tile(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(TOKENS.palette.panel_raised)),
        border: border(Color::TRANSPARENT, 0.0, radius::TILE),
        text_color: Some(match tone {
            Tone::Neutral | Tone::Accent => TOKENS.palette.text,
            _ => tone_color(tone),
        }),
        ..Default::default()
    }
}

pub fn avatar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TOKENS.palette.panel_raised)),
        border: border(Color::TRANSPARENT, 0.0, radius::PILL),
        text_color: Some(TOKENS.palette.text),
        ..Default::default()
    }
}

pub fn status_dot(tone: Tone) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(tone_color(tone))),
        border: border(Color::TRANSPARENT, 0.0, radius::PILL),
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Controls

fn button_style(
    background: Option<Color>,
    text_color: Color,
    border_color: Color,
) -> button::Style {
    button::Style {
        background: background.map(Background::Color),
        text_color,
        border: border(
            border_color,
            if border_color.a > 0.0 { 1.0 } else { 0.0 },
            radius::PILL,
        ),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// White pill with dark text: one per card or dialog.
pub fn button_primary(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = &TOKENS.palette;
    let background = match status {
        button::Status::Active => palette.accent,
        button::Status::Hovered => palette.accent_hover,
        button::Status::Pressed => palette.accent_pressed,
        button::Status::Disabled => alpha(palette.accent, 0.16),
    };
    let text_color = if matches!(status, button::Status::Disabled) {
        palette.faint
    } else {
        palette.on_accent
    };
    button_style(Some(background), text_color, Color::TRANSPARENT)
}

/// Outlined pill.
pub fn button_secondary(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = &TOKENS.palette;
    match status {
        button::Status::Active => button_style(None, palette.text, palette.border_strong),
        button::Status::Hovered => {
            button_style(Some(TOKENS.hover), palette.text, palette.border_strong)
        }
        button::Status::Pressed => {
            button_style(Some(TOKENS.pressed), palette.text, palette.border_strong)
        }
        button::Status::Disabled => button_style(None, palette.faint, palette.border),
    }
}

/// Text-only row/card selection surface: a rounded rectangle instead of the
/// full button pill, so a hovered table row never turns into a giant capsule.
pub fn button_row(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let palette = &TOKENS.palette;
        let (background, text_color) = if selected {
            (Some(palette.panel_raised), palette.text)
        } else {
            match status {
                button::Status::Hovered => (Some(TOKENS.hover), palette.text),
                button::Status::Pressed => (Some(TOKENS.pressed), palette.text),
                button::Status::Disabled => (None, palette.faint),
                button::Status::Active => (None, palette.muted),
            }
        };

        button::Style {
            background: background.map(Background::Color),
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: Radius::from(radius::CONTROL),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Text-only pill that fills on hover.
pub fn button_ghost(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = &TOKENS.palette;
    match status {
        button::Status::Active => button_style(None, palette.muted, Color::TRANSPARENT),
        button::Status::Hovered => {
            button_style(Some(TOKENS.hover), palette.text, Color::TRANSPARENT)
        }
        button::Status::Pressed => {
            button_style(Some(TOKENS.pressed), palette.text, Color::TRANSPARENT)
        }
        button::Status::Disabled => button_style(None, palette.faint, Color::TRANSPARENT),
    }
}

pub fn button_danger(_theme: &Theme, status: button::Status) -> button::Style {
    let danger = TOKENS.palette.danger;
    match status {
        button::Status::Active => button_style(None, danger, alpha(danger, 0.45)),
        button::Status::Hovered => {
            button_style(Some(alpha(danger, 0.12)), danger, alpha(danger, 0.6))
        }
        button::Status::Pressed => {
            button_style(Some(alpha(danger, 0.2)), danger, alpha(danger, 0.6))
        }
        button::Status::Disabled => button_style(None, alpha(danger, 0.4), alpha(danger, 0.2)),
    }
}

/// A borderless red icon action such as the row's remove button.
pub fn button_danger_ghost(_theme: &Theme, status: button::Status) -> button::Style {
    let danger = TOKENS.palette.danger;
    match status {
        button::Status::Active => button_style(None, alpha(danger, 0.75), Color::TRANSPARENT),
        button::Status::Hovered => {
            button_style(Some(alpha(danger, 0.12)), danger, Color::TRANSPARENT)
        }
        button::Status::Pressed => {
            button_style(Some(alpha(danger, 0.2)), danger, Color::TRANSPARENT)
        }
        button::Status::Disabled => button_style(None, alpha(danger, 0.35), Color::TRANSPARENT),
    }
}

/// The row's favorite toggle: gold when pinned, faint otherwise.
pub fn button_favorite(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let palette = &TOKENS.palette;
        let mut style = button_ghost(theme, status);
        style.text_color = if active {
            palette.warning
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => palette.text,
                _ => palette.faint,
            }
        };
        style
    }
}

/// Round grey button holding an icon (dialog close).
pub fn button_round(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = &TOKENS.palette;
    let background = match status {
        button::Status::Hovered => palette.border_strong,
        button::Status::Pressed => palette.border,
        _ => palette.panel_raised,
    };
    button_style(Some(background), palette.text, Color::TRANSPARENT)
}

/// One option of a segmented control.
pub fn segment(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if selected {
            button_primary(theme, button::Status::Active)
        } else {
            button_ghost(theme, status)
        }
    }
}

pub fn nav_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let palette = &TOKENS.palette;
        let (background, text_color) = match status {
            _ if active => (Some(palette.panel_raised), palette.text),
            button::Status::Hovered => (Some(TOKENS.hover), palette.text),
            button::Status::Pressed => (Some(TOKENS.pressed), palette.text),
            button::Status::Disabled => (None, palette.faint),
            button::Status::Active => (None, palette.muted),
        };

        button::Style {
            background: background.map(Background::Color),
            text_color,
            border: border(Color::TRANSPARENT, 0.0, radius::NAV),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

fn input_style(
    status: widget::text_input::Status,
    background: Color,
    rest: Color,
    corner: f32,
) -> widget::text_input::Style {
    let palette = &TOKENS.palette;
    let border_color = match status {
        widget::text_input::Status::Active => rest,
        widget::text_input::Status::Hovered => Color::from_rgb8(0x55, 0x5a, 0x61),
        widget::text_input::Status::Focused { .. } => palette.muted,
        widget::text_input::Status::Disabled => palette.border,
    };

    widget::text_input::Style {
        background: Background::Color(background),
        border: border(border_color, 1.0, corner),
        placeholder: palette.faint,
        value: if matches!(status, widget::text_input::Status::Disabled) {
            palette.faint
        } else {
            palette.text
        },
        selection: TOKENS.selection,
    }
}

pub fn text_input(_theme: &Theme, status: widget::text_input::Status) -> widget::text_input::Style {
    input_style(
        status,
        TOKENS.palette.sunken,
        TOKENS.palette.border_strong,
        radius::CONTROL,
    )
}

/// Pill-shaped search field on a card surface.
pub fn search_input(
    _theme: &Theme,
    status: widget::text_input::Status,
) -> widget::text_input::Style {
    input_style(
        status,
        TOKENS.palette.panel,
        TOKENS.palette.border,
        radius::PILL,
    )
}

pub fn pick_list(_theme: &Theme, status: widget::pick_list::Status) -> widget::pick_list::Style {
    let palette = &TOKENS.palette;
    // A disabled pick-list dims its text and handle like the disabled input
    // does, and keeps the quiet border instead of a brighter one.
    let (border_color, text_color, handle_color) = match status {
        widget::pick_list::Status::Active => (palette.border_strong, palette.text, palette.muted),
        widget::pick_list::Status::Hovered => (palette.border_hover, palette.text, palette.muted),
        widget::pick_list::Status::Opened { .. } => (palette.muted, palette.text, palette.muted),
        widget::pick_list::Status::Disabled => (palette.border, palette.faint, palette.faint),
    };

    widget::pick_list::Style {
        text_color,
        placeholder_color: palette.faint,
        handle_color,
        background: Background::Color(palette.sunken),
        border: border(border_color, 1.0, radius::CONTROL),
    }
}

pub fn menu(_theme: &Theme) -> overlay::menu::Style {
    let palette = &TOKENS.palette;
    overlay::menu::Style {
        background: Background::Color(palette.panel_raised),
        border: border(palette.border_strong, 1.0, radius::CONTROL),
        text_color: palette.text,
        selected_text_color: palette.on_accent,
        selected_background: Background::Color(palette.accent),
        shadow: Shadow::default(),
    }
}

pub fn checkbox(_theme: &Theme, status: widget::checkbox::Status) -> widget::checkbox::Style {
    let palette = &TOKENS.palette;
    let (is_checked, hovered, disabled) = match status {
        widget::checkbox::Status::Active { is_checked } => (is_checked, false, false),
        widget::checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
        widget::checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
    };

    let (background, border_color) = match (is_checked, hovered) {
        (true, false) => (palette.accent, palette.accent),
        (true, true) => (palette.accent_hover, palette.accent_hover),
        (false, false) => (Color::TRANSPARENT, palette.border_strong),
        (false, true) => (TOKENS.hover, palette.muted),
    };

    widget::checkbox::Style {
        background: Background::Color(if disabled {
            alpha(background, 0.4)
        } else {
            background
        }),
        icon_color: palette.on_accent,
        border: border(border_color, 1.0, 5.0),
        text_color: Some(if disabled {
            palette.faint
        } else {
            palette.text
        }),
    }
}

pub fn scrollable(_theme: &Theme, status: widget::scrollable::Status) -> widget::scrollable::Style {
    let palette = &TOKENS.palette;
    let scroller_color = match status {
        widget::scrollable::Status::Dragged { .. } => alpha(palette.muted, 0.5),
        widget::scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        }
        | widget::scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered: true,
            ..
        } => alpha(palette.muted, 0.38),
        _ => alpha(palette.muted, 0.18),
    };

    let rail = widget::scrollable::Rail {
        background: None,
        border: border(Color::TRANSPARENT, 0.0, radius::PILL),
        scroller: widget::scrollable::Scroller {
            background: Background::Color(scroller_color),
            border: border(Color::TRANSPARENT, 0.0, radius::PILL),
        },
    };

    widget::scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: widget::scrollable::AutoScroll {
            background: Background::Color(palette.panel_raised),
            border: border(palette.border_strong, 1.0, radius::PILL),
            shadow: Shadow::default(),
            icon: palette.text,
        },
    }
}

pub fn progress_bar(_theme: &Theme) -> widget::progress_bar::Style {
    widget::progress_bar::Style {
        background: Background::Color(TOKENS.palette.panel_raised),
        bar: Background::Color(TOKENS.palette.accent),
        border: border(Color::TRANSPARENT, 0.0, radius::PILL),
    }
}

pub fn divider(_theme: &Theme) -> rule::Style {
    rule::Style {
        color: TOKENS.palette.border,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

// ---------------------------------------------------------------------------
// Text

/// Default body-text style: inherits the surrounding text color and applies
/// the themed selection tint when selected.
pub fn body_text(_theme: &Theme) -> text::Style {
    text::Style {
        color: None,
        selection: Some(TOKENS.selection),
    }
}

pub fn primary_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.text),
        selection: Some(TOKENS.selection),
    }
}

pub fn muted_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.muted),
        selection: Some(TOKENS.selection),
    }
}

pub fn faint_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.faint),
        selection: Some(TOKENS.selection),
    }
}

pub fn success_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.success),
        selection: Some(TOKENS.selection),
    }
}

pub fn danger_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.danger),
        selection: Some(TOKENS.selection),
    }
}

pub fn warning_text(_theme: &Theme) -> text::Style {
    let palette = &TOKENS.palette;
    text::Style {
        color: Some(palette.warning),
        selection: Some(TOKENS.selection),
    }
}

pub fn tone_text(tone: Tone) -> impl Fn(&Theme) -> text::Style {
    move |_theme| text::Style {
        color: Some(tone_color(tone)),
        selection: Some(TOKENS.selection),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_token_is_text_at_quarter_opacity() {
        assert_eq!(TOKENS.selection, alpha(TOKENS.palette.text, 0.25));
    }

    #[test]
    fn every_text_style_uses_the_selection_token() {
        let theme = app_theme();
        assert_eq!(
            body_text(&theme),
            text::Style {
                color: None,
                selection: Some(TOKENS.selection),
            }
        );
        for style in [
            primary_text(&theme),
            muted_text(&theme),
            faint_text(&theme),
            success_text(&theme),
            danger_text(&theme),
            warning_text(&theme),
            tone_text(Tone::Danger)(&theme),
        ] {
            assert_eq!(style.selection, Some(TOKENS.selection));
        }
        assert_eq!(
            text_input(&theme, widget::text_input::Status::Active).selection,
            TOKENS.selection
        );
    }

    #[test]
    fn row_hover_is_a_rounded_row_not_a_pill() {
        let theme = app_theme();
        let hovered = button_row(false)(&theme, button::Status::Hovered);
        assert_eq!(hovered.border.radius.top_left, radius::CONTROL);
        assert_ne!(hovered.border.radius.top_left, radius::PILL);
        assert_eq!(hovered.border.radius.bottom_right, radius::CONTROL);
        assert_eq!(hovered.border.width, 0.0);
        assert!(hovered.background.is_some());

        let selected = button_row(true)(&theme, button::Status::Active);
        assert!(selected.background.is_some());
        assert_ne!(selected.background, hovered.background);
        let inactive = button_row(false)(&theme, button::Status::Active);
        assert!(inactive.background.is_none());
    }
}
