use std::time::Duration;

use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::Widget as _;
use iced::widget::{
    column, container, row, rule, space, tooltip, Button, Checkbox, Column, Scrollable, TextInput,
};
use iced::{Center, Element, Fill, Length, Padding};

use unity_hub_model::{Tone, UiAction, UiError};

use crate::fonts;
use crate::icons::{self, icon};
use crate::theme;
use crate::tokens::{font, spacing};
use crate::ui::{self, text};

/// Padding for buttons inside list rows and toolbars (about 36 px tall).
pub const COMPACT: [f32; 2] = [8.0, 14.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// White pill. Use one per card or dialog.
    Primary,
    /// Outlined pill.
    Secondary,
    /// Text-only pill.
    Ghost,
    Danger,
    /// Round grey icon button used by dialog chrome.
    Round,
}

impl ButtonKind {
    fn style(
        self,
    ) -> fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
        match self {
            Self::Primary => theme::button_primary,
            Self::Secondary => theme::button_secondary,
            Self::Ghost => theme::button_ghost,
            Self::Danger => theme::button_danger,
            Self::Round => theme::button_round,
        }
    }
}

/// The label is boxed into the button's default `Element` content, so callers
/// keep chaining `.on_press` and `.padding` on the returned widget.
pub fn button<'a>(label: impl IntoFragment<'a>, kind: ButtonKind) -> Button<'a, UiAction> {
    iced::widget::button(text(label).size(font::BUTTON).font(fonts::medium()).boxed())
        .padding([11.0, 18.0])
        .style(kind.style())
}

pub fn icon_button<'a>(
    glyph: char,
    label: impl IntoFragment<'a>,
    kind: ButtonKind,
) -> Button<'a, UiAction> {
    iced::widget::button(
        row![
            icon(glyph, font::ICON_SMALL),
            text(label).size(font::BUTTON).font(fonts::medium()),
        ]
        .spacing(8)
        .align_y(Center)
        .boxed(),
    )
    .padding([11.0, 18.0])
    .style(kind.style())
}

/// A square button holding only an icon. Callers may override the padding for
/// tighter rows and pass it to [`action_tooltip`] with its accessible label.
pub fn icon_only<'a>(glyph: char, kind: ButtonKind) -> Button<'a, UiAction> {
    iced::widget::button(icon(glyph, font::ICON_SMALL).boxed())
        .padding([8.0, 9.0])
        .style(kind.style())
}

/// Delay before an icon-only action's tooltip appears.
pub const TOOLTIP_DELAY: Duration = Duration::from_millis(400);

/// Gives an icon-only action its press handler and accessible label.
///
/// An enabled action is wrapped in a delayed, token-styled tooltip. A disabled
/// action has no `action`, so it is returned unwrapped and never shows one.
/// The tooltip is an overlay and does not affect layout.
pub fn action_tooltip<'a>(
    button: Button<'a, UiAction>,
    label: impl IntoFragment<'a>,
    action: Option<UiAction>,
) -> Element<'a, UiAction> {
    match action {
        Some(action) => tooltip(
            button.on_press(action),
            container(
                text(label)
                    .size(font::SMALL)
                    .font(fonts::regular())
                    .selectable(false),
            )
            .padding([spacing::XS, spacing::SMALL])
            .style(theme::tooltip),
        )
        .delay(TOOLTIP_DELAY)
        .gap(spacing::XS)
        .boxed(),
        None => button.boxed(),
    }
}

/// A row of pills where the selected option is filled.
pub fn segmented<'a>(options: Vec<(String, bool, UiAction)>) -> Element<'a, UiAction> {
    container(
        row(options
            .into_iter()
            .map(|(label, selected, action)| {
                iced::widget::button(text(label).size(font::SMALL).font(fonts::medium()))
                    .padding([7.0, 14.0])
                    .style(theme::segment(selected))
                    .on_press(action)
                    .boxed()
            })
            .collect::<Vec<_>>())
        .spacing(2)
        .wrap()
        .vertical_spacing(spacing::XS),
    )
    .padding(4)
    .style(theme::segmented)
    .boxed()
}

pub fn text_input<'a>(placeholder: &'a str, value: &'a str) -> TextInput<'a, UiAction> {
    iced::widget::text_input(placeholder, value)
        .padding([11.0, 14.0])
        .size(ui::font_size(font::BODY_LARGE))
        .font(fonts::regular())
        .style(theme::text_input)
}

/// A pill-shaped search field with a leading glyph.
///
/// iced 0.15 removed the text-input icon API, so the glyph is composed beside
/// the input rather than painted inside it. The helper takes `on_input`
/// because the composed row is an `Element` and cannot be chained further.
pub fn search_input<'a>(
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> UiAction + 'a,
) -> Element<'a, UiAction> {
    row![
        icon(icons::SEARCH, font::ICON_SMALL).style(theme::faint_text),
        iced::widget::text_input(placeholder, value)
            .on_input(on_input)
            .padding([12.0, 18.0])
            .size(ui::font_size(font::BODY_LARGE))
            .font(fonts::regular())
            .style(theme::search_input)
            .width(Fill),
    ]
    .spacing(8)
    .align_y(Center)
    .width(Fill)
    .boxed()
}

pub fn checkbox<'a>(
    label: impl Into<String>,
    checked: bool,
    on_toggle: impl Fn(bool) -> UiAction + 'a,
) -> Checkbox<'a, UiAction> {
    iced::widget::checkbox(checked)
        .label(label.into())
        .on_toggle(on_toggle)
        .size(16)
        .spacing(12)
        .text_size(ui::font_size(font::BODY))
        .font(fonts::regular())
        .style(theme::checkbox)
}

/// Width of the thumb drawn by [`scroll`] and [`scroll_horizontal`].
pub const SCROLLBAR_WIDTH: f32 = 6.0;
/// Blank space iced keeps between the scroll edge and the scrollbar thumb.
pub const SCROLLBAR_MARGIN: f32 = 2.0;
/// The lane the vertical scrollbar paints over, measured from the scroll edge.
/// iced draws scrollbars on top of the content instead of reserving layout
/// space, so edge-to-edge content must keep clear of it (see the rail).
pub const SCROLLBAR_LANE: f32 = 2.0 * SCROLLBAR_MARGIN + SCROLLBAR_WIDTH;
/// Right padding that keeps edge-to-edge content out of the scrollbar lane.
pub const SCROLL_GUTTER: f32 = SCROLLBAR_LANE + spacing::XS;

/// A vertically scrolling viewport. iced paints the scrollbar over the
/// scroll's right edge instead of reserving layout space, so the content is
/// inset by [`SCROLL_GUTTER`] and the thumb never sits on top of it.
pub fn scroll<'a>(content: impl Into<Element<'a, UiAction>>) -> Scrollable<'a, UiAction> {
    iced::widget::scrollable(
        container(content.into())
            .padding(Padding {
                top: 0.0,
                right: SCROLL_GUTTER,
                bottom: 0.0,
                left: 0.0,
            })
            .boxed(),
    )
    .direction(iced::widget::scrollable::Direction::Vertical(
        iced::widget::scrollable::Scrollbar::new()
            .width(SCROLLBAR_WIDTH)
            .scroller_width(SCROLLBAR_WIDTH)
            .margin(SCROLLBAR_MARGIN),
    ))
    .style(theme::scrollable)
}

/// A horizontally scrolling viewport for tables that cannot fit their columns.
pub fn scroll_horizontal<'a>(
    content: impl Into<Element<'a, UiAction>>,
) -> Scrollable<'a, UiAction> {
    iced::widget::scrollable(content.into())
        .direction(iced::widget::scrollable::Direction::Horizontal(
            iced::widget::scrollable::Scrollbar::new()
                .width(SCROLLBAR_WIDTH)
                .scroller_width(SCROLLBAR_WIDTH)
                .margin(SCROLLBAR_MARGIN),
        ))
        .width(Fill)
        .style(theme::scrollable)
}

/// Large page title with a subtitle and optional actions on the right.
pub fn page_header<'a>(
    title: impl IntoFragment<'a>,
    subtitle: impl IntoFragment<'a>,
    actions: Option<Element<'a, UiAction>>,
) -> Element<'a, UiAction> {
    let heading = column![
        text(title)
            .size(font::PAGE_TITLE)
            .font(fonts::semibold())
            .style(theme::primary_text),
        text(subtitle)
            .size(font::BODY_LARGE)
            .style(theme::muted_text),
    ]
    .spacing(6)
    .width(Fill);

    match actions {
        Some(actions) => row![heading, actions]
            .spacing(16)
            .align_y(iced::Alignment::End)
            .boxed(),
        None => heading.boxed(),
    }
}

pub fn refresh_button<'a>() -> Element<'a, UiAction> {
    action_tooltip(
        icon_button(icons::REFRESH, "Refresh", ButtonKind::Secondary),
        "Refresh",
        Some(UiAction::Refresh),
    )
}

pub fn card_title<'a>(title: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    text(title)
        .size(font::CARD_TITLE)
        .font(fonts::semibold())
        .style(theme::primary_text)
        .boxed()
}

pub fn card<'a>(title: &'a str, body: Element<'a, UiAction>) -> Element<'a, UiAction> {
    surface(
        column![card_title(title), body]
            .spacing(spacing::CARD_GAP)
            .width(Fill)
            .boxed(),
    )
}

/// A card whose title row carries something on the right (a count, a hint).
pub fn card_with<'a>(
    title: &'a str,
    trailing: Element<'a, UiAction>,
    body: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    surface(
        column![
            row![container(card_title(title)).width(Fill), trailing].align_y(Center),
            body
        ]
        .spacing(spacing::CARD_GAP)
        .width(Fill)
        .boxed(),
    )
}

/// A card surface without a title.
pub fn surface<'a>(content: impl Into<Element<'a, UiAction>>) -> Element<'a, UiAction> {
    container(content.into())
        .padding(spacing::CARD)
        .width(Fill)
        .style(theme::card)
        .boxed()
}

/// Big numbers over uppercase captions, separated by hairlines.
pub fn stat_strip<'a>(stats: Vec<(String, String, Option<Tone>)>) -> Element<'a, UiAction> {
    let mut cells = row![];
    for (index, (value, label, tone)) in stats.into_iter().enumerate() {
        if index > 0 {
            // A Fill-height rule stretches to the tallest cell.
            cells = cells.push(rule::vertical(1).style(theme::divider).boxed());
        }
        let mut value = text(value)
            .size(font::STAT)
            .font(fonts::semibold())
            .style(theme::primary_text);
        if let Some(tone) = tone {
            value = value.style(theme::tone_text(tone));
        }
        cells = cells.push(
            container(column![value, caption(label)].spacing(6))
                .padding([20.0, 22.0])
                .width(Fill)
                .boxed(),
        );
    }

    container(cells).width(Fill).style(theme::card).boxed()
}

pub fn divider<'a>() -> Element<'a, UiAction> {
    rule::horizontal(1).style(theme::divider).boxed()
}

/// Stacks `items` with hairlines between them.
pub fn divided<'a>(items: Vec<Element<'a, UiAction>>) -> Column<Element<'a, UiAction>> {
    let mut list = column![];
    for (index, item) in items.into_iter().enumerate() {
        if index > 0 {
            list = list.push(divider());
        }
        list = list.push(item);
    }
    list.width(Fill)
}

/// A list row with the standard vertical rhythm.
pub fn list_row<'a>(content: impl Into<Element<'a, UiAction>>) -> Element<'a, UiAction> {
    container(content.into())
        .padding([spacing::ROW, 0.0])
        .width(Fill)
        .boxed()
}

pub fn cell<'a>(
    content: impl Into<Element<'a, UiAction>>,
    width: impl Into<Length>,
) -> Element<'a, UiAction> {
    container(content.into())
        .width(width)
        .align_y(iced::Alignment::Center)
        .clip(true)
        .boxed()
}

/// A titled group of settings-style rows inside one card.
pub fn group<'a>(title: &'a str, rows: Vec<Element<'a, UiAction>>) -> Element<'a, UiAction> {
    column![
        container(caption(title)).padding([0.0, 4.0]),
        container(divided(rows))
            .padding([0.0, 20.0])
            .width(Fill)
            .style(theme::card),
    ]
    .spacing(10)
    .width(Fill)
    .boxed()
}

/// A settings row: a label (and optional hint) on the left, a value or
/// control on the right.
pub fn setting_row<'a>(
    label: &'a str,
    hint_text: Option<&'a str>,
    trailing: Element<'a, UiAction>,
) -> Element<'a, UiAction> {
    let mut left = column![text(label).size(font::BODY_LARGE)].spacing(2);
    if let Some(hint_text) = hint_text {
        left = left.push(hint(hint_text));
    }

    list_row(
        row![left.width(Fill), trailing]
            .spacing(16)
            .align_y(Center)
            .boxed(),
    )
}

pub fn empty<'a>(title: &'a str, description: &'a str) -> Element<'a, UiAction> {
    container(
        column![
            icon_tile(icons::PACKAGE, Tone::Neutral, 44.0),
            text(title).size(font::BODY_LARGE).font(fonts::medium()),
            text(description).size(font::SMALL).style(theme::muted_text),
        ]
        .spacing(spacing::SMALL + 2.0)
        .align_x(Center),
    )
    .padding(32)
    .width(Fill)
    .center_x(Fill)
    .boxed()
}

/// A grey rounded square holding an icon.
pub fn icon_tile<'a>(glyph: char, tone: Tone, size: f32) -> Element<'a, UiAction> {
    container(icon(glyph, font::ICON_SMALL))
        .width(size)
        .height(size)
        .center(size)
        .style(theme::icon_tile(tone))
        .boxed()
}

/// A grey rounded square holding a letter.
pub fn initial_tile<'a>(title: &str, size: f32) -> Element<'a, UiAction> {
    let initial = title
        .chars()
        .find(|character| character.is_alphanumeric())
        .map(|character| character.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());

    container(
        text(initial)
            .size(font::BODY_LARGE + 1.0)
            .font(fonts::semibold()),
    )
    .width(size)
    .height(size)
    .center(size)
    .style(theme::icon_tile(Tone::Neutral))
    .boxed()
}

/// Uppercase caption: stat labels, table headers, group titles.
pub fn caption<'a>(label: impl Into<String>) -> Element<'a, UiAction> {
    text(label.into().to_uppercase())
        .size(font::CAPTION)
        .font(fonts::medium())
        .style(theme::faint_text)
        .boxed()
}

/// Small faint label above a value or a form control.
pub fn field_label<'a>(label: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    text(label)
        .size(font::SMALL)
        .style(theme::faint_text)
        .boxed()
}

pub fn detail_column<'a>(label: &'a str, value: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    column![
        field_label(label),
        text(value)
            .size(font::BODY_LARGE)
            .style(theme::primary_text),
    ]
    .spacing(3)
    .width(Fill)
    .boxed()
}

/// A detail whose value is a path, command, or identifier.
pub fn detail_mono<'a>(label: &'a str, value: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    column![field_label(label), mono(value)]
        .spacing(3)
        .width(Fill)
        .boxed()
}

pub fn mono<'a>(value: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    text(value)
        .size(font::MONO)
        .font(fonts::mono())
        .style(theme::muted_text)
        .boxed()
}

/// A read-only command block with its exact selectable text and a copy action.
///
/// The text can be selected like any other body text; the Copy button stays as
/// the one-click path for a command the user may need to run elsewhere.
pub fn command_block<'a>(command: &'a str) -> Element<'a, UiAction> {
    container(
        row![
            text(command)
                .size(font::MONO)
                .font(fonts::mono())
                .style(theme::muted_text)
                .wrapping(Wrapping::WordOrGlyph)
                .width(Fill),
            action_tooltip(
                icon_button(icons::COPY, "Copy command", ButtonKind::Ghost).padding(COMPACT),
                "Copy command",
                Some(UiAction::CopyText(command.to_string())),
            ),
        ]
        .spacing(10)
        .align_y(Center)
        .width(Fill),
    )
    .padding([10.0, 12.0])
    .width(Fill)
    .style(theme::inset)
    .boxed()
}

/// Mono text that may break inside a token: CLI codes and ids have no spaces,
/// so word wrapping cannot keep them inside a narrow card.
pub fn mono_wrapping<'a>(value: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    text(value)
        .size(font::MONO)
        .font(fonts::mono())
        .style(theme::muted_text)
        .wrapping(Wrapping::WordOrGlyph)
        .boxed()
}

pub fn badge(label: impl Into<String>, tone: Tone) -> Element<'static, UiAction> {
    container(text(label.into()).size(font::BADGE).font(fonts::medium()))
        .padding([3.0, 10.0])
        .style(theme::badge(tone))
        .boxed()
}

/// A compact count badge with a fixed scaled height so numbers stay optically
/// centered in the pill at every text-size preference.
pub fn count_badge(label: impl Into<String>, tone: Tone) -> Element<'static, UiAction> {
    let height = ui::scaled_pixels(22.0);
    container(
        text(label.into())
            .size(font::BADGE)
            .font(fonts::medium())
            .line_height(1.0),
    )
    .height(height)
    .center_y(height)
    .align_x(iced::alignment::Horizontal::Center)
    .padding([0.0, ui::scaled_pixels(8.0)])
    .style(theme::badge(tone))
    .boxed()
}

pub fn icon_badge(glyph: char, label: impl Into<String>, tone: Tone) -> Element<'static, UiAction> {
    container(
        row![
            icon(glyph, 12.0),
            text(label.into()).size(font::BADGE).font(fonts::medium()),
        ]
        .spacing(5)
        .align_y(Center),
    )
    .padding([3.0, 10.0])
    .style(theme::badge(tone))
    .boxed()
}

pub fn status_dot(tone: Tone) -> Element<'static, UiAction> {
    let size = ui::font_size(8.0);
    container(space())
        .width(size)
        .height(size)
        .style(theme::status_dot(tone))
        .boxed()
}

/// A dot followed by a short colored label ("active", "Editor not installed").
pub fn status_label(label: impl Into<String>, tone: Tone) -> Element<'static, UiAction> {
    row![
        status_dot(tone),
        text(label.into())
            .size(font::SMALL)
            .style(theme::tone_text(tone)),
    ]
    .spacing(6)
    .align_y(Center)
    .boxed()
}

/// A tinted callout with a leading icon.
pub fn notice<'a>(
    tone: Tone,
    glyph: char,
    content: impl Into<Element<'a, UiAction>>,
) -> Element<'a, UiAction> {
    container(
        row![
            icon(glyph, font::ICON).style(theme::tone_text(tone)),
            container(content.into()).width(Fill),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Start),
    )
    .padding([14.0, 16.0])
    .width(Fill)
    .style(theme::notice_card(tone))
    .boxed()
}

/// Inline error message for a failed read: stable code, the CLI's message,
/// optional detail, and the one primary next step when the controller has one.
pub fn error_text(error: &UiError) -> Element<'_, UiAction> {
    let mut body = column![].spacing(6).width(Fill);

    if !error.code.trim().is_empty() {
        body = body.push(
            row![badge(error.code.clone(), Tone::Danger)]
                .spacing(8)
                .boxed(),
        );
    }

    body = body.push(
        text(error.message.as_str())
            .size(font::BODY)
            .style(theme::danger_text)
            .width(Fill)
            .boxed(),
    );

    if let Some(detail) = &error.detail {
        if !detail.trim().is_empty() {
            body = body.push(
                text(detail.trim())
                    .size(font::SMALL)
                    .style(theme::muted_text)
                    .width(Fill)
                    .boxed(),
            );
        }
    }

    if let Some(action) = &error.action {
        let mut row = row![button(action.label.as_str(), ButtonKind::Secondary)
            .on_press(UiAction::RunErrorAction(action.clone()))
            .padding(COMPACT),]
        .spacing(10)
        .align_y(iced::Alignment::Center);

        if let Some(command) = &action.command {
            row = row.push(
                text(command.as_str())
                    .size(font::MONO)
                    .font(fonts::mono())
                    .width(Fill)
                    .boxed(),
            );
        }

        body = body.push(row.boxed());
    }

    row![
        icon(icons::CIRCLE_ALERT, font::ICON_SMALL).style(theme::danger_text),
        body,
    ]
    .spacing(8)
    .align_y(iced::Alignment::Start)
    .boxed()
}

/// Inline "work in progress" status line.
pub fn loading<'a>(label: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    row![
        icon(icons::LOADER, font::ICON_SMALL).style(theme::faint_text),
        text(label).size(font::BODY).style(theme::muted_text),
    ]
    .spacing(8)
    .align_y(Center)
    .boxed()
}

pub fn hint<'a>(label: impl IntoFragment<'a>) -> Element<'a, UiAction> {
    text(label)
        .size(font::SMALL)
        .style(theme::faint_text)
        .boxed()
}

/// The padding a pick list needs to match the inputs.
pub const PICK_LIST_PADDING: [f32; 2] = [10.0, 14.0];

#[cfg(test)]
mod tests {
    use super::*;

    /// iced paints the scrollbar over the scroll area's right edge instead of
    /// reserving a layout lane, so edge-to-edge content (the notification rail
    /// cards) has to keep a gutter clear of it. The gutter must cover the whole
    /// painted lane, margins included, or cards run under the thumb.
    #[test]
    fn scroll_gutter_clears_the_scrollbar_lane() {
        let gutter = SCROLL_GUTTER;
        let lane = 2.0 * SCROLLBAR_MARGIN + SCROLLBAR_WIDTH;

        assert!(gutter > lane);
    }

    #[test]
    fn count_badge_has_scaled_fixed_height() {
        use iced::advanced::Widget as _;
        use iced::Length;

        ui::set_scale(1.0);
        let normal = count_badge("3", Tone::Danger);
        assert!(matches!(
            normal.size().height,
            Length::Fixed(height) if (height - 22.0).abs() < 0.01
        ));

        let two_digits = count_badge("42", Tone::Danger);
        assert!(matches!(two_digits.size().height, Length::Fixed(_)));
        assert!(two_digits.size().width != Length::Shrink);

        ui::set_scale(1.1);
        let scaled = count_badge("3", Tone::Danger);
        let scaled_height = match scaled.size().height {
            Length::Fixed(height) => height,
            other => panic!("expected fixed scaled height, got {other:?}"),
        };
        assert!((scaled_height - 22.0 * 1.1).abs() < 0.01);
        ui::set_scale(1.0);
    }

    #[test]
    fn disabled_icon_action_is_not_wrapped_in_a_tooltip() {
        use iced::advanced::Widget as _;

        let enabled = action_tooltip(
            icon_only(icons::COPY, ButtonKind::Ghost),
            "Copy",
            Some(UiAction::Refresh),
        );
        let disabled = action_tooltip(icon_only(icons::COPY, ButtonKind::Ghost), "Copy", None);
        let plain = icon_only(icons::COPY, ButtonKind::Ghost).boxed();

        // The enabled element is a tooltip widget; the disabled one is the
        // bare button and keeps its tag. The tooltip overlay never changes the
        // content's layout size.
        assert!(TOOLTIP_DELAY > Duration::ZERO);
        assert_ne!(enabled.tag(), disabled.tag());
        assert_eq!(disabled.tag(), plain.tag());
        assert_eq!(enabled.size(), plain.size());
    }
}
