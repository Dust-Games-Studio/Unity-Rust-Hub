//! Markdown rendering for changelog entries, raw notes, and tool release
//! notes.
//!
//! The parsed items are cached in a bounded, single-threaded cache keyed by
//! the source text. A document that grows (for example while release notes
//! are re-read) reuses the incremental `markdown::Content` parser and only
//! parses the appended suffix. A cache hit only clones an `Rc`, so the view
//! code never re-parses a long raw document on every frame.
//!
//! Rendering goes through the iced markdown widget with a small `Viewer`
//! adapter that applies the app's fonts, design tokens, and link color. Link
//! clicks map to the existing `UiAction::OpenExternalUrl` action. Malformed or
//! empty parse results fall back to the existing plain-text rendering.

use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::Arc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::text as core_text;
use iced::advanced::widget::{self, tree, Tree};
use iced::advanced::Shell;
use iced::font::Weight;
use iced::widget::markdown as iced_markdown;
use iced::widget::text::{self, Wrapping};
use iced::widget::Widget as _;
use iced::widget::{column, container, markdown, rich_text, rule, scrollable};
use iced::{Element, Event, Fill, Font, Length, Pixels, Rectangle, Size, Theme, Vector};
use unity_hub_model::UiAction;

use crate::fonts;
use crate::theme;
use crate::tokens::{font, TOKENS};
use crate::ui::text as ui_text;

/// Which app text color applies to the rendered markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownTone {
    Primary,
    Muted,
}

/// Visual settings for one markdown block. Sizes are unscaled design tokens;
/// rendering scales them through the persisted text-size setting.
#[derive(Clone, Copy, Debug)]
pub struct MarkdownStyle {
    size: f32,
    line_height: f32,
    tone: MarkdownTone,
    medium: bool,
    mono_fallback: bool,
    wrap_anywhere: bool,
}

impl MarkdownStyle {
    pub fn new(size: f32, line_height: f32, tone: MarkdownTone) -> Self {
        Self {
            size,
            line_height,
            tone,
            medium: false,
            mono_fallback: false,
            wrap_anywhere: false,
        }
    }

    /// Use the app's medium font weight, matching emphasized inline labels.
    pub fn medium(mut self) -> Self {
        self.medium = true;
        self
    }

    /// Render the plain-text fallback with the old monospace raw-note style.
    pub fn mono_fallback(mut self) -> Self {
        self.mono_fallback = true;
        self
    }

    /// Wrap long unspaced tokens in the plain-text fallback.
    pub fn wrap_anywhere(mut self) -> Self {
        self.wrap_anywhere = true;
        self
    }
}

/// Renders markdown through the iced markdown widget, falling back to plain
/// text when the source is empty or cannot produce visible items.
pub fn view<'a>(source: &'a str, style: MarkdownStyle) -> Element<'a, UiAction> {
    let Some(items) = renderable_items(source) else {
        return plain(source, style);
    };

    let widget = MarkdownWidget {
        items,
        settings: settings(style),
        theme: theme::app_theme(),
    };

    container(widget)
        .width(Fill)
        .style(move |_theme| container::Style {
            text_color: Some(match style.tone {
                MarkdownTone::Primary => TOKENS.palette.text,
                MarkdownTone::Muted => TOKENS.palette.muted,
            }),
            ..container::Style::default()
        })
        .boxed()
}

/// The existing plain-text rendering, kept as the fallback for missing or
/// malformed markdown.
fn plain<'a>(source: &'a str, style: MarkdownStyle) -> Element<'a, UiAction> {
    let mut label = ui_text(source)
        .size(style.size)
        .line_height(style.line_height)
        .width(Fill);

    if style.mono_fallback {
        label = label.font(fonts::mono());
    } else if style.medium {
        label = label.font(fonts::medium());
    }

    if style.wrap_anywhere {
        label = label.wrapping(Wrapping::WordOrGlyph);
    }

    match style.tone {
        MarkdownTone::Primary => label.style(theme::primary_text),
        MarkdownTone::Muted => label.style(theme::muted_text),
    }
    .boxed()
}

fn settings(style: MarkdownStyle) -> iced_markdown::Settings {
    let size = ui_size(style.size);
    let mut settings = iced_markdown::Settings::with_text_size(size);
    settings.font = if style.medium {
        fonts::medium()
    } else {
        fonts::regular()
    };
    settings.inline_code_font = fonts::mono();
    settings.code_block_font = fonts::mono();
    settings.inline_code_size = Pixels(ui_size(font::MONO));
    settings.code_block_size = Pixels(ui_size(font::MONO));
    settings.line_height = style.line_height.into();
    settings.spacing = Pixels(ui_size(8.0));
    settings
}

fn ui_size(size: f32) -> f32 {
    crate::ui::font_size(size)
}

fn text_style() -> impl Fn(&Theme) -> text::Style + 'static {
    |_theme| text::Style {
        color: None,
        selection: Some(TOKENS.selection),
    }
}

/// Recolors links with the app's info token and underlines them, reusing the
/// markdown widget's cached span styling when the paragraph has no links.
fn styled_spans(
    content: &iced_markdown::Text,
    settings: iced_markdown::Settings,
    theme: &Theme,
    highlighter: &dyn core_text::Highlighter<iced::Code, Theme>,
) -> Arc<[text::Span<'static, markdown::Uri>]> {
    let spans = content.spans(settings, theme, highlighter);
    if !spans.iter().any(|span| span.link.is_some()) {
        return spans;
    }

    spans
        .iter()
        .map(|span| {
            let mut span = span.clone();
            if span.link.is_some() {
                span.color = Some(TOKENS.palette.info);
                span.underline = true;
            }
            span
        })
        .collect::<Vec<_>>()
        .into()
}

/// The cache entry for one source document.
struct CachedMarkdown {
    source: String,
    content: iced_markdown::Content,
    items: Rc<Vec<iced_markdown::Item>>,
    used: u64,
}

const MAX_CACHE_ENTRIES: usize = 48;
const MAX_CACHE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Default)]
struct ParseCache {
    entries: Vec<CachedMarkdown>,
    bytes: usize,
    tick: u64,
    #[cfg(test)]
    incremental_reuses: usize,
}

thread_local! {
    static PARSE_CACHE: RefCell<ParseCache> = RefCell::new(ParseCache::default());
}

/// Returns the cached parsed items for `source`, or `None` if parsing failed
/// or would have panicked. A source with text but no renderable item counts as
/// missing so the caller falls back to plain text instead of rendering blank.
fn renderable_items(source: &str) -> Option<Rc<Vec<iced_markdown::Item>>> {
    if source.trim().is_empty() {
        return None;
    }

    let items = cached_parse(source)?;
    (!items.is_empty()).then_some(items)
}

fn cached_parse(source: &str) -> Option<Rc<Vec<iced_markdown::Item>>> {
    PARSE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.tick = cache.tick.wrapping_add(1);
        let tick = cache.tick;

        if let Some(index) = cache
            .entries
            .iter()
            .position(|entry| entry.source == source)
        {
            let entry = &mut cache.entries[index];
            entry.used = tick;
            return Some(Rc::clone(&entry.items));
        }

        // If a cached document is a prefix of this one, reuse the incremental
        // parser and parse only the appended suffix.
        if let Some(index) = cache
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| !entry.source.is_empty() && source.starts_with(&entry.source))
            .max_by_key(|(_, entry)| entry.source.len())
            .map(|(index, _)| index)
        {
            let mut entry = cache.entries.remove(index);
            cache.bytes = cache.bytes.saturating_sub(entry.source.len());

            let parsed = catch_unwind(AssertUnwindSafe(|| {
                let suffix = source[entry.source.len()..].to_owned();
                entry.content.push_str(&suffix);
                entry.source = source.to_owned();
                let items = Rc::new(entry.content.items().to_vec());
                (entry, items)
            }));

            return match parsed {
                Ok((mut entry, items)) => {
                    entry.used = tick;
                    cache.bytes += entry.source.len();
                    cache.entries.push(entry);
                    #[cfg(test)]
                    {
                        cache.incremental_reuses += 1;
                    }
                    cache.evict();
                    Some(items)
                }
                Err(_) => None,
            };
        }

        let parsed = catch_unwind(AssertUnwindSafe(|| {
            let content = iced_markdown::Content::parse(source);
            let items = Rc::new(content.items().to_vec());
            (source.to_owned(), content, items)
        }));

        match parsed {
            Ok((source, content, items)) => {
                cache.bytes += source.len();
                cache.entries.push(CachedMarkdown {
                    source,
                    content,
                    items: Rc::clone(&items),
                    used: tick,
                });
                cache.evict();
                Some(items)
            }
            Err(_) => None,
        }
    })
}

impl ParseCache {
    fn evict(&mut self) {
        while self.entries.len() > MAX_CACHE_ENTRIES
            || (self.bytes > MAX_CACHE_BYTES && self.entries.len() > 1)
        {
            let Some((index, _)) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, entry)| entry.used)
            else {
                break;
            };
            let removed = self.entries.remove(index);
            self.bytes = self.bytes.saturating_sub(removed.source.len());
        }
    }
}

/// An owned markdown widget. The inner iced markdown element borrows the
/// parsed items, so the widget is rebuilt around the shared item cache on each
/// widget-tree call instead of leaking or re-parsing.
struct MarkdownWidget {
    items: Rc<Vec<iced_markdown::Item>>,
    settings: iced_markdown::Settings,
    theme: Theme,
}

impl MarkdownWidget {
    fn inner(&self) -> Element<'_, UiAction> {
        let viewer = MarkdownViewer {
            theme: self.theme.clone(),
        };
        iced_markdown::view_with(self.items.as_slice(), self.settings, &viewer).boxed()
    }
}

impl widget::Meta for MarkdownWidget {}

impl iced::advanced::widget::Widget<UiAction, Theme, iced::Renderer> for MarkdownWidget {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn diff(&mut self, tree: &mut Tree) {
        let mut inner = self.inner();
        tree::diff_children(&mut tree.children, std::slice::from_mut(&mut inner));
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        let mut inner = self.inner();
        if tree.children.is_empty() {
            tree.children.push(Tree::new(&inner));
        }
        inner.layout(&mut tree.children[0], renderer, limits);
        tree.size = tree.children[0].size;
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let inner = self.inner();
        let Some(child) = tree.children.first() else {
            return;
        };
        inner.draw(child, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let mut inner = self.inner();
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        inner.operate(child, layout, viewport, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, UiAction>,
        viewport: &Rectangle,
    ) {
        let mut inner = self.inner();
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        inner.update(child, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let inner = self.inner();
        let Some(child) = tree.children.first() else {
            return mouse::Interaction::None;
        };
        inner.mouse_interaction(child, layout, cursor, viewport, renderer)
    }

    // The markdown widget's default viewer composes text, containers, rules,
    // checkboxes, tables, and non-auto-scrolling scrollables; none of those
    // produce overlays here.
    fn overlay<'a>(
        &'a mut self,
        _tree: &'a mut Tree,
        _layout: Layout,
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
        _window: Size,
    ) -> Vec<overlay::Element<'a, UiAction, Theme, iced::Renderer>> {
        Vec::new()
    }
}

struct CodeHighlighter;

static CODE_HIGHLIGHTER: CodeHighlighter = CodeHighlighter;

impl core_text::Highlighter<iced::Code, Theme> for CodeHighlighter {
    fn id(&self) -> &str {
        "unity-rust-hub-code"
    }

    fn highlight(&self, code: iced::Code, theme: &Theme) -> core_text::highlighter::Style {
        code.highlight(theme)
    }
}

/// Applies the design tokens on top of the default markdown viewer while
/// using the app's concrete iced theme, which the widget requires.
struct MarkdownViewer {
    theme: Theme,
}

impl<'a> iced_markdown::Viewer<'a, UiAction, Theme, iced::Renderer> for MarkdownViewer {
    fn theme(&self) -> &Theme {
        &self.theme
    }

    fn highlighter(&self) -> &dyn core_text::Highlighter<iced::Code, Theme> {
        &CODE_HIGHLIGHTER
    }

    fn on_link_click(url: iced_markdown::Uri) -> UiAction {
        UiAction::OpenExternalUrl(url)
    }

    fn image(
        &self,
        settings: iced_markdown::Settings,
        _url: &'a iced_markdown::Uri,
        _title: &'a str,
        alt: &iced_markdown::Text,
    ) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        container(
            rich_text(styled_spans(
                alt,
                settings,
                self.theme(),
                self.highlighter(),
            ))
            .on_link_click(Self::on_link_click)
            .style(text_style()),
        )
        .padding(settings.spacing.0)
        .style(theme::inset)
    }

    fn heading(
        &self,
        settings: iced_markdown::Settings,
        level: &'a iced_markdown::HeadingLevel,
        content: &'a iced_markdown::Text,
    ) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        let size = match level {
            iced_markdown::HeadingLevel::H1 => settings.h1_size,
            iced_markdown::HeadingLevel::H2 => settings.h2_size,
            iced_markdown::HeadingLevel::H3 => settings.h3_size,
            iced_markdown::HeadingLevel::H4 => settings.h4_size,
            iced_markdown::HeadingLevel::H5 => settings.h5_size,
            iced_markdown::HeadingLevel::H6 => settings.h6_size,
        };
        let heading_settings = iced_markdown::Settings {
            font: Font {
                weight: Weight::Bold,
                ..settings.font
            },
            inline_code_font: Font {
                weight: Weight::Bold,
                ..settings.inline_code_font
            },
            inline_code_size: size * (settings.inline_code_size / settings.text_size),
            ..settings
        };
        container(
            rich_text(styled_spans(
                content,
                heading_settings,
                self.theme(),
                self.highlighter(),
            ))
            .on_link_click(Self::on_link_click)
            .size(size)
            .line_height(settings.line_height)
            .selectable(true)
            .style(text_style()),
        )
    }

    fn paragraph(
        &self,
        settings: iced_markdown::Settings,
        content: &iced_markdown::Text,
    ) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        rich_text(styled_spans(
            content,
            settings,
            self.theme(),
            self.highlighter(),
        ))
        .size(settings.text_size)
        .line_height(settings.line_height)
        .on_link_click(Self::on_link_click)
        .selectable(true)
        .style(text_style())
    }

    fn code_block(
        &self,
        settings: iced_markdown::Settings,
        _language: Option<&'a str>,
        _code: &'a str,
        lines: &'a [iced_markdown::Text],
    ) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        let padding = settings.code_block_size / 0.85 * 0.75;
        container(
            scrollable(column(lines.iter().map(|line| {
                rich_text(styled_spans(
                    line,
                    settings,
                    self.theme(),
                    self.highlighter(),
                ))
                .on_link_click(Self::on_link_click)
                .font(settings.code_block_font)
                .size(settings.code_block_size)
                .line_height(settings.line_height)
                .selectable(true)
                .style(text_style())
            })))
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default()
                    .width(padding / 2.0)
                    .scroller_width(padding / 2.0),
            ))
            .spacing(padding)
            .style(theme::scrollable),
        )
        .width(Length::Fill)
        .padding(padding)
        .style(theme::inset)
    }

    fn quote(
        &self,
        settings: iced_markdown::Settings,
        contents: &'a [iced_markdown::Item],
    ) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        container(
            column(
                contents
                    .iter()
                    .map(|item| iced_markdown::item(self, settings, item)),
            )
            .spacing(settings.spacing.0),
        )
        .width(Length::Fill)
        .padding(settings.spacing.0)
        .style(theme::raised)
    }

    fn rule(&self) -> impl iced::Widget<UiAction, Theme, iced::Renderer> + 'a {
        rule::horizontal(2).style(theme::divider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache_entries() -> usize {
        PARSE_CACHE.with(|cache| cache.borrow().entries.len())
    }

    fn incremental_reuses() -> usize {
        PARSE_CACHE.with(|cache| cache.borrow().incremental_reuses)
    }

    #[test]
    fn cached_parse_reuses_items_for_the_same_source() {
        let source = "## Added\n\n- `unity toolchain status` reports every tool.\n";
        let first = renderable_items(source).expect("valid markdown");
        let second = renderable_items(source).expect("cached markdown");
        assert!(Rc::ptr_eq(&first, &second));
    }

    #[test]
    fn growing_source_uses_incremental_parser() {
        let _ = cache_entries();
        let before = incremental_reuses();
        let first = "# Notes\n\n- first\n";
        let second = "# Notes\n\n- first\n- second\n";
        let items = renderable_items(first).expect("first parse");
        assert!(!items.is_empty());
        let items = renderable_items(second).expect("incremental parse");
        assert!(!items.is_empty());
        assert!(
            incremental_reuses() > before,
            "a prefix-extending source should reuse the cached incremental parser"
        );
    }

    #[test]
    fn missing_and_malformed_markdown_fall_back_without_panicking() {
        assert!(renderable_items("").is_none());
        assert!(renderable_items("   \n\t").is_none());
        for source in [
            "[unclosed link](",
            "**unclosed bold",
            "```rust\nfn main() {",
            "> quote without newline",
            "---\ntitle: metadata only\n---",
        ] {
            let _ = renderable_items(source);
            let _ = view(
                source,
                MarkdownStyle::new(font::BODY, 1.5, MarkdownTone::Muted),
            );
        }
        // A reference definition parses to no visible item; the helper must
        // still fall back instead of rendering the non-empty source blank.
        assert!(renderable_items("[docs]: https://docs.unity.com").is_none());
        let _ = view(
            "[docs]: https://docs.unity.com",
            MarkdownStyle::new(font::BODY, 1.5, MarkdownTone::Muted),
        );
        assert!(renderable_items("plain text").is_some());
    }

    #[test]
    fn cache_stays_bounded() {
        for index in 0..(MAX_CACHE_ENTRIES * 2) {
            let source = format!("paragraph number {index}");
            let _ = renderable_items(&source);
        }
        assert!(cache_entries() <= MAX_CACHE_ENTRIES);
    }
}
