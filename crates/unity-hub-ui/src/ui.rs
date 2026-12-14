use std::cell::Cell;

use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::{tree, Operation, Tree, Widget};
use iced::advanced::Shell;
use iced::widget::text::{self, IntoFragment};
use iced::widget::Text;
use iced::{Element, Event, Font, Length, Pixels, Rectangle, Size, Theme, Vector};

use crate::fonts;
use crate::theme;

thread_local! {
    static TEXT_SCALE: Cell<f32> = const { Cell::new(1.0) };
}

pub fn set_scale(scale: f32) {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    TEXT_SCALE.with(|current| current.set(scale));
}

pub fn scale() -> f32 {
    TEXT_SCALE.with(Cell::get)
}

pub fn scaled_pixels(base: f32) -> f32 {
    base * scale()
}

/// Scales a widget text size (for `pick_list`, `checkbox`, ...) by the current
/// text-size preference.
pub fn font_size(base: f32) -> f32 {
    scaled_pixels(base)
}

/// A `text` widget whose explicit size is multiplied by the current text scale.
///
/// The app sets the scale before building the view, so every existing
/// `text(...).size(...)` call follows the persisted text-size setting.
pub fn text<'a>(content: impl IntoFragment<'a>) -> ScaledText<'a> {
    // Body text inherits its color from the surrounding container and is
    // selectable by default; iced 0.15 added the selection model that 0.14
    // did not have.
    ScaledText::new(
        Text::new(content)
            .font(fonts::regular())
            .style(theme::body_text),
    )
    .selectable(true)
}

pub struct ScaledText<'a> {
    inner: Text<'a>,
    /// Mirrors the inner widget's flag so the default selection contract is
    /// testable without a renderer.
    #[cfg(test)]
    selectable: bool,
}

impl<'a> ScaledText<'a> {
    fn new(inner: Text<'a>) -> Self {
        Self {
            inner,
            #[cfg(test)]
            selectable: false,
        }
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        let size = size.into().0;
        self.inner = self.inner.size(Pixels(scaled_pixels(size)));
        self
    }

    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.inner = self.inner.line_height(line_height);
        self
    }

    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.inner = self.inner.font(font);
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    pub fn shaping(mut self, shaping: text::Shaping) -> Self {
        self.inner = self.inner.shaping(shaping);
        self
    }

    pub fn wrapping(mut self, wrapping: text::Wrapping) -> Self {
        self.inner = self.inner.wrapping(wrapping);
        self
    }

    pub fn style(mut self, style: impl Fn(&Theme) -> text::Style + 'a) -> Self {
        self.inner = self.inner.style(style);
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.inner = self.inner.selectable(selectable);
        #[cfg(test)]
        {
            self.selectable = selectable;
        }
        self
    }
}

impl iced::advanced::widget::Meta for ScaledText<'_> {}

// The app has one theme, so the wrapper forwards to a concrete `iced::Theme`
// text widget. Every call is fully qualified: `Text` also has `size(Pixels)`
// and `state` builders, and an inherent method wins over the widget one.
impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for ScaledText<'a>
where
    Renderer: iced::advanced::text::Renderer,
{
    fn size(&self) -> Size<Length> {
        Widget::<Message, Theme, Renderer>::size(&self.inner)
    }

    fn tag(&self) -> tree::Tag {
        Widget::<Message, Theme, Renderer>::tag(&self.inner)
    }

    fn state(&self) -> tree::State {
        Widget::<Message, Theme, Renderer>::state(&self.inner)
    }

    fn diff(&mut self, tree: &mut Tree) {
        Widget::<Message, Theme, Renderer>::diff(&mut self.inner, tree);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        Widget::<Message, Theme, Renderer>::layout(&mut self.inner, tree, renderer, limits);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: layout::Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        Widget::<Message, Theme, Renderer>::draw(
            &self.inner,
            tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: layout::Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        Widget::<Message, Theme, Renderer>::operate(
            &mut self.inner,
            tree,
            layout,
            viewport,
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: layout::Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        Widget::<Message, Theme, Renderer>::update(
            &mut self.inner,
            tree,
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: layout::Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        Widget::<Message, Theme, Renderer>::mouse_interaction(
            &self.inner,
            tree,
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: layout::Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        Widget::<Message, Theme, Renderer>::overlay(
            &mut self.inner,
            tree,
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

impl<'a, Message> From<ScaledText<'a>> for Element<'a, Message> {
    fn from(value: ScaledText<'a>) -> Self {
        // Box the wrapper itself, not the text it holds: the `Widget` impl
        // above is what carries the scale, the style and the selection state.
        value._boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_pixels_by_the_current_text_scale() {
        set_scale(1.25);
        assert!((scaled_pixels(12.0) - 15.0).abs() < f32::EPSILON);
        set_scale(1.0);
    }

    #[test]
    fn ignores_invalid_scales() {
        set_scale(f32::NAN);
        assert_eq!(scale(), 1.0);
        set_scale(0.0);
        assert_eq!(scale(), 1.0);
        set_scale(1.0);
    }

    #[test]
    fn body_text_is_selectable_and_uses_the_selection_token() {
        assert!(text("hello").selectable);
        assert!(!text("hello").selectable(false).selectable);
        assert!(!crate::icons::icon(crate::icons::COPY, 12.0).selectable);

        let theme = crate::theme::app_theme();
        let style = crate::theme::body_text(&theme);
        assert_eq!(style.color, None);
        assert_eq!(style.selection, Some(crate::tokens::TOKENS.selection));
    }
}
