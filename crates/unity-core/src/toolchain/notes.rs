//! Release-note parsing for the external toolchain.
//!
//! Two sources describe an update: the Unity CLI's own Markdown changelog and
//! the release bodies published by the companion tools. They share a shape but
//! not a vocabulary, so the parser takes a [`ReleaseStyle`]:
//!
//! - [`ReleaseStyle::Unity`] delegates to [`crate::changelog::parse_changelog`]
//!   and keeps its own removal/rename heuristics unchanged.
//! - [`ReleaseStyle::GitHub`] reads the `##` sections, prose paragraphs and
//!   numbered items that `cli/cli` releases use, ignores fenced command
//!   examples, and flags a breaking change only when the note says so
//!   explicitly. A chore that merely says "remove" is not breaking.

use crate::changelog;

/// The document conventions behind one release body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseStyle {
    /// The Unity CLI changelog, with its own breaking-change heuristics.
    Unity,
    /// A GitHub or YouTrack release body: `##` sections and prose entries.
    GitHub,
}

/// One section of readable release notes.
#[derive(Debug, Clone)]
pub struct NoteSection {
    pub title: String,
    pub entries: Vec<String>,
}

/// One entry the source explicitly calls breaking.
#[derive(Debug, Clone)]
pub struct BreakingNote {
    pub text: String,
    pub reason: String,
    pub section: String,
}

/// The sections and breaking changes of one release body.
#[derive(Debug, Clone, Default)]
pub struct ParsedNotes {
    pub sections: Vec<NoteSection>,
    pub breaking: Vec<BreakingNote>,
}

/// Parses one release body using the conventions of its source.
pub fn parse_notes(style: ReleaseStyle, markdown: &str) -> ParsedNotes {
    match style {
        ReleaseStyle::Unity => parse_unity(markdown),
        ReleaseStyle::GitHub => parse_github(markdown),
    }
}

/// The Unity profile: the existing changelog parser, mapped into the shared
/// note types. Behavior, including its removal and rename wording, is unchanged.
fn parse_unity(markdown: &str) -> ParsedNotes {
    let parsed = changelog::parse_changelog(markdown);
    ParsedNotes {
        sections: parsed
            .sections
            .into_iter()
            .map(|section| NoteSection {
                title: section.title,
                entries: section
                    .entries
                    .into_iter()
                    .map(|entry| entry.text)
                    .collect(),
            })
            .collect(),
        breaking: parsed
            .breaking_changes
            .into_iter()
            .map(|change| BreakingNote {
                text: change.text,
                reason: change.reason,
                section: change.section,
            })
            .collect(),
    }
}

/// The GitHub profile: headings, bullets, numbered items and prose.
///
/// Fenced blocks are skipped whole, because release bodies embed command
/// examples whose `#`, `-` and `1.` lines are not notes. A blank line ends the
/// current entry; consecutive prose lines stay one entry so a wrapped
/// paragraph is not split into fragments.
fn parse_github(markdown: &str) -> ParsedNotes {
    let mut notes = ParsedNotes::default();
    let mut in_fence = false;
    let mut entry: Option<String> = None;

    for raw_line in markdown.lines() {
        let trimmed = raw_line.trim();

        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }

        if trimmed.starts_with('#') {
            flush_entry(&mut notes, &mut entry);
            let title = changelog::clean_inline(trimmed.trim_start_matches('#').trim());
            notes.sections.push(NoteSection {
                title,
                entries: Vec::new(),
            });
            continue;
        }

        if trimmed.is_empty() {
            flush_entry(&mut notes, &mut entry);
            continue;
        }

        if let Some(text) = item_text(trimmed) {
            flush_entry(&mut notes, &mut entry);
            entry = Some(text.to_string());
            continue;
        }

        match entry.as_mut() {
            Some(open) => {
                if !open.is_empty() {
                    open.push(' ');
                }
                open.push_str(trimmed);
            }
            None => entry = Some(trimmed.to_string()),
        }
    }

    flush_entry(&mut notes, &mut entry);
    notes.breaking = github_breaking(&notes.sections);
    notes
}

/// A bullet or numbered-list item, without its marker.
fn item_text(line: &str) -> Option<&str> {
    if let Some(text) = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("+ "))
    {
        return Some(text);
    }
    numbered_text(line)
}

/// A `1.` or `1)` item. The marker must not be followed by another digit, so a
/// line that starts with a version such as `1.0.0` stays prose.
fn numbered_text(line: &str) -> Option<&str> {
    let digits = line.find(|character: char| !character.is_ascii_digit())?;
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    let rest = rest.strip_prefix('.').or_else(|| rest.strip_prefix(')'))?;
    if rest.starts_with(|character: char| character.is_ascii_digit()) {
        return None;
    }
    Some(rest.trim())
}

/// Finishes the open entry, cleaning it and dropping it when nothing readable
/// remains. Entries before the first heading belong to "Release notes".
fn flush_entry(notes: &mut ParsedNotes, entry: &mut Option<String>) {
    let Some(raw) = entry.take() else {
        return;
    };
    let text = changelog::clean_inline(&raw);
    if text.is_empty() {
        return;
    }
    if notes.sections.is_empty() {
        notes.sections.push(NoteSection {
            title: "Release notes".to_string(),
            entries: Vec::new(),
        });
    }
    notes
        .sections
        .last_mut()
        .expect("a section exists")
        .entries
        .push(text);
}

/// The strict GitHub rule: only an explicit `Breaking:` marker or a section
/// whose title contains "breaking" counts. Removal wording alone does not.
fn github_breaking(sections: &[NoteSection]) -> Vec<BreakingNote> {
    let mut breaking = Vec::new();
    for section in sections {
        let section_breaking = section.title.to_ascii_lowercase().contains("breaking");
        for entry in &section.entries {
            let lower = entry.trim_start().to_ascii_lowercase();
            let reason = if lower.starts_with("breaking:") || lower.starts_with("breaking change") {
                Some("explicitly marked breaking")
            } else if section_breaking {
                Some("section marked breaking")
            } else {
                None
            };
            let Some(reason) = reason else {
                continue;
            };
            breaking.push(BreakingNote {
                text: entry.clone(),
                reason: reason.to_string(),
                section: section.title.clone(),
            });
        }
    }
    breaking
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_prose_and_numbered_security_items_become_entries() {
        let notes = parse_notes(ReleaseStyle::GitHub, "## Security\n\nSeven issues were fixed.\n\n1. The check missed C1 controls.\n2. Logging could print controls.\n");
        assert_eq!(notes.sections[0].title, "Security");
        assert!(notes.sections[0]
            .entries
            .iter()
            .any(|e| e.contains("Seven issues")));
        assert!(notes.sections[0]
            .entries
            .iter()
            .any(|e| e.contains("C1 controls")));
    }

    #[test]
    fn fenced_headings_and_bullets_are_ignored() {
        let notes = parse_notes(
            ReleaseStyle::GitHub,
            "## Usage\n\n```\n# Not a heading\n- not an entry\n```\n",
        );
        assert_eq!(notes.sections.len(), 1);
        assert!(notes.sections[0].entries.is_empty());
    }

    #[test]
    fn explicit_breaking_section_is_flagged() {
        let notes = parse_notes(
            ReleaseStyle::GitHub,
            "## Breaking changes\n\n- The auth flag is renamed.\n",
        );
        assert_eq!(notes.breaking.len(), 1);
        assert_eq!(notes.breaking[0].reason, "section marked breaking");
    }

    #[test]
    fn chore_removal_is_not_breaking() {
        let notes = parse_notes(
            ReleaseStyle::GitHub,
            "## What's Changed\n\n- chore: remove the unused .teamcity.yml by @x\n",
        );
        assert!(notes.breaking.is_empty());
    }

    #[test]
    fn unity_profile_keeps_removal_wording() {
        let notes = parse_notes(
            ReleaseStyle::Unity,
            "## Removed\n\n- **Breaking:** `unity close` now exits 11.\n",
        );
        assert_eq!(notes.breaking.len(), 1);
    }

    #[test]
    fn explicit_breaking_entry_marker_is_flagged() {
        let notes = parse_notes(
            ReleaseStyle::GitHub,
            "## What's Changed\n\n- **Breaking:** the flag was renamed.\n",
        );
        assert_eq!(notes.breaking.len(), 1);
        assert_eq!(notes.breaking[0].reason, "explicitly marked breaking");
    }

    #[test]
    fn entries_before_a_heading_use_release_notes() {
        let notes = parse_notes(ReleaseStyle::GitHub, "A loose paragraph.\n");
        assert_eq!(notes.sections.len(), 1);
        assert_eq!(notes.sections[0].title, "Release notes");
        assert_eq!(notes.sections[0].entries, ["A loose paragraph."]);
    }
}
