//! GitHub release metadata for the Toolchain screen.
//!
//! One request lists recent releases; the Toolchain screen then shows only the
//! releases between the installed version and the tool's reported latest. This
//! module fetches and selects metadata; parsing the note bodies belongs to the
//! release-note parser.
//!
//! `gh api` is preferred when the GitHub CLI is installed, because it reuses
//! the user's authentication and avoids GitHub's anonymous rate limit. A
//! `curl` call is always kept as the fallback, so a machine without `gh` or
//! with a signed-out `gh` still gets the list.

use std::cmp::Ordering;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

use super::version::{compare_versions, is_newer};
use crate::errors::UnityError;
use crate::runner::{run_raw_spec, svec, CommandSpec, RawOutput};

/// The repository behind the GitHub CLI itself.
pub const CLI_REPO: &str = "cli/cli";

/// The repository behind the YouTrack CLI.
pub const YOUTRACK_REPO: &str = "JetBrains/youtrack-cli";

/// The page size of one release-list request.
const RELEASE_PAGE_SIZE: u32 = 30;

/// Each list command gets the same deadline as the other toolchain probes.
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);

const GITHUB_ACCEPT: &str = "application/vnd.github+json";
const USER_AGENT: &str = "Unity-Rust-Hub";

/// One release as the GitHub API describes it, reduced to what the screen
/// needs.
#[derive(Debug, Clone)]
pub struct ReleaseMeta {
    pub version: String,
    pub tag: String,
    pub url: Option<String>,
    pub published_at: Option<String>,
    pub body: String,
}

/// The releases between the installed version and the latest one.
#[derive(Debug, Clone)]
pub struct ReleaseSelection {
    /// Newest first. Empty when nothing is newer than the installed version.
    pub releases: Vec<ReleaseMeta>,
    /// True when `latest` was not in the list and only the newest release is
    /// offered as a fallback.
    pub latest_only: bool,
}

/// Builds the release-list commands in preference order.
///
/// The `gh` command exists only when a program path was resolved; the `curl`
/// command is always present, so the caller always has a fallback.
pub fn release_list_spec(gh: Option<&Path>, repo: &str, per_page: u32) -> Vec<CommandSpec> {
    let url = releases_url(repo, per_page);
    let mut specs = Vec::with_capacity(2);
    if let Some(program) = gh {
        specs.push(
            CommandSpec::new(
                program.to_path_buf(),
                svec(&["api", &format!("repos/{repo}/releases?per_page={per_page}")]),
            )
            .with_env("NO_COLOR", "1")
            .with_env("GH_PROMPT_DISABLED", "1")
            .with_env("GH_NO_UPDATE_NOTIFIER", "1"),
        );
    }
    specs.push(CommandSpec::new(
        "curl",
        svec(&[
            "-fsSL",
            "--max-time",
            "20",
            "-H",
            &format!("Accept: {GITHUB_ACCEPT}"),
            "-H",
            &format!("User-Agent: {USER_AGENT}"),
            &url,
        ]),
    ));
    specs
}

/// Fetches recent releases, trying each list command until one answers.
///
/// A command that exits nonzero or returns unreadable JSON is only a failure
/// if no later command works; the first error is kept for the report. An empty
/// list is not usable here, because the screen needs at least the newest
/// release to describe an update.
pub fn fetch_releases(gh: Option<&Path>, repo: &str) -> Result<Vec<ReleaseMeta>, UnityError> {
    let mut first_error: Option<UnityError> = None;
    for spec in release_list_spec(gh, repo, RELEASE_PAGE_SIZE) {
        let failure = match run_raw_spec(&spec, FETCH_TIMEOUT) {
            Ok(output) => match parse_release_list(&output.stdout) {
                Ok(releases) if !releases.is_empty() => return Ok(releases),
                Ok(_) => attempt_failed(&spec, &output),
                // A zero exit means the JSON is the answer, so the parse error
                // is the useful one; a nonzero exit is the command's failure.
                Err(error) if output.exit_code == Some(0) => error,
                Err(_) => attempt_failed(&spec, &output),
            },
            Err(error) => error,
        };
        if first_error.is_none() {
            first_error = Some(failure);
        }
    }
    Err(first_error.unwrap_or_else(releases_failed))
}

/// Parses a GitHub release-list response.
///
/// Drafts are ignored because nobody can install them; prereleases are kept so
/// [`select_between`] can decide whether they belong in the range. A row with
/// no tag is not a release the screen can name, so it is skipped too.
pub fn parse_release_list(json: &str) -> Result<Vec<ReleaseMeta>, UnityError> {
    let rows =
        serde_json::from_str::<Vec<ReleaseJson>>(json.trim()).map_err(releases_parse_failed)?;
    Ok(rows
        .into_iter()
        .filter_map(ReleaseJson::into_meta)
        .collect())
}

/// Keeps the releases newer than `current` and not newer than `latest`.
///
/// The result is newest first. When `latest` is not in the list the newest
/// release newer than `current` is offered alone and `latest_only` says the
/// range is incomplete: the caller shows the "only the newest release is
/// shown" note. Both the latest lookup and the range use the tolerant
/// comparator, so `v1.1.0` and `1.1.0` are the same release.
pub fn select_between(
    mut releases: Vec<ReleaseMeta>,
    current: &str,
    latest: &str,
) -> ReleaseSelection {
    releases.sort_by(|a, b| compare_versions(&b.version, &a.version));
    let has_latest = releases
        .iter()
        .any(|release| compare_versions(&release.version, latest) == Ordering::Equal);
    if has_latest {
        ReleaseSelection {
            releases: releases
                .into_iter()
                .filter(|release| {
                    is_newer(&release.version, current) && !is_newer(&release.version, latest)
                })
                .collect(),
            latest_only: false,
        }
    } else {
        ReleaseSelection {
            releases: releases
                .into_iter()
                .find(|release| is_newer(&release.version, current))
                .into_iter()
                .collect(),
            latest_only: true,
        }
    }
}

fn releases_url(repo: &str, per_page: u32) -> String {
    format!("https://api.github.com/repos/{repo}/releases?per_page={per_page}")
}

fn releases_parse_failed(error: serde_json::Error) -> UnityError {
    UnityError::new(
        "UNEXPECTED_OUTPUT",
        "The GitHub releases response returned JSON the app could not read.",
    )
    .with_detail(error.to_string())
}

fn releases_failed() -> UnityError {
    UnityError::new(
        "GITHUB_RELEASES_FAILED",
        "The GitHub releases list could not be read.",
    )
    .with_detail("No release-list command returned a usable list.")
}

/// Describes a command that ran but did not produce a usable list.
///
/// Only the command and its stderr are kept: stdout may be a large JSON body
/// and is never needed to explain the failure.
fn attempt_failed(spec: &CommandSpec, output: &RawOutput) -> UnityError {
    let mut detail = match output.exit_code {
        Some(code) => format!("`{}` exited with code {code}.", spec.display()),
        None => format!(
            "`{}` was stopped before it reported a status.",
            spec.display()
        ),
    };
    let stderr = output.stderr.trim();
    if !stderr.is_empty() {
        detail.push(' ');
        detail.push_str(stderr);
    }
    let mut error = UnityError::new(
        "GITHUB_RELEASES_FAILED",
        "The GitHub releases list could not be read.",
    )
    .with_detail(detail);
    // The tool's exit codes do not follow the Unity CLI table, so they must
    // not decide whether the app offers a retry.
    error.exit_code = output.exit_code;
    error
}

#[derive(Debug, Deserialize)]
struct ReleaseJson {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
}

impl ReleaseJson {
    fn into_meta(self) -> Option<ReleaseMeta> {
        if self.draft {
            return None;
        }
        let tag = self.tag_name.trim();
        if tag.is_empty() {
            return None;
        }
        Some(ReleaseMeta {
            version: tag.strip_prefix('v').unwrap_or(tag).to_string(),
            tag: tag.to_string(),
            url: optional_text(self.html_url),
            published_at: optional_text(self.published_at),
            body: self.body.unwrap_or_default(),
        })
    }
}

fn optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::runner::svec;

    fn release(tag: &str) -> ReleaseMeta {
        ReleaseMeta {
            version: tag.trim_start_matches('v').to_string(),
            tag: tag.to_string(),
            url: None,
            published_at: None,
            body: String::new(),
        }
    }

    #[test]
    fn selection_keeps_every_release_between_installed_and_latest() {
        let releases = vec![
            release("v1.1.0"),
            release("v1.0.0"),
            release("v0.8.2"),
            release("v0.8.1"),
        ];
        let selected = select_between(releases, "0.8.2", "1.1.0");
        assert_eq!(
            selected
                .releases
                .iter()
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            vec!["1.1.0", "1.0.0"]
        );
        assert!(!selected.latest_only);
    }

    #[test]
    fn selection_falls_back_to_the_newest_release_when_latest_is_missing() {
        let releases = vec![
            release("v1.1.0"),
            release("v1.0.0"),
            release("v0.8.2"),
            release("v0.8.1"),
        ];
        let selected = select_between(releases, "0.8.2", "9.9.9");
        assert_eq!(
            selected
                .releases
                .iter()
                .map(|r| r.version.as_str())
                .collect::<Vec<_>>(),
            vec!["1.1.0"]
        );
        assert!(selected.latest_only);
    }

    #[test]
    fn selection_returns_nothing_when_the_installed_version_is_latest() {
        let selected = select_between(vec![release("v1.0.0")], "1.0.0", "1.0.0");
        assert!(selected.releases.is_empty());
        assert!(!selected.latest_only);

        let fallback = select_between(vec![release("v1.0.0")], "1.0.0", "9.9.9");
        assert!(fallback.releases.is_empty());
        assert!(fallback.latest_only);
    }

    #[test]
    fn release_list_spec_prefers_gh_then_curl() {
        let specs = release_list_spec(Some(Path::new("/usr/bin/gh")), "cli/cli", 30);
        assert_eq!(
            specs[0].args,
            svec(&["api", "repos/cli/cli/releases?per_page=30"])
        );
        assert!(specs[1].program.ends_with("curl"));
        assert!(specs[1]
            .args
            .iter()
            .any(|a| a.contains("/repos/cli/cli/releases?per_page=30")));
    }

    #[test]
    fn release_list_spec_without_gh_is_curl_only_and_exact() {
        let specs = release_list_spec(None, "JetBrains/youtrack-cli", 30);
        assert_eq!(specs.len(), 1);
        assert_eq!(
            specs[0].args,
            svec(&[
                "-fsSL",
                "--max-time",
                "20",
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "User-Agent: Unity-Rust-Hub",
                "https://api.github.com/repos/JetBrains/youtrack-cli/releases?per_page=30",
            ])
        );
    }

    #[test]
    fn gh_release_spec_silences_prompts_and_the_update_notifier() {
        let specs = release_list_spec(Some(Path::new("/usr/bin/gh")), "cli/cli", 30);
        for key in ["NO_COLOR", "GH_PROMPT_DISABLED", "GH_NO_UPDATE_NOTIFIER"] {
            assert!(
                specs[0]
                    .env
                    .iter()
                    .any(|(name, value)| name == key && value == "1"),
                "{key} is missing from {}",
                specs[0].display()
            );
        }
    }

    #[test]
    fn parse_release_list_maps_fields_skips_drafts_and_keeps_prereleases() {
        let json = r#"[
            {"tag_name":"v1.1.0","html_url":"https://github.com/cli/cli/releases/tag/v1.1.0","published_at":"2024-01-02T03:04:05Z","body":"notes","draft":false,"prerelease":false},
            {"tag_name":"v1.2.0-rc.1","html_url":null,"published_at":null,"body":null,"draft":false,"prerelease":true},
            {"tag_name":"v1.3.0","draft":true},
            {"tag_name":"","draft":false}
        ]"#;
        let releases = parse_release_list(json).unwrap();
        assert_eq!(releases.len(), 2);
        assert_eq!(releases[0].version, "1.1.0");
        assert_eq!(releases[0].tag, "v1.1.0");
        assert_eq!(
            releases[0].url.as_deref(),
            Some("https://github.com/cli/cli/releases/tag/v1.1.0")
        );
        assert_eq!(
            releases[0].published_at.as_deref(),
            Some("2024-01-02T03:04:05Z")
        );
        assert_eq!(releases[0].body, "notes");
        assert_eq!(releases[1].version, "1.2.0-rc.1");
        assert_eq!(releases[1].url, None);
        assert_eq!(releases[1].published_at, None);
        assert_eq!(releases[1].body, "");
    }

    #[test]
    fn malformed_release_json_is_a_typed_error() {
        let error = parse_release_list(r#"{"message":"Not Found"}"#).unwrap_err();
        assert_eq!(error.code, "UNEXPECTED_OUTPUT");
    }
}
