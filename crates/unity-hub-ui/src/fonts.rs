//! Bundled fonts and the system-font family selected in Settings.
//!
//! The files under `assets/fonts/` are Latin/icon subsets produced by
//! `scripts/subset-fonts.sh`. Load [`ALL`] into the iced application. Every
//! regular UI label goes through [`regular`], so one family chosen by the user
//! covers the whole app; the weights below only vary the weight of that family.
//!
//! iced resolves a named [`iced::font::Family`] against the operating system's
//! font database (cosmic-text loads it at startup), which is what lets the
//! setting offer installed PC fonts such as Tahoma.

use std::cell::Cell;

use iced::font::{Family, Weight};
use iced::Font;

/// Shown before the settings file exists and when a saved family is empty.
/// It is the bundled family so the default always has Regular, Medium, and
/// SemiBold weights on every platform.
pub const DEFAULT_FAMILY: &str = "Inter";

// The chosen family is cached for the frame and only changes when the user
// picks another one, so leaking it is bounded: it keeps `family()` returning a
// `&'static str` without allocating on every frame. It does not avoid interning
// `Family::name`; iced interns that name in its own global cache on every
// `regular()` call.
thread_local! {
    static FAMILY: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// The resolved regular font for the current family. Building it calls
    /// `Family::name`, which takes iced's global interning lock; caching the
    /// `Font` keeps that off the per-widget hot path.
    static REGULAR_FONT: Cell<Option<Font>> = const { Cell::new(None) };
}

/// Selects the family used by every piece of regular UI text this frame.
pub fn set_family(name: &str) {
    let name = name.trim();
    let name = if name.is_empty() {
        DEFAULT_FAMILY
    } else {
        name
    };

    FAMILY.with(|family| {
        let changed = family
            .get()
            .is_none_or(|current| !current.eq_ignore_ascii_case(name));

        if changed {
            family.set(Some(Box::leak(name.to_string().into_boxed_str())));
            REGULAR_FONT.with(|font| font.set(None));
        }
    });
}

pub fn family() -> &'static str {
    FAMILY
        .with(Cell::get)
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_FAMILY)
}

/// The app font, used for every regular label.
pub fn regular() -> Font {
    REGULAR_FONT.with(|slot| {
        if let Some(font) = slot.get() {
            return font;
        }
        let font = Font::with_family(Family::name(family()));
        slot.set(Some(font));
        font
    })
}

/// Slightly heavier text: buttons, captions, badges.
pub fn medium() -> Font {
    Font {
        weight: Weight::Medium,
        ..regular()
    }
}

/// Titles and other emphasized text.
pub fn semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..regular()
    }
}

/// Paths, versions, and commands now share the common family as well.
pub fn mono() -> Font {
    regular()
}

/// The bundled fallback family. iced uses it until the first frame sets the
/// user's family, and it stays registered for systems without the chosen font.
pub const SANS: Font = Font::new("Inter");
pub const ICONS: Font = Font::new("lucide");

pub const ALL: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/lucide.ttf"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_font_follows_family_changes() {
        set_family("Inter");
        let inter = regular();
        assert_eq!(inter.family, Family::Name("Inter"));
        assert_eq!(regular(), inter);

        set_family("Tahoma");
        assert_eq!(regular().family, Family::Name("Tahoma"));

        set_family(DEFAULT_FAMILY);
    }
}
