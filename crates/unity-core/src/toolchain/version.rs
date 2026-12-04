//! Tolerant version ordering for the external tools the Toolchain screen
//! inspects.
//!
//! Tags come from three different maintainers, so the parser accepts a leading
//! `v`, two or three numeric components, a prerelease suffix, and build
//! metadata. It is deliberately not a strict semver implementation: an
//! unreadable tag must never make the screen fail.

use std::cmp::Ordering;

/// Compares two tool version strings without failing on an unexpected tag.
///
/// A leading `v` is optional, build metadata after `+` is ignored, up to
/// three numeric components are compared as numbers (missing components are
/// `0`), and a prerelease suffix sorts below the same release. A tag with no
/// numeric prefix has no ordering: two such tags compare equal, and an
/// unreadable tag sorts below a numeric one.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    match (parse(a), parse(b)) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(a), Some(b)) => a.cmp(&b),
    }
}

/// Whether `candidate` is strictly newer than `current`.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    compare_versions(candidate, current) == Ordering::Greater
}

#[derive(Debug)]
struct Parsed {
    numbers: [u64; 3],
    prerelease: Option<String>,
}

impl Ord for Parsed {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numbers
            .cmp(&other.numbers)
            .then_with(|| match (&self.prerelease, &other.prerelease) {
                (None, None) => Ordering::Equal,
                // A release outranks its own prereleases.
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for Parsed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Parsed {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Parsed {}

/// Splits a tag into its numeric components and optional prerelease.
///
/// Parsing stops at the first component that is not a number, so `1.2.x`
/// keeps `[1, 2, 0]` instead of failing. Anything after `+` is build
/// metadata and never affects precedence.
fn parse(version: &str) -> Option<Parsed> {
    let version = version.trim();
    let version = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version);
    let version = version.split('+').next().unwrap_or(version);
    let (release, prerelease) = match version.split_once('-') {
        Some((release, prerelease)) => (release, Some(prerelease)),
        None => (version, None),
    };
    let mut numbers = [0_u64; 3];
    let mut found = false;
    for (index, component) in release.split('.').take(3).enumerate() {
        let Ok(value) = component.parse::<u64>() else {
            break;
        };
        numbers[index] = value;
        found = true;
    }
    found.then(|| Parsed {
        numbers,
        prerelease: prerelease
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::*;

    #[test]
    fn versions_compare_numerically_and_prereleases_sort_low() {
        assert!(is_newer("v1.1.0", "0.8.2"));
        assert!(is_newer("2.106.1", "2.106.0"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
        assert!(is_newer("1.0.0", "1.0.0-rc.1"));
    }

    #[test]
    fn missing_components_and_build_metadata_are_tolerated() {
        assert_eq!(compare_versions("1.0", "1.0.0"), Ordering::Equal);
        assert_eq!(compare_versions("v1.0.0+build.7", "1.0.0"), Ordering::Equal);
        assert_eq!(
            compare_versions("1.0.0-rc.1+build.7", "1.0.0-rc.1"),
            Ordering::Equal
        );
    }

    #[test]
    fn components_compare_as_numbers_not_text() {
        assert!(is_newer("1.10.0", "1.9.0"));
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(!is_newer("1.9.0", "1.10.0"));
    }

    #[test]
    fn prereleases_compare_against_each_other() {
        assert!(is_newer("1.0.0-rc.2", "1.0.0-rc.1"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0-rc.2"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0-rc.1"));
    }

    #[test]
    fn tags_without_a_numeric_prefix_compare_equal() {
        assert_eq!(compare_versions("nightly", "latest"), Ordering::Equal);
        assert!(!is_newer("nightly", "latest"));
        assert!(!is_newer("latest", "nightly"));
    }
}
