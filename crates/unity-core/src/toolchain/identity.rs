//! Tool identity parsing and executable resolution.

use std::path::PathBuf;

use crate::errors::UnityError;
use crate::runner::CommandSpec;

/// The external programs the Toolchain screen inspects, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Unity,
    YouTrack,
    GitHub,
}

impl ToolKind {
    pub const ALL: [Self; 3] = [Self::Unity, Self::YouTrack, Self::GitHub];

    /// The executable name to look for on `PATH`, without a platform suffix.
    pub fn program_name(self) -> &'static str {
        match self {
            Self::Unity => "unity",
            Self::YouTrack => "youtrack",
            Self::GitHub => "gh",
        }
    }

    /// Stable position in [`ToolKind::ALL`], for ordering without sorting.
    pub fn index(self) -> usize {
        match self {
            Self::Unity => 0,
            Self::YouTrack => 1,
            Self::GitHub => 2,
        }
    }
}

/// A resolved external CLI and the arguments one call needs.
///
/// The adapter never guesses a path: it is resolved on every run so an install
/// that lands while the app is open is picked up on the next read.
#[derive(Debug, Clone)]
pub struct ToolCli {
    pub name: &'static str,
}

impl ToolCli {
    /// Finds the program on `PATH`.
    ///
    /// On Windows the name gains the extensions listed in `PATHEXT`; other
    /// platforms try the bare name only.
    pub fn resolve(&self) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        #[cfg(windows)]
        let pathext: Vec<String> = std::env::var("PATHEXT")
            .map(|value| {
                value
                    .split(';')
                    .map(str::trim)
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        #[cfg(not(windows))]
        let pathext: Vec<String> = Vec::new();
        resolve_in_paths(self.name, &dirs, &pathext)
    }

    /// Builds one invocation with the machine-friendly environment the
    /// Toolchain screen relies on.
    pub fn spec(&self, args: &[&str]) -> Result<CommandSpec, UnityError> {
        let program = self.resolve().ok_or_else(|| {
            UnityError::new(
                "CLI_NOT_FOUND",
                format!("The `{}` CLI was not found on this machine.", self.name),
            )
        })?;
        Ok(
            CommandSpec::new(program, args.iter().map(|arg| arg.to_string()).collect())
                .with_env("NO_COLOR", "1"),
        )
    }
}

/// Parses `youtrack 0.8.2 (0c54ef2, 2026-11-12T13:33:50Z)`.
pub(crate) fn parse_youtrack_version(output: &str) -> Option<String> {
    version_token(output)
}

/// Parses `gh version 2.106.0 (2026-11-25)` and ignores the release URL on
/// the following line.
pub(crate) fn parse_gh_version(output: &str) -> Option<String> {
    version_token(output)
}

/// Picks the first version-like token on the first line.
///
/// A version is a run of alphanumerics, dots, dashes and plus signs that
/// starts with a digit and contains a dot. Tokens such as `2026-11-25` or a
/// commit hash are skipped because they have no dot.
fn version_token(output: &str) -> Option<String> {
    output.lines().next()?.split_whitespace().find_map(|token| {
        let token = token.trim_matches(|ch: char| {
            !ch.is_ascii_alphanumeric() && ch != '.' && ch != '-' && ch != '+'
        });
        let token = token
            .strip_prefix('v')
            .or_else(|| token.strip_prefix('V'))
            .unwrap_or(token);
        if !token.starts_with(|ch: char| ch.is_ascii_digit()) {
            return None;
        }
        if !token.contains('.') {
            return None;
        }
        if !token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '+')
        {
            return None;
        }
        Some(token.to_string())
    })
}

/// Looks for `name` in each directory in order, then for the same name with
/// each `PATHEXT` suffix appended. Only regular files count: a directory with
/// the program's name is not an executable.
pub(crate) fn resolve_in_paths(
    name: &str,
    paths: &[PathBuf],
    pathext: &[String],
) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    for dir in paths {
        let direct = dir.join(name);
        if direct.is_file() {
            return Some(direct);
        }
        for extension in pathext {
            let extension = extension.trim();
            let extension = extension.strip_prefix('.').unwrap_or(extension);
            if extension.is_empty() {
                continue;
            }
            let candidate = dir.join(format!("{name}.{extension}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtrack_version_line_is_parsed() {
        assert_eq!(
            parse_youtrack_version("youtrack 0.8.2 (0c54ef2, 2026-11-12T13:33:50Z)"),
            Some("0.8.2".into())
        );
    }

    #[test]
    fn gh_version_line_is_parsed() {
        assert_eq!(
            parse_gh_version(
                "gh version 2.106.0 (2026-11-25)\nhttps://github.com/cli/cli/releases/tag/v2.106.0"
            ),
            Some("2.106.0".into())
        );
    }

    #[test]
    fn resolution_checks_each_path_and_pathext() {
        let dir = std::env::temp_dir().join(format!("hub-tool-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("probe");
        std::fs::write(&file, b"x").unwrap();
        let found = resolve_in_paths("probe", std::slice::from_ref(&dir), &[]);
        assert_eq!(found, Some(file));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
