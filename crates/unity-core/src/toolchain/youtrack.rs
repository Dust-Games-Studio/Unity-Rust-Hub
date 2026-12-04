//! YouTrack CLI probes: version, update check, and account status.
//!
//! Every function runs one documented `youtrack` command through
//! [`run_raw_spec`] and maps the answer onto the shared toolchain types.
//! Nothing here prompts, installs, or upgrades: [`update_spec`] only builds
//! the command the user must approve.

use std::path::Path;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::identity::parse_youtrack_version;
use super::{AuthState, ToolAccount, ToolAuth, ToolCli, ToolUpdate};
use crate::errors::UnityError;
use crate::runner::{run_raw_spec, svec, CommandSpec, RawOutput};

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
const PROBE_TIMEOUT: Duration = Duration::from_secs(20);

/// Reads the installed YouTrack CLI version from `youtrack -v`.
pub fn version(cli: &ToolCli) -> Result<String, UnityError> {
    let output = run_raw_spec(&cli.spec(&["-v"])?, VERSION_TIMEOUT)?;
    parse_youtrack_version(&output.stdout)
        .ok_or_else(|| command_failed("YOUTRACK_VERSION_FAILED", "version check", &output))
}

/// Asks the YouTrack CLI whether a newer release exists.
pub fn update(cli: &ToolCli) -> Result<ToolUpdate, UnityError> {
    let output = run_raw_spec(&update_check_spec(cli)?, PROBE_TIMEOUT)?;
    read_json::<UpdateJson>(&output, "YOUTRACK_UPDATE_FAILED", "update check")?.into_update()
}

/// Reads every YouTrack instance the CLI knows about.
pub fn auth(cli: &ToolCli) -> Result<ToolAuth, UnityError> {
    let output = run_raw_spec(&cli.spec(&["auth", "status", "--json"])?, PROBE_TIMEOUT)?;
    let rows = read_json::<Vec<AuthRow>>(&output, "YOUTRACK_AUTH_FAILED", "account status")?;
    Ok(auth_from_rows(rows))
}

/// Builds the consent-gated upgrade command.
///
/// The update check never includes `--yes`; this apply path always does.
pub fn update_spec(cli: &ToolCli) -> Result<CommandSpec, UnityError> {
    cli.spec(&["update", "--yes", "--json"])
}

/// Builds the read-only update check for an already-resolved program.
///
/// The check and the apply command are deliberately separate builders: only
/// [`update_spec`] may pass `--yes`.
pub(crate) fn update_check_spec_at(program: &Path) -> CommandSpec {
    CommandSpec::new(program.to_path_buf(), svec(&["update", "--json"])).with_env("NO_COLOR", "1")
}

fn update_check_spec(cli: &ToolCli) -> Result<CommandSpec, UnityError> {
    let program = cli.resolve().ok_or_else(|| cli_not_found(cli))?;
    Ok(update_check_spec_at(&program))
}

fn cli_not_found(cli: &ToolCli) -> UnityError {
    UnityError::new(
        "CLI_NOT_FOUND",
        format!("The `{}` CLI was not found on this machine.", cli.name),
    )
}

/// Parses `youtrack update --json`.
pub fn parse_update_json(stdout: &str) -> Result<ToolUpdate, UnityError> {
    serde_json::from_str::<UpdateJson>(stdout.trim())
        .map_err(|error| parse_failed("update check", error))?
        .into_update()
}

/// Parses `youtrack auth status --json`.
///
/// Only an empty array means the tool has no accounts at all; a row whose
/// status says "not configured" stays a row so its host is still visible.
pub fn parse_auth_json(stdout: &str) -> Result<ToolAuth, UnityError> {
    let rows = serde_json::from_str::<Vec<AuthRow>>(stdout.trim())
        .map_err(|error| parse_failed("account status", error))?;
    Ok(auth_from_rows(rows))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateJson {
    #[serde(default)]
    current_version: String,
    #[serde(default)]
    latest_version: String,
    #[serde(default)]
    update_available: bool,
    #[serde(default)]
    release_url: Option<String>,
}

impl UpdateJson {
    fn into_update(self) -> Result<ToolUpdate, UnityError> {
        let latest = required_version(self.latest_version, "latestVersion")?;
        let release_url = optional_text(self.release_url);
        if self.update_available {
            let current = required_version(self.current_version, "currentVersion")?;
            Ok(ToolUpdate::Available {
                current,
                latest,
                release_url,
            })
        } else {
            Ok(ToolUpdate::UpToDate {
                latest,
                release_url,
            })
        }
    }
}

#[derive(Debug, Deserialize)]
struct AuthRow {
    #[serde(default)]
    alias: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    login: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    active: bool,
}

impl AuthRow {
    fn into_account(self) -> ToolAccount {
        let status = self.status.trim();
        let normalized = status.to_ascii_lowercase();
        let state = if normalized.starts_with("authenticated") {
            AuthState::Authenticated
        } else if normalized.contains("invalid token") {
            AuthState::Invalid
        } else if normalized.contains("not configured") {
            AuthState::NotConfigured
        } else {
            AuthState::Invalid
        };
        ToolAccount {
            host: account_host(&self.alias, &self.url),
            login: self.login.trim().to_string(),
            active: self.active,
            state,
            detail: (!status.is_empty()).then(|| status.to_string()),
        }
    }
}

fn auth_from_rows(rows: Vec<AuthRow>) -> ToolAuth {
    if rows.is_empty() {
        return ToolAuth::NotConfigured;
    }
    ToolAuth::Accounts(rows.into_iter().map(AuthRow::into_account).collect())
}

/// Shows an account as `alias — url`, falling back to whichever half exists.
fn account_host(alias: &str, url: &str) -> String {
    let alias = alias.trim();
    let url = url.trim();
    match (alias.is_empty(), url.is_empty()) {
        (true, _) => url.to_string(),
        (false, true) => alias.to_string(),
        (false, false) => format!("{alias} — {url}"),
    }
}

fn read_json<T: DeserializeOwned>(
    output: &RawOutput,
    code: &str,
    what: &str,
) -> Result<T, UnityError> {
    serde_json::from_str(output.stdout.trim()).map_err(|error| {
        if output.exit_code == Some(0) {
            parse_failed(what, error)
        } else {
            command_failed(code, what, output)
        }
    })
}

fn parse_failed(what: &str, error: serde_json::Error) -> UnityError {
    UnityError::new(
        "UNEXPECTED_OUTPUT",
        format!("The YouTrack CLI {what} returned JSON the app could not read."),
    )
    .with_detail(error.to_string())
}

/// A nonzero exit with no usable JSON keeps the CLI's stderr and exit code.
fn command_failed(code: &str, what: &str, output: &RawOutput) -> UnityError {
    let detail = if !output.stderr.trim().is_empty() {
        output.stderr.trim().to_string()
    } else if !output.stdout.trim().is_empty() {
        output.stdout.trim().to_string()
    } else {
        match output.exit_code {
            Some(exit_code) => {
                format!("The command exited with code {exit_code} and wrote nothing.")
            }
            None => "The command was stopped before it reported a status.".to_string(),
        }
    };
    let mut error =
        UnityError::new(code, format!("The YouTrack CLI {what} failed.")).with_detail(detail);
    // The tool's exit codes do not follow the Unity CLI table, so they must not
    // decide whether the app offers a retry.
    error.exit_code = output.exit_code;
    error
}

fn required_version(value: String, field: &str) -> Result<String, UnityError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        Err(UnityError::new(
            "UNEXPECTED_OUTPUT",
            format!("The YouTrack CLI update check did not include `{field}`."),
        ))
    } else {
        Ok(value)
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

    #[test]
    fn update_json_maps_current_latest_and_release_url() {
        let update = parse_update_json(
            r#"{
            "currentVersion":"0.8.2","latestVersion":"1.1.0","updateAvailable":true,
            "upgradeCommand":"curl ... | bash","releaseUrl":"https://github.com/JetBrains/youtrack-cli/releases/tag/v1.1.0"
        }"#,
        )
        .unwrap();
        assert!(
            matches!(update, ToolUpdate::Available { ref current, ref latest, release_url: Some(_) } if current == "0.8.2" && latest == "1.1.0")
        );
    }

    #[test]
    fn updateless_json_is_up_to_date() {
        let update = parse_update_json(
            r#"{"currentVersion":"1.1.0","latestVersion":"1.1.0","updateAvailable":false,"releaseUrl":""}"#,
        )
        .unwrap();
        let ToolUpdate::UpToDate {
            latest,
            release_url,
        } = update
        else {
            panic!("up to date");
        };
        assert_eq!(latest, "1.1.0");
        assert_eq!(release_url, None);
    }

    #[test]
    fn auth_json_keeps_every_instance_and_the_cli_status_text() {
        let auth = parse_auth_json(
            r#"[{"alias":"dustgames","url":"https://dustgames.youtrack.cloud","login":"Dusty","fullName":"Dusty","status":"authenticated","active":true},
            {"alias":"old","url":"https://old.example","login":"x","status":"invalid token: 401","active":false}]"#,
        )
        .unwrap();
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts")
        };
        assert_eq!(accounts.len(), 2);
        assert!(accounts[0].active);
        assert_eq!(accounts[1].state, AuthState::Invalid);
        assert_eq!(accounts[1].detail.as_deref(), Some("invalid token: 401"));
    }

    #[test]
    fn empty_auth_json_is_not_configured() {
        assert!(matches!(
            parse_auth_json("[]").unwrap(),
            ToolAuth::NotConfigured
        ));
    }

    #[test]
    fn update_check_spec_never_includes_yes() {
        let spec = update_check_spec_at(Path::new("/tmp/youtrack"));
        assert_eq!(spec.args, svec(&["update", "--json"]));
    }

    #[test]
    fn not_configured_row_keeps_its_status_text() {
        let auth = parse_auth_json(
            r#"[{"alias":"","url":"https://solo.example","login":"","status":"not configured","active":false}]"#,
        )
        .unwrap();
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts")
        };
        assert_eq!(accounts[0].state, AuthState::NotConfigured);
        assert_eq!(accounts[0].detail.as_deref(), Some("not configured"));
        assert_eq!(accounts[0].host, "https://solo.example");
    }

    #[test]
    fn host_joins_alias_and_url_and_unknown_status_is_invalid() {
        let auth = parse_auth_json(
            r#"[{"alias":"work","url":"https://work.example","login":"u","status":"token expired","active":false}]"#,
        )
        .unwrap();
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts")
        };
        assert_eq!(accounts[0].host, "work — https://work.example");
        assert_eq!(accounts[0].state, AuthState::Invalid);
        assert_eq!(accounts[0].detail.as_deref(), Some("token expired"));
    }

    #[test]
    fn malformed_auth_json_is_a_typed_error() {
        let error = parse_auth_json("not json").unwrap_err();
        assert_eq!(error.code, "UNEXPECTED_OUTPUT");
    }
}
