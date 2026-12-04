//! GitHub CLI probes: version, accounts, install-method detection, and the
//! update plan for each install method.
//!
//! Every function runs one documented `gh` command through [`run_raw_spec`]
//! and maps the answer onto the shared toolchain types. Nothing here prompts,
//! installs, or upgrades: an update is only ever described, never started.
//! `gh` is told to keep its own prompts and update notifier out of the way on
//! every call, since a child with no terminal must never wait for an answer.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use super::identity::parse_gh_version;
use super::{AuthState, ToolAccount, ToolAuth, ToolCli, ToolUpdatePlan};
use crate::errors::UnityError;
use crate::runner::{run_raw_spec, svec, CommandSpec, RawOutput};

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
const AUTH_TIMEOUT: Duration = Duration::from_secs(20);
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

const INSTALL_DOCS: &str = "https://github.com/cli/cli#installation";

/// Reads the installed GitHub CLI version from `gh --version`.
pub fn version(cli: &ToolCli) -> Result<String, UnityError> {
    let program = cli.resolve().ok_or_else(|| cli_not_found(cli))?;
    let output = run_raw_spec(&version_spec_at(&program), VERSION_TIMEOUT)?;
    if output.exit_code != Some(0) {
        return Err(command_failed(
            "GH_VERSION_FAILED",
            "version check",
            &output,
        ));
    }
    parse_gh_version(&output.stdout).ok_or_else(|| {
        UnityError::new(
            "UNEXPECTED_OUTPUT",
            "The GitHub CLI version check returned text the app could not read.",
        )
        .with_detail(
            first_line(&output.stdout)
                .unwrap_or_else(|| "The command wrote nothing to stdout.".to_string()),
        )
    })
}

/// Reads every account `gh` has stored, grouped by host.
///
/// `gh auth status --json hosts` exits zero when nobody is signed in and
/// prints `{"hosts":{}}`, so an empty map is a real answer, not a failure.
pub fn auth(cli: &ToolCli) -> Result<ToolAuth, UnityError> {
    let program = cli.resolve().ok_or_else(|| cli_not_found(cli))?;
    let output = run_raw_spec(&auth_spec_at(&program), AUTH_TIMEOUT)?;
    if output.stdout.trim().is_empty() {
        return Err(auth_failed(&output));
    }
    match parse_auth_json(&output.stdout) {
        Ok(auth) => Ok(auth),
        // A nonzero exit with unreadable output is the command's failure, not
        // the app's; keep the CLI's stderr and exit code in that case.
        Err(error) if output.exit_code == Some(0) => Err(error),
        Err(_) => Err(auth_failed(&output)),
    }
}

/// Builds the account-status failure without ever echoing stdout.
///
/// The JSON is treated as token-bearing even though current `gh` omits the
/// token in machine mode: a payload the app could not parse might still be
/// rendered verbatim by the screen, so only stderr is safe to show. The exit
/// code is kept so the UI can still describe what happened.
fn auth_failed(output: &RawOutput) -> UnityError {
    let detail = if !output.stderr.trim().is_empty() {
        output.stderr.trim().to_string()
    } else {
        match output.exit_code {
            Some(exit_code) => {
                format!("The command exited with code {exit_code} and wrote no error text.")
            }
            None => "The command was stopped before it reported a status.".to_string(),
        }
    };
    let mut error = UnityError::new("GH_AUTH_FAILED", "The GitHub CLI account status failed.")
        .with_detail(detail);
    error.exit_code = output.exit_code;
    error
}

/// Parses `gh auth status --json hosts`.
///
/// The token itself is never deserialized: the struct has no field for it, so
/// the secret cannot reach a view model, a log, or an error detail.
pub fn parse_auth_json(stdout: &str) -> Result<ToolAuth, UnityError> {
    let hosts = serde_json::from_str::<HostsJson>(stdout.trim()).map_err(|error| {
        UnityError::new(
            "UNEXPECTED_OUTPUT",
            "The GitHub CLI account status returned JSON the app could not read.",
        )
        .with_detail(error.to_string())
    })?;
    let accounts: Vec<ToolAccount> = hosts
        .hosts
        .into_iter()
        .flat_map(|(host, rows)| rows.into_iter().map(move |row| row.into_account(&host)))
        .collect();
    if accounts.is_empty() {
        Ok(ToolAuth::NotConfigured)
    } else {
        Ok(ToolAuth::Accounts(accounts))
    }
}

/// How this machine's `gh` was installed, as far as the probes can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GhInstallMethod {
    Homebrew,
    Scoop,
    WinGet,
    Chocolatey,
    Debian,
    Fedora,
    Arch,
    Alpine,
    Unknown,
}

/// The answers of the install-method probes that ran on this OS.
///
/// A boolean is true only when the package manager reported `gh`; an owner is
/// the package manager's own answer line, kept for the plan's detail.
#[derive(Debug, Clone, Default)]
pub struct ProbeResults {
    pub brew: bool,
    pub scoop: bool,
    pub winget: bool,
    pub choco: bool,
    pub dpkg: Option<String>,
    pub rpm: Option<String>,
    pub pacman: Option<String>,
    pub apk: Option<String>,
}

/// Picks the first package manager that claims `gh`.
///
/// Order matters when a machine has more than one: Homebrew and the Windows
/// managers are checked before the system package managers, so an install
/// that a user made deliberately with a user-space manager is not mistaken for
/// the distro's copy.
pub fn classify_install_method(probes: &ProbeResults) -> GhInstallMethod {
    if probes.brew {
        GhInstallMethod::Homebrew
    } else if probes.scoop {
        GhInstallMethod::Scoop
    } else if probes.winget {
        GhInstallMethod::WinGet
    } else if probes.choco {
        GhInstallMethod::Chocolatey
    } else if probes.dpkg.is_some() {
        GhInstallMethod::Debian
    } else if probes.rpm.is_some() {
        GhInstallMethod::Fedora
    } else if probes.pacman.is_some() {
        GhInstallMethod::Arch
    } else if probes.apk.is_some() {
        GhInstallMethod::Alpine
    } else {
        GhInstallMethod::Unknown
    }
}

/// Builds the update the Toolchain screen offers for `gh`.
///
/// Only Homebrew, Scoop, and WinGet can be run as a child process. The system
/// package managers need `sudo`, which the app never invokes, so their plans
/// are copy-only; so is an install the probes could not attribute.
pub fn update_plan(program: &Path, method: GhInstallMethod) -> ToolUpdatePlan {
    match method {
        GhInstallMethod::Homebrew => {
            runnable(program, "Homebrew", "brew", &["upgrade", "gh"], None)
        }
        GhInstallMethod::Scoop => runnable(program, "Scoop", "scoop", &["update", "gh"], None),
        GhInstallMethod::WinGet => runnable(
            program,
            "WinGet",
            "winget",
            &[
                "upgrade",
                "--id",
                "GitHub.cli",
                "--exact",
                "--silent",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ],
            Some("Windows may ask for elevation."),
        ),
        GhInstallMethod::Chocolatey => copy(
            "Chocolatey",
            "choco upgrade gh -y",
            Some("Needs administrator rights."),
        ),
        GhInstallMethod::Debian => copy("apt", "sudo apt install --only-upgrade gh", None),
        GhInstallMethod::Fedora => copy("dnf", "sudo dnf upgrade gh", None),
        GhInstallMethod::Arch => copy("pacman", "sudo pacman -S --needed github-cli", None),
        GhInstallMethod::Alpine => copy("apk", "sudo apk upgrade github-cli", None),
        GhInstallMethod::Unknown => unknown_plan(),
    }
}

/// The plan used when `gh` is not installed or its method is not known.
pub fn unknown_plan() -> ToolUpdatePlan {
    copy(
        "Unknown",
        INSTALL_DOCS,
        Some("Your install method was not detected."),
    )
}

/// Builds the read-only account probe for an already-resolved program.
pub fn auth_spec_at(program: &Path) -> CommandSpec {
    gh_spec(program, &["auth", "status", "--json", "hosts"])
}

/// Builds the read-only version probe for an already-resolved program.
pub fn version_spec_at(program: &Path) -> CommandSpec {
    gh_spec(program, &["--version"])
}

/// Asks the package managers present on this OS which one owns `gh`.
///
/// Only the current platform's probes run: running `dpkg-query` on Windows
/// would cost a spawn per refresh and could never match. A probe whose
/// executable is missing is a clean `false`/`None`; absence is an answer, not
/// an error.
pub fn collect_probes(path: &Path) -> ProbeResults {
    let mut probes = ProbeResults::default();
    #[cfg(windows)]
    {
        // Only the owner probes need the path; these ask by package name.
        let _ = path;
        probes.scoop = probe_succeeds("scoop", &["which", "gh"]);
        probes.winget = probe_succeeds("winget", &["list", "--id", "GitHub.cli", "--exact"]);
        probes.choco = probe_succeeds("choco", &["list", "--local-only", "gh"]);
    }
    #[cfg(target_os = "macos")]
    {
        // Only the owner probes need the path; Homebrew asks by formula name.
        let _ = path;
        probes.brew = probe_succeeds("brew", &["list", "--versions", "gh"]);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Homebrew exists on Linux too, and wins over the distro package.
        probes.brew = probe_succeeds("brew", &["list", "--versions", "gh"]);
        let path = path.to_string_lossy().into_owned();
        probes.dpkg = probe_owner("dpkg-query", &["-S", path.as_str()]);
        probes.rpm = probe_owner("rpm", &["-qf", path.as_str()]);
        probes.pacman = probe_owner("pacman", &["-Qo", path.as_str()]);
        probes.apk = probe_owner("apk", &["info", "-W", path.as_str()]);
    }
    probes
}

/// Every `gh` spec opts out of colour, interactive prompts, and the update
/// notifier: the app shows the installed version itself and a child has no
/// terminal to answer a question on.
fn gh_spec(program: &Path, args: &[&str]) -> CommandSpec {
    CommandSpec::new(program.to_path_buf(), svec(args))
        .with_env("NO_COLOR", "1")
        .with_env("GH_PROMPT_DISABLED", "1")
        .with_env("GH_NO_UPDATE_NOTIFIER", "1")
}

fn runnable(
    gh: &Path,
    method: &str,
    manager: &'static str,
    args: &[&str],
    note: Option<&str>,
) -> ToolUpdatePlan {
    ToolUpdatePlan {
        method: method.to_string(),
        command: std::iter::once(manager)
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" "),
        spec: Some(manager_spec(gh, manager, args)),
        note: note.map(str::to_string),
    }
}

fn copy(method: &str, command: &str, note: Option<&str>) -> ToolUpdatePlan {
    ToolUpdatePlan {
        method: method.to_string(),
        command: command.to_string(),
        spec: None,
        note: note.map(str::to_string),
    }
}

/// Resolves the package manager itself, never `gh`: the update is run by
/// Homebrew, Scoop, or WinGet. Homebrew and Scoop keep their shim beside the
/// installed program, so that directory is tried before `PATH`.
fn manager_spec(gh: &Path, manager: &'static str, args: &[&str]) -> CommandSpec {
    CommandSpec::new(manager_program(gh, manager), svec(args)).with_env("NO_COLOR", "1")
}

fn manager_program(gh: &Path, manager: &'static str) -> PathBuf {
    if let Some(dir) = gh.parent() {
        // Homebrew puts its launcher beside the installed program; Scoop puts
        // a `.cmd` shim there, so the Windows suffixes are checked too.
        for suffix in ["", ".exe", ".cmd", ".bat"] {
            let candidate = dir.join(format!("{manager}{suffix}"));
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    ToolCli { name: manager }
        .resolve()
        .unwrap_or_else(|| PathBuf::from(manager))
}

fn probe_succeeds(name: &'static str, args: &[&str]) -> bool {
    run_probe(name, args).is_some_and(|output| output.exit_code == Some(0))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn probe_owner(name: &'static str, args: &[&str]) -> Option<String> {
    let output = run_probe(name, args)?;
    if output.exit_code != Some(0) {
        return None;
    }
    first_line(&output.stdout)
}

fn run_probe(name: &'static str, args: &[&str]) -> Option<RawOutput> {
    let cli = ToolCli { name };
    let spec = cli.spec(args).ok()?;
    run_raw_spec(&spec, PROBE_TIMEOUT).ok()
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

fn cli_not_found(cli: &ToolCli) -> UnityError {
    UnityError::new(
        "CLI_NOT_FOUND",
        format!("The `{}` CLI was not found on this machine.", cli.name),
    )
}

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
        UnityError::new(code, format!("The GitHub CLI {what} failed.")).with_detail(detail);
    // The tool's exit codes do not follow the Unity CLI table, so they must not
    // decide whether the app offers a retry.
    error.exit_code = output.exit_code;
    error
}

#[derive(Debug, Deserialize)]
struct HostsJson {
    #[serde(default)]
    hosts: BTreeMap<String, Vec<AccountJson>>,
}

/// One account row. There is deliberately no `token` field.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountJson {
    #[serde(default)]
    state: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    host: String,
    #[serde(default)]
    login: String,
    #[serde(default)]
    token_source: Option<String>,
    #[serde(default)]
    scopes: Option<String>,
    #[serde(default)]
    git_protocol: Option<String>,
}

impl AccountJson {
    fn into_account(self, host: &str) -> ToolAccount {
        let state = if self.state.trim() == "success" {
            AuthState::Authenticated
        } else {
            AuthState::Invalid
        };
        ToolAccount {
            host: match self.host.trim() {
                "" => host.to_string(),
                value => value.to_string(),
            },
            login: self.login.trim().to_string(),
            active: self.active,
            state,
            detail: join_detail([
                self.token_source.as_deref(),
                self.scopes.as_deref(),
                self.git_protocol.as_deref(),
            ]),
        }
    }
}

/// Joins the non-empty account facts with the view model's separator.
fn join_detail(parts: [Option<&str>; 3]) -> Option<String> {
    let joined = parts
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    (!joined.is_empty()).then_some(joined)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::runner::svec;

    #[test]
    fn auth_json_lists_hosts_and_ignores_the_masked_token() {
        let auth = parse_auth_json(r#"{"hosts":{"github.com":[
            {"state":"success","active":true,"host":"github.com","login":"arreme","token":"gho_secret","tokenSource":"keyring","scopes":"repo, read:org","gitProtocol":"ssh"}
        ]}}"#).unwrap();
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts")
        };
        assert_eq!(accounts[0].login, "arreme");
        assert_eq!(accounts[0].state, AuthState::Authenticated);
        assert!(accounts[0].detail.as_deref().unwrap().contains("keyring"));
        assert!(!accounts[0].detail.as_deref().unwrap().contains("gho_"));
    }

    #[test]
    fn empty_hosts_is_not_configured() {
        assert!(matches!(
            parse_auth_json(r#"{"hosts":{}}"#).unwrap(),
            ToolAuth::NotConfigured
        ));
    }

    #[test]
    fn pacman_is_copy_only_and_brew_runs() {
        let probes = ProbeResults {
            pacman: Some("github-cli".into()),
            ..Default::default()
        };
        let method = classify_install_method(&probes);
        assert_eq!(method, GhInstallMethod::Arch);
        let plan = update_plan(Path::new("/usr/bin/gh"), method);
        assert!(plan.spec.is_none());
        assert!(plan.command.contains("pacman -S --needed github-cli"));

        let plan = update_plan(Path::new("/opt/homebrew/bin/gh"), GhInstallMethod::Homebrew);
        assert!(plan.spec.is_some());
        assert_eq!(plan.command, "brew upgrade gh");
    }

    #[test]
    fn version_and_auth_specs_are_exact() {
        assert_eq!(
            version_spec_at(Path::new("/usr/bin/gh")).args,
            svec(&["--version"])
        );
        assert_eq!(
            auth_spec_at(Path::new("/usr/bin/gh")).args,
            svec(&["auth", "status", "--json", "hosts"])
        );
    }

    #[test]
    fn every_gh_spec_silences_prompts_and_the_update_notifier() {
        for spec in [
            version_spec_at(Path::new("/usr/bin/gh")),
            auth_spec_at(Path::new("/usr/bin/gh")),
        ] {
            for key in ["NO_COLOR", "GH_PROMPT_DISABLED", "GH_NO_UPDATE_NOTIFIER"] {
                assert!(
                    spec.env
                        .iter()
                        .any(|(name, value)| name == key && value == "1"),
                    "{key} is missing from {}",
                    spec.display()
                );
            }
        }
    }

    #[test]
    fn classification_prefers_a_user_space_manager_over_the_distro() {
        let probes = ProbeResults {
            brew: true,
            dpkg: Some("github-cli: /usr/bin/gh".into()),
            ..Default::default()
        };
        assert_eq!(classify_install_method(&probes), GhInstallMethod::Homebrew);

        let probes = ProbeResults {
            scoop: true,
            winget: true,
            choco: true,
            ..Default::default()
        };
        assert_eq!(classify_install_method(&probes), GhInstallMethod::Scoop);
    }

    #[test]
    fn every_copy_only_method_keeps_its_exact_command() {
        let cases = [
            (GhInstallMethod::Chocolatey, "choco upgrade gh -y"),
            (
                GhInstallMethod::Debian,
                "sudo apt install --only-upgrade gh",
            ),
            (GhInstallMethod::Fedora, "sudo dnf upgrade gh"),
            (GhInstallMethod::Arch, "sudo pacman -S --needed github-cli"),
            (GhInstallMethod::Alpine, "sudo apk upgrade github-cli"),
            (
                GhInstallMethod::Unknown,
                "https://github.com/cli/cli#installation",
            ),
        ];
        for (method, command) in cases {
            let plan = update_plan(Path::new("/usr/bin/gh"), method);
            assert!(plan.spec.is_none(), "{method:?} must be copy-only");
            assert_eq!(plan.command, command);
        }
    }

    #[test]
    fn winget_spec_is_exact_and_notes_elevation() {
        let plan = update_plan(Path::new("/usr/bin/gh"), GhInstallMethod::WinGet);
        let spec = plan.spec.expect("winget runs without sudo");
        assert_eq!(
            spec.args,
            svec(&[
                "upgrade",
                "--id",
                "GitHub.cli",
                "--exact",
                "--silent",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ])
        );
        assert_eq!(plan.note.as_deref(), Some("Windows may ask for elevation."));
    }

    #[test]
    fn unknown_plan_points_at_the_install_docs() {
        let plan = unknown_plan();
        assert!(plan.spec.is_none());
        assert_eq!(plan.command, "https://github.com/cli/cli#installation");
        assert_eq!(
            plan.note.as_deref(),
            Some("Your install method was not detected.")
        );
    }

    #[test]
    fn auth_failure_keeps_stderr_and_never_echoes_stdout() {
        let output = RawOutput {
            stdout: r#"{"hosts":{"github.com":[{"state":"error","token":"gho_secret"}]}}"#
                .to_string(),
            stderr: String::new(),
            exit_code: Some(1),
        };
        let error = auth_failed(&output);
        assert_eq!(error.code, "GH_AUTH_FAILED");
        assert_eq!(error.exit_code, Some(1));
        let rendered = format!(
            "{} {}",
            error.message,
            error.detail.as_deref().unwrap_or_default()
        );
        assert!(!rendered.contains("gho_secret"));
        assert!(!rendered.contains("hosts"));
        assert!(error
            .detail
            .as_deref()
            .unwrap()
            .contains("exited with code 1"));

        let with_stderr = RawOutput {
            stdout: r#"{"token":"gho_secret"}"#.to_string(),
            stderr: "failed to read token: permission denied".to_string(),
            exit_code: Some(1),
        };
        let error = auth_failed(&with_stderr);
        assert_eq!(
            error.detail.as_deref(),
            Some("failed to read token: permission denied")
        );
        assert!(!error.detail.as_deref().unwrap().contains("gho_secret"));
    }

    #[test]
    fn malformed_auth_json_is_a_typed_error() {
        let error = parse_auth_json("not json").unwrap_err();
        assert_eq!(error.code, "UNEXPECTED_OUTPUT");
    }

    #[test]
    fn an_unrecognised_state_is_invalid_and_keeps_the_host_key() {
        let auth = parse_auth_json(
            r#"{"hosts":{"ghe.example":[
                {"state":"error","active":false,"host":"","login":"u","tokenSource":"","scopes":"","gitProtocol":""}
            ]}}"#,
        )
        .unwrap();
        let ToolAuth::Accounts(accounts) = auth else {
            panic!("accounts")
        };
        assert_eq!(accounts[0].host, "ghe.example");
        assert_eq!(accounts[0].state, AuthState::Invalid);
        assert_eq!(accounts[0].detail, None);
    }

    #[test]
    fn first_line_skips_blank_leading_lines() {
        assert_eq!(
            first_line(
                "
  github-cli: /usr/bin/gh  
second"
            ),
            Some("github-cli: /usr/bin/gh".to_string())
        );
        assert_eq!(
            first_line(
                " 
	"
            ),
            None
        );
    }
}
