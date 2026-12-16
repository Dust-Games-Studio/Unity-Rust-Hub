//! The Toolchain facade: one entry point for every tool the screen shows.
//!
//! Unity is read through the CLI adapter ([`UnityCli`]); YouTrack and GitHub
//! through their own CLIs and the GitHub release API. The facade maps each
//! answer onto the shared toolchain types and never invents a value the
//! source did not report: a missing CLI is "not installed", a failed probe
//! is an error field, and an update is only ever described, never started.

use super::gh;
use super::github::{self, ReleaseMeta, ReleaseSelection};
use super::identity::{ToolCli, ToolKind};
use super::notes::{parse_notes, ParsedNotes, ReleaseStyle};
use super::version::{compare_versions, is_newer};
use super::youtrack;
use super::{AuthState, ToolAccount, ToolAuth, ToolIdentity, ToolUpdate, ToolUpdatePlan};
use crate::errors::UnityError;
use crate::models::{AuthStatus, CliStatus, CliUpdateInfo, RawChangelog};
use crate::runner::UnityCli;

/// One release with its readable notes, as the Toolchain screen shows it.
#[derive(Debug, Clone)]
pub struct ToolRelease {
    pub version: String,
    pub tag: String,
    pub url: Option<String>,
    pub published_at: Option<String>,
    /// The raw release body, kept for the detail view.
    pub notes: String,
    /// The same body, parsed into sections and breaking changes.
    pub parsed: ParsedNotes,
}

/// The releases between an installed version and a latest one.
#[derive(Debug, Clone)]
pub struct ToolReleaseSet {
    /// Newest first.
    pub releases: Vec<ToolRelease>,
    /// True when `latest` was not among the fetched releases and only the
    /// newest one is offered as a fallback. Unity is always false: its
    /// changelog command returns exactly the target note, not a fallback.
    pub latest_only: bool,
}

/// Reads every tool the Toolchain screen inspects.
#[derive(Clone)]
pub struct Toolchain {
    unity: UnityCli,
}

impl Toolchain {
    /// Wraps the app's CLI adapter. The facade is cheap to clone and shares
    /// the adapter's override path and advisory sink.
    pub fn new(unity: UnityCli) -> Self {
        Self { unity }
    }

    /// What the machine has installed. Never fails: a missing CLI is
    /// `installed: false`, and a failed version probe lands in
    /// `version_error` without making the tool missing.
    pub fn identity(&self, kind: ToolKind) -> ToolIdentity {
        match kind {
            ToolKind::Unity => unity_identity_from(self.unity.status(), kind),
            ToolKind::YouTrack => self.cli_identity(kind, youtrack::version),
            ToolKind::GitHub => self.cli_identity(kind, gh::version),
        }
    }

    /// The tool's configured accounts, or the fact that there are none.
    pub fn auth(&self, kind: ToolKind) -> Result<ToolAuth, UnityError> {
        match kind {
            ToolKind::Unity => self.unity.auth_status().map(unity_auth_from),
            ToolKind::YouTrack => youtrack::auth(&ToolCli {
                name: kind.program_name(),
            }),
            ToolKind::GitHub => gh::auth(&ToolCli {
                name: kind.program_name(),
            }),
        }
    }

    /// The tool's own answer to "is there a newer release".
    pub fn update(&self, kind: ToolKind) -> Result<ToolUpdate, UnityError> {
        self.update_on(kind, None)
    }

    /// Like [`Self::update`], with an explicit Unity channel (the update-flow
    /// channel selector) when one is given.
    pub fn update_on(
        &self,
        kind: ToolKind,
        channel: Option<&str>,
    ) -> Result<ToolUpdate, UnityError> {
        match kind {
            ToolKind::Unity => {
                let installed = if channel.is_some() {
                    None
                } else {
                    self.identity(ToolKind::Unity).channel
                };
                let channel = unity_update_channel(channel, installed);
                let info = self.unity.self_update_check_on(channel.as_deref())?;
                Ok(unity_update_from(info))
            }
            ToolKind::YouTrack => youtrack::update(&ToolCli {
                name: kind.program_name(),
            }),
            ToolKind::GitHub => self.gh_update(),
        }
    }

    /// The releases between the installed version and the latest one.
    pub fn release_notes(
        &self,
        kind: ToolKind,
        current: &str,
        latest: &str,
        channel: Option<&str>,
    ) -> Result<ToolReleaseSet, UnityError> {
        match kind {
            ToolKind::Unity => self.unity_release_notes(latest, channel),
            ToolKind::YouTrack => self.github_release_notes(github::YOUTRACK_REPO, current, latest),
            ToolKind::GitHub => self.github_release_notes(github::CLI_REPO, current, latest),
        }
    }

    /// How the screen would update the tool. Never fails: a plan whose
    /// command cannot be built as a child process is copy-only, with the
    /// reason in `note`. `current` is unused today and keeps the signature
    /// symmetric with [`Self::release_notes`].
    pub fn update_plan(
        &self,
        kind: ToolKind,
        _current: &str,
        latest: &str,
        channel: Option<&str>,
    ) -> ToolUpdatePlan {
        match kind {
            ToolKind::Unity => self.unity_update_plan(latest, channel),
            ToolKind::YouTrack => self.youtrack_update_plan(),
            ToolKind::GitHub => self.gh_update_plan(),
        }
    }

    /// A companion CLI's identity: resolution decides installation, the
    /// version probe only decides the version fields.
    fn cli_identity(
        &self,
        kind: ToolKind,
        probe: fn(&ToolCli) -> Result<String, UnityError>,
    ) -> ToolIdentity {
        let cli = ToolCli {
            name: kind.program_name(),
        };
        let Some(path) = cli.resolve() else {
            return ToolIdentity {
                kind,
                installed: false,
                path: None,
                version: None,
                channel: None,
                detail: None,
                version_error: None,
                install_path: None,
                platform: None,
                runtime: None,
                build_date: None,
            };
        };
        let mut identity = ToolIdentity {
            kind,
            installed: true,
            path: Some(path.display().to_string()),
            version: None,
            channel: None,
            detail: None,
            version_error: None,
            install_path: None,
            platform: None,
            runtime: None,
            build_date: None,
        };
        // A failed version probe describes an installed tool, not a missing
        // one; the error is kept for the card instead.
        match probe(&cli) {
            Ok(version) => identity.version = Some(version),
            Err(error) => identity.version_error = Some(error),
        }
        identity
    }

    /// The newest `cli/cli` release against the installed `gh`.
    fn gh_update(&self) -> Result<ToolUpdate, UnityError> {
        let cli = ToolCli {
            name: ToolKind::GitHub.program_name(),
        };
        let current = gh::version(&cli)?;
        let releases = github::fetch_releases(cli.resolve().as_deref(), github::CLI_REPO)?;
        let Some(newest) = newest_release(releases) else {
            return Err(UnityError::new(
                "GITHUB_RELEASES_FAILED",
                "The GitHub releases list could not be read.",
            )
            .with_detail("The list came back without a release the app could name."));
        };
        if is_newer(&newest.version, &current) {
            Ok(ToolUpdate::Available {
                current,
                latest: newest.version,
                release_url: newest.url,
            })
        } else {
            Ok(ToolUpdate::UpToDate {
                latest: newest.version,
                release_url: newest.url,
            })
        }
    }

    /// The Unity changelog for the version an update would install.
    fn unity_release_notes(
        &self,
        latest: &str,
        channel: Option<&str>,
    ) -> Result<ToolReleaseSet, UnityError> {
        let raw = self.unity.self_update_changelog(Some(latest), channel)?;
        Ok(unity_release_set(raw, latest))
    }

    /// The GitHub releases between two versions, for `gh` or YouTrack.
    fn github_release_notes(
        &self,
        repo: &str,
        current: &str,
        latest: &str,
    ) -> Result<ToolReleaseSet, UnityError> {
        let gh = ToolCli {
            name: ToolKind::GitHub.program_name(),
        }
        .resolve();
        let releases = github::fetch_releases(gh.as_deref(), repo)?;
        Ok(tool_release_set(github::select_between(
            releases, current, latest,
        )))
    }

    /// `unity self-update --yes`, or the copy-only fallback when the spec
    /// cannot be built (a missing CLI, a rejected version).
    fn unity_update_plan(&self, latest: &str, channel: Option<&str>) -> ToolUpdatePlan {
        match self.unity.self_update_apply_spec(Some(latest), channel) {
            Ok(spec) => ToolUpdatePlan {
                method: "unity self-update".to_string(),
                command: spec.display(),
                spec: Some(spec),
                note: None,
            },
            Err(error) => ToolUpdatePlan {
                method: "unity self-update".to_string(),
                command: format!("unity self-update --yes --target {latest}"),
                spec: None,
                note: Some(error_text(&error)),
            },
        }
    }

    /// `youtrack update --yes --json`, or the copy-only fallback.
    fn youtrack_update_plan(&self) -> ToolUpdatePlan {
        match youtrack::update_spec(&ToolCli {
            name: ToolKind::YouTrack.program_name(),
        }) {
            Ok(spec) => ToolUpdatePlan {
                method: "youtrack update".to_string(),
                command: spec.display(),
                spec: Some(spec),
                note: None,
            },
            Err(error) => ToolUpdatePlan {
                method: "youtrack update".to_string(),
                command: "youtrack update --yes --json".to_string(),
                spec: None,
                note: Some(error_text(&error)),
            },
        }
    }

    /// `gh`'s plan depends on how it was installed; the probes run only
    /// after `gh` itself resolved.
    fn gh_update_plan(&self) -> ToolUpdatePlan {
        let cli = ToolCli {
            name: ToolKind::GitHub.program_name(),
        };
        gh_update_plan_at(cli.resolve())
    }
}

/// Maps `unity status` onto the shared identity.
///
/// The CLI's own status already keeps a resolution failure apart from a
/// version-probe failure: the first is `installed: false` with the error,
/// the second keeps `installed: true` and moves the error here.
fn unity_identity_from(status: CliStatus, kind: ToolKind) -> ToolIdentity {
    let (version, channel, platform, runtime, build_date) = match status.version {
        Some(cli_version) => {
            let platform = match (
                cli_version.platform.trim().is_empty(),
                cli_version.arch.trim().is_empty(),
            ) {
                (true, true) => None,
                (false, true) => Some(cli_version.platform.clone()),
                (true, false) => Some(cli_version.arch.clone()),
                (false, false) => Some(format!("{} {}", cli_version.platform, cli_version.arch)),
            };
            (
                Some(cli_version.version),
                (!cli_version.channel.is_empty()).then_some(cli_version.channel),
                platform,
                cli_version.runtime.filter(|value| !value.trim().is_empty()),
                cli_version
                    .build_date
                    .filter(|value| !value.trim().is_empty()),
            )
        }
        None => (None, None, None, None, None),
    };
    ToolIdentity {
        kind,
        installed: status.installed,
        path: status.path,
        version,
        channel,
        detail: status.path_source,
        version_error: status.error,
        install_path: status.install_path,
        platform,
        runtime,
        build_date,
    }
}

fn unity_update_channel(explicit: Option<&str>, installed: Option<String>) -> Option<String> {
    explicit
        .map(str::trim)
        .filter(|channel| !channel.is_empty())
        .map(str::to_string)
        .or(installed)
}

/// Maps `unity auth status` onto the shared account list.
///
/// The CLI reports one session, so a signed-in CLI is always exactly one
/// account; a signed-out CLI has nothing to show.
fn unity_auth_from(status: AuthStatus) -> ToolAuth {
    if !status.logged_in {
        return ToolAuth::NotConfigured;
    }
    let state = if status.session_state.as_deref() == Some("stale") {
        AuthState::Stale
    } else {
        AuthState::Authenticated
    };
    ToolAuth::Accounts(vec![ToolAccount {
        host: "Unity".to_string(),
        login: status
            .user
            .map(|user| login_text(&user.name, &user.email))
            .unwrap_or_default(),
        active: true,
        state,
        detail: status.credential_source,
    }])
}

/// The account's shown login: the profile name when the CLI sent one, the
/// email otherwise.
fn login_text(name: &str, email: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        email.trim().to_string()
    } else {
        trimmed.to_string()
    }
}

/// Maps the CLI's self-update check onto the shared update answer. Unity has
/// no release URL for its own update, so `release_url` stays `None`.
fn unity_update_from(info: CliUpdateInfo) -> ToolUpdate {
    if info.update_available {
        ToolUpdate::Available {
            current: info.current_version,
            latest: info.latest_version,
            release_url: None,
        }
    } else {
        ToolUpdate::UpToDate {
            latest: info.latest_version,
            release_url: None,
        }
    }
}

/// Maps the CLI changelog onto the release set. Exactly one target note, so
/// it is never the fallback shape.
fn unity_release_set(raw: RawChangelog, latest: &str) -> ToolReleaseSet {
    let parsed = parse_notes(ReleaseStyle::Unity, &raw.changelog);
    ToolReleaseSet {
        releases: vec![ToolRelease {
            version: raw.version,
            tag: latest.to_string(),
            url: None,
            published_at: None,
            notes: raw.changelog,
            parsed,
        }],
        latest_only: false,
    }
}

/// Maps a GitHub release range onto the shared release set, passing the
/// fallback flag through.
fn tool_release_set(selection: ReleaseSelection) -> ToolReleaseSet {
    ToolReleaseSet {
        releases: selection.releases.into_iter().map(tool_release).collect(),
        latest_only: selection.latest_only,
    }
}

/// Parses one GitHub release body with the GitHub note conventions.
fn tool_release(meta: ReleaseMeta) -> ToolRelease {
    let parsed = parse_notes(ReleaseStyle::GitHub, &meta.body);
    ToolRelease {
        version: meta.version,
        tag: meta.tag,
        url: meta.url,
        published_at: meta.published_at,
        notes: meta.body,
        parsed,
    }
}

/// The newest release by version, tolerant of tag shapes; the GitHub API's
/// row order is not trusted to be the newest first.
fn newest_release(releases: Vec<ReleaseMeta>) -> Option<ReleaseMeta> {
    releases
        .into_iter()
        .max_by(|a, b| compare_versions(&a.version, &b.version))
}

/// `gh`'s plan from an already-resolved program path. An unresolved `gh`
/// gets the install docs; the probes run only for a resolved one.
fn gh_update_plan_at(path: Option<std::path::PathBuf>) -> ToolUpdatePlan {
    let Some(path) = path else {
        return gh::unknown_plan();
    };
    let method = gh::classify_install_method(&gh::collect_probes(&path));
    gh::update_plan(&path, method)
}

/// The note text for a plan that could not be built: the error's message,
/// with its detail when the source sent one.
fn error_text(error: &UnityError) -> String {
    match error.detail.as_deref() {
        Some(detail) if !detail.trim().is_empty() => format!("{} {detail}", error.message),
        _ => error.message.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::models::{AuthStatus, AuthUser, CliStatus, CliUpdateInfo, CliVersion, RawChangelog};
    use crate::runner::{svec, UnityCli};

    /// Writes a fake CLI executable and points the adapter at it, so a spec
    /// builds on any machine. Nothing is ever executed.
    fn fake_unity_cli() -> (UnityCli, PathBuf) {
        let path = std::env::temp_dir().join(format!("hub-toolchain-{}-unity", std::process::id()));
        std::fs::write(&path, b"test").unwrap();
        let cli = UnityCli::new();
        cli.set_override_path(Some(path.clone()));
        (cli, path)
    }

    #[test]
    fn unity_apply_spec_is_exact() {
        let (unity, path) = fake_unity_cli();
        let toolchain = Toolchain::new(unity);
        let plan = toolchain.update_plan(ToolKind::Unity, "1.2.0", "1.3.0", Some("stable"));
        std::fs::remove_file(path).ok();

        let spec = plan.spec.expect("unity runs user-space");
        assert_eq!(spec.args[0], "self-update");
        assert!(spec.args.iter().any(|a| a == "--yes"));
        assert!(spec
            .args
            .windows(2)
            .any(|w| w[0] == "--target" && w[1] == "1.3.0"));
        assert!(spec
            .args
            .windows(2)
            .any(|w| w[0] == "--channel" && w[1] == "stable"));
        assert_eq!(plan.method, "unity self-update");
        assert_eq!(plan.command, spec.display());
    }

    #[test]
    fn youtrack_apply_spec_runs_update_yes_json() {
        // A fake `youtrack` first on PATH: the plan must build on a machine
        // without the real CLI, and must not run anything.
        let dir = std::env::temp_dir().join(format!("hub-toolchain-{}-yt", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("youtrack"), b"test").unwrap();
        let previous = std::env::var_os("PATH");
        let mut paths = previous
            .as_ref()
            .map(|value| std::env::split_paths(value).collect::<Vec<_>>())
            .unwrap_or_default();
        paths.insert(0, dir.clone());
        std::env::set_var(
            "PATH",
            std::env::join_paths(paths).expect("a joinable PATH"),
        );

        let toolchain = Toolchain::new(UnityCli::new());
        let plan = toolchain.update_plan(ToolKind::YouTrack, "0.8.2", "1.1.0", None);

        match previous {
            Some(value) => std::env::set_var("PATH", value),
            None => std::env::remove_var("PATH"),
        }
        std::fs::remove_dir_all(&dir).ok();

        let spec = plan.spec.expect("youtrack runs its own updater");
        assert_eq!(spec.args, svec(&["update", "--yes", "--json"]));
        assert_eq!(plan.method, "youtrack update");
        assert_eq!(plan.command, spec.display());
    }

    #[test]
    fn unity_plan_is_copy_only_when_the_spec_cannot_be_built() {
        let unity = UnityCli::new();
        unity.set_override_path(Some(PathBuf::from("/nonexistent/hub-toolchain-unity")));
        let toolchain = Toolchain::new(unity);
        let plan = toolchain.update_plan(ToolKind::Unity, "1.2.0", "1.3.0", Some("stable"));

        assert!(plan.spec.is_none());
        assert_eq!(plan.method, "unity self-update");
        assert_eq!(plan.command, "unity self-update --yes --target 1.3.0");
        assert!(plan.note.as_deref().unwrap().contains("no longer exists"));
    }

    #[test]
    fn gh_plan_without_gh_is_the_install_docs() {
        let plan = gh_update_plan_at(None);
        assert!(plan.spec.is_none());
        assert_eq!(plan.command, "https://github.com/cli/cli#installation");
        assert_eq!(
            plan.note.as_deref(),
            Some("Your install method was not detected.")
        );
    }

    #[test]
    fn unity_identity_maps_the_cli_status() {
        let status = CliStatus {
            installed: true,
            path: Some("/usr/local/bin/unity".into()),
            path_source: Some("PATH".into()),
            version: Some(CliVersion {
                version: "1.2.0".into(),
                channel: "stable".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let identity = unity_identity_from(status, ToolKind::Unity);
        assert!(identity.installed);
        assert_eq!(identity.path.as_deref(), Some("/usr/local/bin/unity"));
        assert_eq!(identity.version.as_deref(), Some("1.2.0"));
        assert_eq!(identity.channel.as_deref(), Some("stable"));
        assert_eq!(identity.detail.as_deref(), Some("PATH"));
        assert!(identity.version_error.is_none());

        // A failed version probe is an error on an installed CLI, not a
        // missing one.
        let failed = CliStatus {
            installed: true,
            error: Some(UnityError::new("UNEXPECTED_OUTPUT", "bad json")),
            ..Default::default()
        };
        let identity = unity_identity_from(failed, ToolKind::Unity);
        assert!(identity.installed);
        assert!(identity.version.is_none());
        assert_eq!(
            identity.version_error.as_ref().unwrap().code,
            "UNEXPECTED_OUTPUT"
        );

        // An empty channel is no channel.
        let unchanneled = CliStatus {
            installed: true,
            version: Some(CliVersion {
                version: "1.2.0".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(
            unity_identity_from(unchanneled, ToolKind::Unity).channel,
            None
        );
    }

    #[test]
    fn unity_identity_carries_the_full_cli_details_and_explicit_update_channel() {
        let status = CliStatus {
            installed: true,
            path: Some("/usr/local/bin/unity".into()),
            path_source: Some("PATH".into()),
            install_path: Some("/home/ada/Unity/Editors".into()),
            version: Some(CliVersion {
                version: "1.2.0".into(),
                channel: "stable".into(),
                platform: "linux".into(),
                arch: "x86_64".into(),
                runtime: Some("rust 1.99".into()),
                build_date: Some("2026-11-13T00:00:00Z".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let identity = unity_identity_from(status, ToolKind::Unity);
        assert_eq!(
            identity.install_path.as_deref(),
            Some("/home/ada/Unity/Editors")
        );
        assert_eq!(identity.platform.as_deref(), Some("linux x86_64"));
        assert_eq!(identity.runtime.as_deref(), Some("rust 1.99"));
        assert_eq!(identity.build_date.as_deref(), Some("2026-11-13T00:00:00Z"));

        let missing = unity_identity_from(CliStatus::default(), ToolKind::Unity);
        assert!(missing.install_path.is_none());
        assert!(missing.platform.is_none());
        assert!(missing.runtime.is_none());
        assert!(missing.build_date.is_none());

        assert_eq!(
            unity_update_channel(Some("beta"), Some("stable".into())).as_deref(),
            Some("beta")
        );
        assert_eq!(
            unity_update_channel(None, Some("stable".into())).as_deref(),
            Some("stable")
        );
    }

    #[test]
    fn unity_auth_is_not_configured_when_logged_out() {
        assert!(matches!(
            unity_auth_from(AuthStatus::default()),
            ToolAuth::NotConfigured
        ));
    }

    #[test]
    fn unity_auth_maps_one_account_and_its_session_state() {
        let auth = unity_auth_from(AuthStatus {
            logged_in: true,
            session_state: Some("stale".into()),
            credential_source: Some("Unity keyring".into()),
            user: Some(AuthUser {
                name: "Dusty".into(),
                email: "dusty@example.com".into(),
            }),
            ..Default::default()
        });
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts");
        };
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].host, "Unity");
        assert_eq!(accounts[0].login, "Dusty");
        assert!(accounts[0].active);
        assert_eq!(accounts[0].state, AuthState::Stale);
        assert_eq!(accounts[0].detail.as_deref(), Some("Unity keyring"));
    }

    #[test]
    fn unity_auth_falls_back_to_the_email_and_a_fresh_session() {
        let auth = unity_auth_from(AuthStatus {
            logged_in: true,
            user: Some(AuthUser {
                name: "  ".into(),
                email: "dusty@example.com".into(),
            }),
            ..Default::default()
        });
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts");
        };
        assert_eq!(accounts[0].login, "dusty@example.com");
        assert_eq!(accounts[0].state, AuthState::Authenticated);
    }

    #[test]
    fn unity_update_maps_the_check_answer() {
        let available = unity_update_from(CliUpdateInfo {
            current_version: "1.2.0".into(),
            latest_version: "1.3.0".into(),
            update_available: true,
            ..Default::default()
        });
        assert!(
            matches!(available, ToolUpdate::Available { ref current, ref latest, release_url: None } if current == "1.2.0" && latest == "1.3.0")
        );

        let fresh = unity_update_from(CliUpdateInfo {
            current_version: "1.3.0".into(),
            latest_version: "1.3.0".into(),
            update_available: false,
            ..Default::default()
        });
        assert!(
            matches!(fresh, ToolUpdate::UpToDate { ref latest, release_url: None } if latest == "1.3.0")
        );
    }

    #[test]
    fn unity_release_set_is_one_target_note_never_a_fallback() {
        let set = unity_release_set(
            RawChangelog {
                version: "1.3.0".into(),
                changelog: "## Removed\n\n- **Breaking:** `unity close` now exits 11.".into(),
            },
            "1.3.0",
        );
        assert!(!set.latest_only);
        assert_eq!(set.releases.len(), 1);
        assert_eq!(set.releases[0].version, "1.3.0");
        assert_eq!(set.releases[0].tag, "1.3.0");
        assert!(set.releases[0].url.is_none());
        assert!(set.releases[0].published_at.is_none());
        assert_eq!(set.releases[0].parsed.breaking.len(), 1);
        assert!(set.releases[0].notes.contains("exits 11"));
    }

    #[test]
    fn github_release_set_keeps_the_range_and_passes_latest_only_through() {
        let json = r###"[
            {"tag_name":"v1.1.0","body":"## Security\n\n- Fixed C1 controls.","published_at":"2026-11-01T00:00:00Z"},
            {"tag_name":"v1.0.0","body":"- First."},
            {"tag_name":"v0.9.0","body":"- Old."}
        ]"###;
        let releases = github::parse_release_list(json).unwrap();
        let set = tool_release_set(github::select_between(releases, "0.9.0", "1.1.0"));
        assert!(!set.latest_only);
        assert_eq!(
            set.releases
                .iter()
                .map(|release| release.version.as_str())
                .collect::<Vec<_>>(),
            vec!["1.1.0", "1.0.0"]
        );
        assert_eq!(set.releases[0].tag, "v1.1.0");
        assert_eq!(
            set.releases[0].published_at.as_deref(),
            Some("2026-11-01T00:00:00Z")
        );
        assert_eq!(set.releases[0].parsed.sections[0].title, "Security");
        assert!(set.releases[0].parsed.sections[0]
            .entries
            .iter()
            .any(|entry| entry.contains("C1 controls")));
        assert!(set.releases[0].notes.contains("Fixed C1 controls."));

        // A latest version outside the list falls back to the newest release
        // and says so.
        let releases = github::parse_release_list(json).unwrap();
        let fallback = tool_release_set(github::select_between(releases, "0.9.0", "9.9.9"));
        assert!(fallback.latest_only);
        assert_eq!(fallback.releases.len(), 1);
        assert_eq!(fallback.releases[0].version, "1.1.0");
    }

    #[test]
    fn newest_release_picks_the_highest_version_not_the_first_row() {
        let releases = github::parse_release_list(
            r#"[{"tag_name":"v1.9.0"},{"tag_name":"v2.10.0"},{"tag_name":"v2.2.0"}]"#,
        )
        .unwrap();
        assert_eq!(newest_release(releases).unwrap().version, "2.10.0");
    }
}
