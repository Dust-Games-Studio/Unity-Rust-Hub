# Toolchain Tab Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a Toolchain page that shows version, update, auth, release notes, and possible breaking changes for the Unity, YouTrack, and GitHub CLIs, and lets the user update the ones that can update safely.

**Architecture:** A new `unity-core::toolchain` module normalizes three adapters (`ToolKind`) behind one `Toolchain` facade. The controller performs a fast local identity read and a network read per tool, loads release notes on demand, and gates every update on those notes. The UI draws three cards and one shared update modal.

**Tech Stack:** Rust 2021, iced 0.14, serde/serde_json, existing `CommandSpec`/`JobManager`.

**Spec:** `docs/superpowers/specs/2026-12-04-toolchain-tab-design.md`

## Global Constraints

- No new dependency in any crate. GitHub release metadata comes from `gh api` or `curl`; there is no HTTP crate.
- Every child process goes through `unity_core::process::hidden` (directly or via `run_raw_spec`) and `scrub_appimage_env`. No console window on Windows.
- Arguments are always `CommandSpec` argv elements. Never build a shell string; `display()` is preview text only.
- Never parse, store, or render a token. Deserialize only the auth fields named below; serde ignores the rest.
- Read deadlines: 30 s for normal reads, 20 s for auth status and GitHub release fetches, 10 s for version probes and install-method probes.
- Updates run only through `JobManager` and the single job slot. The app never invokes `sudo`, `pkexec`, or a UAC helper. Copy-only methods never produce a job.
- Unity keeps its existing changelog parser and behavior. GitHub-hosted notes use the dedicated parser and strict breaking rule.
- The UI crate depends only on `unity-hub-model` and iced. No `unity_core` types, command specs, or `UnityError` reach it.
- Actions carry `ToolId`, never an array index.
- No test calls a live CLI. Parser and command tests use inline strings and exact argv assertions. Core test modules compare argv with `crate::runner::svec(&[...])`, never `Vec<&str>`.
- Standard gates: `cargo fmt --all`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build -p unity-hub`.

## Review Focus

1. A missing `youtrack` or `gh` binary must render that card as "Not installed" and leave the other two cards working.
2. `youtrack auth status` returning `invalid token: …` or an empty array must not blank the update row.
3. A GitHub release body made of prose and numbered security items must render entries, not an empty card.
4. A chore line such as "remove the unused .teamcity.yml" must not be called breaking; a `## Breaking changes` section must be.
5. A pacman/apt/dnf gh install must produce a copy-only command and never start a job; Unity's Update button stays disabled until its notes load.

---

### Task 1: Core plumbing — raw runner, program resolution, shared toolchain types

**Files:**
- Modify: `crates/unity-core/src/runner.rs` (add `RawOutput`, `run_raw_spec` near `run_command`)
- Modify: `crates/unity-core/src/lib.rs` (export `RawOutput`, `run_raw_spec`, `toolchain`)
- Create: `crates/unity-core/src/toolchain/mod.rs`
- Create: `crates/unity-core/src/toolchain/identity.rs`
- Test: inline `#[cfg(test)]` modules in both new files and `runner.rs`

**Interfaces:**
- Produces: `pub struct RawOutput { pub stdout: String, pub stderr: String, pub exit_code: Option<i32> }`
- Produces: `pub fn run_raw_spec(spec: &CommandSpec, timeout: Duration) -> Result<RawOutput, UnityError>`
- Produces: `pub enum ToolKind { Unity, YouTrack, GitHub }` with `pub const ALL: [Self; 3]`, `pub fn program_name(self) -> &'static str`, and `pub fn index(self) -> usize`.
- Produces: `#[derive(Debug, Clone)] pub struct ToolIdentity { kind, installed, path: Option<String>, version: Option<String>, channel: Option<String>, detail: Option<String>, version_error: Option<UnityError> }`
- Produces: `#[derive(Debug, Clone)] pub enum ToolUpdate { UpToDate { latest: String, release_url: Option<String> }, Available { current: String, latest: String, release_url: Option<String> } }`
- Produces: `#[derive(Debug, Clone)] pub enum ToolAuth { NotConfigured, Accounts(Vec<ToolAccount>) }`, `#[derive(Debug, Clone)] pub struct ToolAccount { host, login, active, state: AuthState, detail: Option<String> }`, `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum AuthState { Authenticated, Stale, Expired, Invalid, NotConfigured }`.
- Produces: `#[derive(Debug, Clone)] pub struct ToolUpdatePlan { pub method: String, pub command: String, pub spec: Option<CommandSpec>, pub note: Option<String> }`.
- Produces: `pub struct ToolCli { pub name: &'static str }` with `pub fn resolve(&self) -> Option<PathBuf>` and `pub fn spec(&self, args: &[&str]) -> Result<CommandSpec, UnityError>`.
- Produces: `pub(crate) fn parse_youtrack_version(&str) -> Option<String>`, `pub(crate) fn parse_gh_version(&str) -> Option<String>`, `pub(crate) fn resolve_in_paths(name: &str, paths: &[PathBuf], pathext: &[String]) -> Option<PathBuf>`.

- [ ] **Step 1: Write failing runner tests**

Add to `runner.rs` tests:

```rust
#[test]
fn raw_runner_keeps_output_and_a_nonzero_exit() {
    #[cfg(unix)]
    let spec = CommandSpec::new("sh", svec(&["-c", "printf out; printf err >&2; exit 3"]));
    #[cfg(windows)]
    let spec = CommandSpec::new("cmd", svec(&["/C", "echo out & echo err 1>&2 & exit /b 3"]));
    let output = run_raw_spec(&spec, Duration::from_secs(5)).expect("child starts");
    assert_eq!(output.exit_code, Some(3));
    assert_eq!(output.stdout.trim(), "out");
    assert_eq!(output.stderr.trim(), "err");
}

#[test]
fn raw_runner_reports_a_missing_program() {
    let spec = CommandSpec::new("definitely-not-a-real-cli-xyz", vec![]);
    let error = run_raw_spec(&spec, Duration::from_secs(2)).unwrap_err();
    assert_eq!(error.code, "CLI_NOT_FOUND");
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p unity-core raw_runner -- --nocapture`
Expected: compile error, `run_raw_spec` and `RawOutput` not found.

- [ ] **Step 3: Implement `RawOutput` and `run_raw_spec`**

Use `run_command(spec, timeout)`, convert stdout/stderr with `String::from_utf8_lossy`, record a `trace::record("read", ...)` entry with the exit code, and return `Ok(RawOutput { .. })` for every exit code. Only spawn/timeout errors become `Err`.

- [ ] **Step 4: Write failing identity tests**

In `identity.rs`:

```rust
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
        parse_gh_version("gh version 2.106.0 (2026-11-25)\nhttps://github.com/cli/cli/releases/tag/v2.106.0"),
        Some("2.106.0".into())
    );
}

#[test]
fn resolution_checks_each_path_and_pathext() {
    let dir = std::env::temp_dir().join(format!("hub-tool-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("probe");
    std::fs::write(&file, b"x").unwrap();
    let found = resolve_in_paths("probe", &[dir.clone()], &[]);
    assert_eq!(found, Some(file));
    std::fs::remove_dir_all(&dir).unwrap();
}
```

- [ ] **Step 5: Run them to verify they fail**

Run: `cargo test -p unity-core toolchain::identity -- --nocapture`
Expected: compile error for the missing functions.

- [ ] **Step 6: Implement the shared types and resolution**

`ToolKind::program_name` returns `"unity"`, `"youtrack"`, `"gh"`. `resolve_in_paths` accepts an empty `pathext` and tries the name as-is; on Windows `ToolCli::resolve` passes `PATHEXT` entries. Reject directories and non-files. `ToolCli::spec` returns `UnityError::new("CLI_NOT_FOUND", ...)` when unresolved and otherwise `CommandSpec::new(path, args.iter().map(|s| s.to_string()).collect())` with `NO_COLOR=1`.

- [ ] **Step 7: Run the tests**

Run: `cargo test -p unity-core raw_runner toolchain::identity`
Expected: PASS.

- [ ] **Step 8: Commit**

```bash
git add crates/unity-core/src/runner.rs crates/unity-core/src/lib.rs crates/unity-core/src/toolchain
git commit -m "feat(toolchain): add raw runner and program resolution"
```

---

### Task 2: YouTrack adapter

**Files:**
- Create: `crates/unity-core/src/toolchain/youtrack.rs`
- Modify: `crates/unity-core/src/toolchain/mod.rs` (module + re-exports)
- Test: inline `#[cfg(test)]` module

**Interfaces:**
- Consumes: `ToolCli`, `run_raw_spec`, `ToolUpdate`, `ToolAuth`, `ToolAccount`, `AuthState`.
- Produces: `pub fn version(cli: &ToolCli) -> Result<String, UnityError>`
- Produces: `pub fn update(cli: &ToolCli) -> Result<ToolUpdate, UnityError>`
- Produces: `pub fn auth(cli: &ToolCli) -> Result<ToolAuth, UnityError>`
- Produces: `pub fn update_spec(cli: &ToolCli) -> Result<CommandSpec, UnityError>`
- Produces: `pub fn update_check_spec_at(program: &Path) -> CommandSpec`.
- Produces: `pub fn parse_update_json(stdout: &str) -> Result<ToolUpdate, UnityError>`, `pub fn parse_auth_json(stdout: &str) -> Result<ToolAuth, UnityError>`.

- [ ] **Step 1: Write failing parsing tests**

```rust
#[test]
fn update_json_maps_current_latest_and_release_url() {
    let update = parse_update_json(r#"{
        "currentVersion":"0.8.2","latestVersion":"1.1.0","updateAvailable":true,
        "upgradeCommand":"curl ... | bash","releaseUrl":"https://github.com/JetBrains/youtrack-cli/releases/tag/v1.1.0"
    }"#).unwrap();
    assert!(matches!(update, ToolUpdate::Available { ref current, ref latest, release_url: Some(_) } if current == "0.8.2" && latest == "1.1.0"));
}

#[test]
fn auth_json_keeps_every_instance_and_the_cli_status_text() {
    let auth = parse_auth_json(r#"[{"alias":"dustgames","url":"https://dustgames.youtrack.cloud","login":"Dusty","fullName":"Dusty","status":"authenticated","active":true},
        {"alias":"old","url":"https://old.example","login":"x","status":"invalid token: 401","active":false}]"#).unwrap();
    let ToolAuth::Accounts(accounts) = auth else { panic!("accounts") };
    assert_eq!(accounts.len(), 2);
    assert!(accounts[0].active);
    assert_eq!(accounts[1].state, AuthState::Invalid);
    assert_eq!(accounts[1].detail.as_deref(), Some("invalid token: 401"));
}

#[test]
fn empty_auth_json_is_not_configured() {
    assert!(matches!(parse_auth_json("[]").unwrap(), ToolAuth::NotConfigured));
}

#[test]
fn update_check_spec_never_includes_yes() {
    let spec = update_check_spec_at(Path::new("/tmp/youtrack"));
    assert_eq!(spec.args, svec(&["update", "--json"]));
}
```

Add `use std::path::Path;` and make `pub(crate) fn update_check_spec_at(program: &Path) -> CommandSpec` so the test does not depend on PATH.

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p unity-core toolchain::youtrack -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the adapter**

- `version`: run `-v`, 10 s, parse `parse_youtrack_version`; error code `YOUTRACK_VERSION_FAILED` when unparseable.
- `update`: run `update --json`, 20 s, parse. If `updateAvailable` is false return `UpToDate { latest, release_url }`, else `Available { current, latest, release_url }`.
- `auth`: run `auth status --json`, 20 s, parse the array. Map status text: starts with `authenticated` → `AuthState::Authenticated`; contains `invalid token` → `AuthState::Invalid`; contains `not configured` → `AuthState::NotConfigured` on that row; anything else → `AuthState::Invalid` with the original text in `detail`. Only an empty array returns the top-level `ToolAuth::NotConfigured`. Keep `alias` and `url` in `host` as `alias — url` (or just url when alias is empty).
- `update_spec`: `youtrack update --yes --json` for the apply path. The check spec is `update --json` only.
- A nonzero exit with empty stdout becomes a typed error carrying trimmed stderr and `exit_code`.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p unity-core toolchain::youtrack`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/unity-core/src/toolchain
git commit -m "feat(toolchain): add youtrack version auth and update adapter"
```

---

### Task 3: GitHub adapter and install-method detection

**Files:**
- Create: `crates/unity-core/src/toolchain/gh.rs`
- Modify: `crates/unity-core/src/toolchain/mod.rs`
- Test: inline `#[cfg(test)]` module

**Interfaces:**
- Produces: `pub fn version(cli: &ToolCli) -> Result<String, UnityError>`
- Produces: `pub fn auth(cli: &ToolCli) -> Result<ToolAuth, UnityError>`
- Produces: `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum GhInstallMethod { Homebrew, Scoop, WinGet, Chocolatey, Debian, Fedora, Arch, Alpine, Unknown }`
- Produces: `#[derive(Debug, Clone, Default)] pub struct ProbeResults { pub brew: bool, pub scoop: bool, pub winget: bool, pub choco: bool, pub dpkg: Option<String>, pub rpm: Option<String>, pub pacman: Option<String>, pub apk: Option<String> }`
- Produces: `pub fn classify_install_method(probes: &ProbeResults) -> GhInstallMethod`
- Produces: `pub fn update_plan(program: &Path, method: GhInstallMethod) -> ToolUpdatePlan`, `pub fn unknown_plan() -> ToolUpdatePlan`.
- Produces: `pub fn auth_spec_at(program: &Path) -> CommandSpec`, `pub fn version_spec_at(program: &Path) -> CommandSpec`, `pub fn parse_auth_json(stdout: &str) -> Result<ToolAuth, UnityError>`, `pub fn collect_probes(path: &Path) -> ProbeResults`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn auth_json_lists_hosts_and_ignores_the_masked_token() {
    let auth = parse_auth_json(r#"{"hosts":{"github.com":[
        {"state":"success","active":true,"host":"github.com","login":"arreme","token":"gho_secret","tokenSource":"keyring","scopes":"repo, read:org","gitProtocol":"ssh"}
    ]}}"#).unwrap();
    let ToolAuth::Accounts(accounts) = auth else { panic!("accounts") };
    assert_eq!(accounts[0].login, "arreme");
    assert_eq!(accounts[0].state, AuthState::Authenticated);
    assert!(accounts[0].detail.as_deref().unwrap().contains("keyring"));
    assert!(!accounts[0].detail.as_deref().unwrap().contains("gho_"));
}

#[test]
fn empty_hosts_is_not_configured() {
    assert!(matches!(parse_auth_json(r#"{"hosts":{}}"#).unwrap(), ToolAuth::NotConfigured));
}

#[test]
fn pacman_is_copy_only_and_brew_runs() {
    let probes = ProbeResults { pacman: Some("github-cli".into()), ..Default::default() };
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
    assert_eq!(version_spec_at(Path::new("/usr/bin/gh")).args, svec(&["--version"]));
    assert_eq!(
        auth_spec_at(Path::new("/usr/bin/gh")).args,
        svec(&["auth", "status", "--json", "hosts"])
    );
}
```

Add `use std::path::Path;`.

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test -p unity-core toolchain::gh -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the adapter**

- `version`: `gh --version`, 10 s, first line parsed by `parse_gh_version`. Set `NO_COLOR=1`, `GH_PROMPT_DISABLED=1`, and `GH_NO_UPDATE_NOTIFIER=1` on every gh spec.
- `auth`: `gh auth status --json hosts`, 20 s. The command prints the human line to stderr and exits 0 logged out on current versions; parse stdout JSON when present. An empty `hosts` map is `NotConfigured`. Map `state == "success"` to `Authenticated`, else `Invalid`; put `tokenSource`, `scopes`, and `gitProtocol` in `detail` separated by ` · `.
- `classify_install_method` order: Homebrew, Scoop, WinGet, Chocolatey, then Debian, Fedora, Arch, Alpine. Return the first match; `Unknown` otherwise.
- `update_plan`:
  - Homebrew: run `brew upgrade gh`.
  - Scoop: run `scoop update gh`.
  - WinGet: run `winget upgrade --id GitHub.cli --exact --silent --accept-source-agreements --accept-package-agreements`; note "Windows may ask for elevation."
  - Chocolatey: copy `choco upgrade gh -y`; note "Needs administrator rights."
  - Debian: copy `sudo apt install --only-upgrade gh`.
  - Fedora: copy `sudo dnf upgrade gh`.
  - Arch: copy `sudo pacman -S --needed github-cli`.
  - Alpine: copy `sudo apk upgrade github-cli`.
  - Unknown: copy `https://github.com/cli/cli#installation`; note "Your install method was not detected."
  - Every copy-only plan has `spec: None`. `command` is the exact copy text.
- `collect_probes(path)` runs only the commands for the current OS, each 10 s, and turns a successful match into `Some(...)`:
  - `brew list --versions gh`, `scoop which gh`, `winget list --id GitHub.cli --exact`, `choco list --local-only gh`
  - `dpkg-query -S <path>`, `rpm -qf <path>`, `pacman -Qo <path>`, `apk info -W <path>`
  - A missing probe executable is a clean `false`, never an error.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p unity-core toolchain::gh`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/unity-core/src/toolchain
git commit -m "feat(toolchain): add github auth and install method detection"
```

---

### Task 4: Version comparison and GitHub release fetching

**Files:**
- Create: `crates/unity-core/src/toolchain/version.rs`
- Create: `crates/unity-core/src/toolchain/github.rs`
- Modify: `crates/unity-core/src/toolchain/mod.rs`
- Test: inline `#[cfg(test)]` modules

**Interfaces:**
- Produces: `pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering`
- Produces: `pub fn is_newer(candidate: &str, current: &str) -> bool`
- Produces: `#[derive(Debug, Clone)] pub struct ReleaseMeta { pub version: String, pub tag: String, pub url: Option<String>, pub published_at: Option<String>, pub body: String }`
- Produces: `pub fn release_list_spec(gh: Option<&Path>, repo: &str, per_page: u32) -> Vec<CommandSpec>`, `pub fn fetch_releases(gh: Option<&Path>, repo: &str) -> Result<Vec<ReleaseMeta>, UnityError>`
- Produces: `#[derive(Debug, Clone)] pub struct ReleaseSelection { pub releases: Vec<ReleaseMeta>, pub latest_only: bool }` and `pub fn select_between(releases: Vec<ReleaseMeta>, current: &str, latest: &str) -> ReleaseSelection`
- Produces: `pub fn parse_release_list(json: &str) -> Result<Vec<ReleaseMeta>, UnityError>`
- Produces: `pub const CLI_REPO: &str = "cli/cli"; pub const YOUTRACK_REPO: &str = "JetBrains/youtrack-cli";`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn versions_compare_numerically_and_prereleases_sort_low() {
    assert!(is_newer("v1.1.0", "0.8.2"));
    assert!(is_newer("2.106.1", "2.106.0"));
    assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
    assert!(is_newer("1.0.0", "1.0.0-rc.1"));
}

#[test]
fn selection_keeps_every_release_between_installed_and_latest() {
    let releases = vec![
        release("v1.1.0"), release("v1.0.0"), release("v0.8.2"), release("v0.8.1"),
    ];
    let selected = select_between(releases, "0.8.2", "1.1.0");
    assert_eq!(selected.releases.iter().map(|r| r.version.as_str()).collect::<Vec<_>>(), vec!["1.1.0", "1.0.0"]);
    assert!(!selected.latest_only);
}

#[test]
fn release_list_spec_prefers_gh_then_curl() {
    let specs = release_list_spec(Some(Path::new("/usr/bin/gh")), "cli/cli", 30);
    assert_eq!(specs[0].args, svec(&["api", "repos/cli/cli/releases?per_page=30"]));
    assert!(specs[1].program.ends_with("curl"));
    assert!(specs[1].args.iter().any(|a| a.contains("/repos/cli/cli/releases?per_page=30")));
}
```

Add `use std::path::Path;` and a `fn release(tag: &str) -> ReleaseMeta` helper in the test module.

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-core toolchain::version toolchain::github -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the comparator**

Parse a leading `v`, split on `-`, compare up to three numeric components, missing components are 0. A prerelease sorts before the same release. Ignore build metadata after `+`. Return `Ordering::Equal` when both sides have no numeric prefix.

- [ ] **Step 4: Implement release fetching**

- `release_list_spec`: first `gh api repos/{repo}/releases?per_page={n}` when a path is supplied; always add `curl -fsSL --max-time 20 -H "Accept: application/vnd.github+json" -H "User-Agent: Unity-Rust-Hub" https://api.github.com/repos/{repo}/releases?per_page={n}`.
- `fetch_releases`: try each spec with a 20 s timeout; return the first parse that yields a non-empty list. If both fail, return the first typed error with a `GITHUB_RELEASES_FAILED` fallback.
- `parse_release_list` accepts an array; map `tag_name`, `html_url`, `published_at`, `body`. Version is the tag without a leading `v`. Ignore drafts. Keep prereleases; selection decides.
- `select_between`: keep releases whose version is newer than `current` and not newer than `latest`, newest first. If no release matches `latest` exactly, return the newest release only and let the caller mark `latest_only`.

- [ ] **Step 5: Run the tests**

Run: `cargo test -p unity-core toolchain::version toolchain::github`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/unity-core/src/toolchain
git commit -m "feat(toolchain): fetch github releases between versions"
```

---

### Task 5: Release-note parser and strict breaking detection

**Files:**
- Create: `crates/unity-core/src/toolchain/notes.rs`
- Modify: `crates/unity-core/src/changelog.rs` (make `clean_inline` `pub(crate)`)
- Modify: `crates/unity-core/src/toolchain/mod.rs`
- Test: inline `#[cfg(test)]` module

**Interfaces:**
- Produces: `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ReleaseStyle { Unity, GitHub }`
- Produces: `#[derive(Debug, Clone)] pub struct NoteSection { pub title: String, pub entries: Vec<String> }`
- Produces: `#[derive(Debug, Clone)] pub struct BreakingNote { pub text: String, pub reason: String, pub section: String }`
- Produces: `#[derive(Debug, Clone, Default)] pub struct ParsedNotes { pub sections: Vec<NoteSection>, pub breaking: Vec<BreakingNote> }`
- Produces: `pub fn parse_notes(style: ReleaseStyle, markdown: &str) -> ParsedNotes`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn github_prose_and_numbered_security_items_become_entries() {
    let notes = parse_notes(ReleaseStyle::GitHub, "## Security\n\nSeven issues were fixed.\n\n1. The check missed C1 controls.\n2. Logging could print controls.\n");
    assert_eq!(notes.sections[0].title, "Security");
    assert!(notes.sections[0].entries.iter().any(|e| e.contains("Seven issues")));
    assert!(notes.sections[0].entries.iter().any(|e| e.contains("C1 controls")));
}

#[test]
fn fenced_headings_and_bullets_are_ignored() {
    let notes = parse_notes(ReleaseStyle::GitHub, "## Usage\n\n```\n# Not a heading\n- not an entry\n```\n");
    assert_eq!(notes.sections.len(), 1);
    assert!(notes.sections[0].entries.is_empty());
}

#[test]
fn explicit_breaking_section_is_flagged() {
    let notes = parse_notes(ReleaseStyle::GitHub, "## Breaking changes\n\n- The auth flag is renamed.\n");
    assert_eq!(notes.breaking.len(), 1);
    assert_eq!(notes.breaking[0].reason, "section marked breaking");
}

#[test]
fn chore_removal_is_not_breaking() {
    let notes = parse_notes(ReleaseStyle::GitHub, "## What's Changed\n\n- chore: remove the unused .teamcity.yml by @x\n");
    assert!(notes.breaking.is_empty());
}

#[test]
fn unity_profile_keeps_removal_wording() {
    let notes = parse_notes(ReleaseStyle::Unity, "## Removed\n\n- **Breaking:** `unity close` now exits 11.\n");
    assert_eq!(notes.breaking.len(), 1);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-core toolchain::notes -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the GitHub parser**

Walk lines once. Toggle fenced state on lines whose trimmed form starts with ``` or ~~~; ignore everything inside. Outside fences:

- A line starting with `#` starts a section; strip leading `#` and spaces for the title.
- A line starting with `- `, `* `, `+ ` starts an entry.
- A line starting with `<digits>.` or `<digits>)` starts an entry.
- A non-empty prose line appends to the current entry, or starts one when there is none.
- A blank line ends the current entry.
- Clean each entry with `changelog::clean_inline` (made `pub(crate)`).
- Drop empty entries. If no section exists, create "Release notes".

Strict breaking rule: an entry is breaking only when the cleaned text starts with `breaking:`/`breaking change` (case-insensitive), or its section title contains `breaking`. Reason is `explicitly marked breaking` or `section marked breaking`. No removal/rename heuristic.

- [ ] **Step 4: Implement the Unity profile**

Call `changelog::parse_changelog(markdown)`; map sections and entries; map its `breaking_changes` directly to `BreakingNote`. Keep behavior unchanged.

- [ ] **Step 5: Run the tests**

Run: `cargo test -p unity-core toolchain::notes`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/unity-core/src/toolchain crates/unity-core/src/changelog.rs
git commit -m "feat(toolchain): add github release note parser"
```

---

### Task 6: Unity adapter, Toolchain facade, and update plans

**Files:**
- Create: `crates/unity-core/src/toolchain/unity.rs`
- Modify: `crates/unity-core/src/toolchain/mod.rs`
- Test: inline `#[cfg(test)]` module and exact-spec tests

**Interfaces:**
- Produces: `pub struct Toolchain { .. }` with `pub fn new(unity: UnityCli) -> Self` and `#[derive(Clone)]`.
- Produces: `Toolchain::identity(&self, kind) -> ToolIdentity`, `auth(&self, kind) -> Result<ToolAuth, UnityError>`, `update(&self, kind) -> Result<ToolUpdate, UnityError>`, `release_notes(&self, kind, current: &str, latest: &str, channel: Option<&str>) -> Result<ToolReleaseSet, UnityError>`, `update_plan(&self, kind, current: &str, latest: &str, channel: Option<&str>) -> ToolUpdatePlan`.
- Produces: `#[derive(Debug, Clone)] pub struct ToolRelease { pub version, tag, url: Option<String>, published_at: Option<String>, notes: String, parsed: ParsedNotes }`, `#[derive(Debug, Clone)] pub struct ToolReleaseSet { pub releases: Vec<ToolRelease>, pub latest_only: bool }`.

- [ ] **Step 1: Write failing facade tests**

```rust
#[test]
fn unity_apply_spec_is_exact() {
    let unity = UnityCli::new();
    let toolchain = Toolchain::new(unity);
    let plan = toolchain.update_plan(ToolKind::Unity, "1.2.0", "1.3.0", Some("stable"));
    let spec = plan.spec.expect("unity runs user-space");
    assert_eq!(spec.args[0], "self-update");
    assert!(spec.args.iter().any(|a| a == "--yes"));
    assert!(spec.args.windows(2).any(|w| w[0] == "--target" && w[1] == "1.3.0"));
    assert!(spec.args.windows(2).any(|w| w[0] == "--channel" && w[1] == "stable"));
}

#[test]
fn youtrack_apply_spec_runs_update_yes_json() {
    let toolchain = Toolchain::new(UnityCli::new());
    let plan = toolchain.update_plan(ToolKind::YouTrack, "0.8.2", "1.1.0", None);
    let spec = plan.spec.expect("youtrack runs its own updater");
    assert_eq!(spec.args, svec(&["update", "--yes", "--json"]));
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-core toolchain::unity -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the Unity mapping**

- `identity` for Unity: `self.unity.status()` → `installed`, `path`, `version.version`, `version.channel`, `path_source` as `detail`, `status.error` as `version_error`.
- `identity` for YouTrack/GitHub: resolve `ToolCli { name }`; unresolved → `installed: false`; resolved → path, then `youtrack::version` / `gh::version` (10 s). A version failure goes into `version_error` and does not make the tool missing.
- `auth` for Unity: `self.unity.auth_status()`; logged in → one `ToolAccount { host: "Unity", login: name/email, active: true, state: Authenticated or Stale, detail: credential source }`; logged out → `NotConfigured`.
- `auth` for YouTrack/GitHub: delegate to `youtrack::auth` / `gh::auth` with the resolved `ToolCli`.
- `update`: Unity uses the channel from `identity` and `self.unity.self_update_check_on(channel)`; `UpToDate` when `update_available` is false, else `Available` with `release_url: None`. YouTrack delegates to `youtrack::update`. GitHub calls `github::fetch_releases` for `cli/cli`, takes the newest entry, and returns `UpToDate`/`Available` with that release's URL; no releases is a `GITHUB_RELEASES_FAILED` error.
- `release_notes` for Unity: `self.unity.self_update_changelog(Some(latest), channel)`; one `ToolRelease { version: raw.version, tag: latest, url: None, published_at: None, notes: raw.changelog, parsed: parse_notes(ReleaseStyle::Unity, ...) }`. Mark `latest_only: false` because Unity returns exactly one target note, not a fallback.
- `release_notes` for YouTrack/GitHub: `github::fetch_releases` for the repo, `select_between`; map each body with `parse_notes(ReleaseStyle::GitHub, ...)`; pass `selection.latest_only` through.
- `update_plan` for Unity: `self.unity.self_update_apply_spec(Some(latest), channel)`, method `unity self-update`, command `spec.display()`, spec `Some`. If the spec cannot be built, return a copy-only plan with `unity self-update --yes --target <latest>` and the error text in `note`.
- `update_plan` for YouTrack: `youtrack::update_spec(&ToolCli { name: "youtrack" })`, method `youtrack update`, spec `Some`.
- `update_plan` for GitHub: resolve the path, collect probes, classify, return `gh::update_plan(path, method)`. If `gh` is unresolved, return `gh::unknown_plan()`; never panic.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p unity-core toolchain`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/unity-core/src/toolchain crates/unity-core/src/lib.rs
git commit -m "feat(toolchain): add unity adapter and facade"
```

---

### Task 7: Model contract — page, cards, modal, actions

**Files:**
- Modify: `crates/unity-hub-model/src/view.rs`
- Modify: `crates/unity-hub-model/src/action.rs`
- Test: inline `#[cfg(test)]` module in `view.rs`

**Interfaces:**
- Produces: `pub enum ToolId { Unity, YouTrack, GitHub }` (derive `Debug, Clone, Copy, PartialEq, Eq, Hash`), `pub const ALL: [Self; 3]`.
- Produces: `Page::Toolchain`, `PageVm::Toolchain(ToolchainVm)`, `ModalVm::ToolUpdate(Box<ToolUpdateModalVm>)`.
- Produces: `ToolchainVm { tools: Vec<ToolCardVm>, installed: usize, updates: usize, auth_attention: usize, job_running: bool }`.
- Produces: `ToolCardVm { id, name, summary, identity: LoadState<ToolIdentityVm>, update: ToolUpdateVm, auth: ToolAuthVm, release_url: Option<String>, install_command: Option<String>, sign_in_command: String }`.
- Produces: `ToolIdentityVm { installed, path, version, channel, detail, version_error: Option<UiError> }`, `ToolUpdateVm { state: LoadState<ToolUpdateInfoVm>, can_review: bool, review_label: String }`, `ToolUpdateInfoVm::{UpToDate { latest, release_url }, Available { current, latest, release_url }}`, `ToolAuthVm { state: LoadState<ToolAuthInfoVm> }`, `ToolAuthInfoVm { configured, accounts: Vec<ToolAuthRowVm> }`, `ToolAuthRowVm { host, login, active, status, tone, detail }`.
- Produces: `ToolUpdateModalVm { tool, name, current, target, notes: LoadState<ToolNotesVm>, method: Option<String>, command: Option<String>, command_kind: ToolCommandKindVm, command_note: Option<String>, release_url: Option<String>, can_apply: bool, blocked_reason: Option<String>, job_running: bool }`.
- Produces: `ToolNotesVm { releases: Vec<ToolReleaseNotesVm>, latest_only: bool, breaking_count: usize }`, `ToolReleaseNotesVm { version, published_at, url, sections: Vec<ToolNoteSectionVm>, breaking: Vec<ToolBreakingVm>, raw, parse_empty }`, `ToolNoteSectionVm { title, entries }`, `ToolBreakingVm { text, reason, section }`, `ToolCommandKindVm::{Run, Copy}`.
- Produces actions: `RefreshToolchain`, `ReviewToolUpdate(ToolId)`, `ApplyToolUpdate(ToolId)`, `CopyToolUpdateCommand(ToolId)`, `CloseToolUpdate`.

- [ ] **Step 1: Write failing model tests**

```rust
#[test]
fn toolchain_is_in_page_all_after_overview() {
    assert_eq!(Page::ALL.len(), 10);
    assert_eq!(Page::ALL[0], Page::Overview);
    assert_eq!(Page::ALL[1], Page::Toolchain);
}

#[test]
fn tool_actions_clone_with_stable_ids() {
    let action = UiAction::ReviewToolUpdate(ToolId::GitHub);
    let cloned = action.clone();
    assert!(matches!(cloned, UiAction::ReviewToolUpdate(ToolId::GitHub)));
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-hub-model toolchain -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Add the types and actions**

Add the page variant to `Page`, `Page::ALL`, `PageVm`, and the action enum. Keep every card field owned (String, Vec) so the UI never needs a controller type. `LoadState` and `UiError` are already in the model. Run `grep -rn "Page::ALL.len\|9 destinations" crates docs README.md` and update any assertion or text that still assumes nine destinations.

- [ ] **Step 4: Run the model tests**

Run: `cargo test -p unity-hub-model`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/unity-hub-model
git commit -m "feat(toolchain): add toolchain page contract"
```

---

### Task 8: Controller reads, retries, and view mapping

**Files:**
- Modify: `crates/unity-hub-controller/src/app.rs`
- Test: inline `#[cfg(test)]` module in `app.rs`

**Interfaces:**
- Consumes: `Toolchain`, `ToolKind`, `ToolIdentity`, `ToolAuth`, `ToolUpdate`, `ToolId`, the Task 7 view models.
- Produces: `pub enum ReadKind::{ToolIdentity(ToolId), ToolNetwork(ToolId)}` with static ids `read:tool-identity-unity`, `read:tool-network-unity`, and the same for youtrack/github.
- Produces: `RetryRequest::Read(ReadKind)` support and `Message::{ToolIdentityLoaded, ToolNetworkLoaded, ReviewToolUpdate, ...}`.
- Produces: `App::toolchain_vm(&self) -> ToolchainVm`, `fn kind_of(id: ToolId) -> ToolKind`, `load_toolchain(&mut self, force: bool) -> Task<Message>`, and `load_tool_status(&mut self, tool: ToolId) -> Task<Message>`.

**State to add:**
```rust
toolchain: Toolchain,
tool_identity: [Loadable<ToolIdentity>; 3],
tool_network: [ToolNetworkState; 3], // { auth: Loadable<ToolAuth>, update: Loadable<ToolUpdate>, loading: bool }
tool_notes_cache: HashMap<(ToolId, String), ToolReleaseSet>,
```

- [ ] **Step 1: Write failing controller tests**

```rust
#[test]
fn navigating_to_toolchain_starts_identity_and_network_reads() {
    let (mut app, _) = App::boot();
    app.page = Page::Toolchain;
    let _ = app.update(Message::Navigate(Page::Toolchain));
    assert!(app.tool_identity.iter().all(|read| read.loading));
    assert!(app.tool_network.iter().all(|read| read.loading));
}

#[test]
fn one_missing_tool_does_not_blank_the_other_cards() {
    let (mut app, _) = App::boot();
    app.page = Page::Toolchain;
    let _ = app.update(Message::ToolIdentityLoaded(ToolId::Unity, Ok(installed("unity", "1.3.0"))));
    let _ = app.update(Message::ToolIdentityLoaded(ToolId::YouTrack, Ok(missing())));
    let _ = app.update(Message::ToolIdentityLoaded(ToolId::GitHub, Ok(installed("gh", "2.106.0"))));
    let PageVm::Toolchain(vm) = app.view_model().page else { panic!("page") };
    assert_eq!(vm.tools.len(), 3);
    assert!(vm.tools[0].identity.data().unwrap().installed);
    assert!(!vm.tools[1].identity.data().unwrap().installed);
    assert!(vm.tools[2].identity.data().unwrap().installed);
}

#[test]
fn auth_failure_keeps_the_update_row() {
    let (mut app, _) = App::boot();
    app.page = Page::Toolchain;
    let _ = app.update(Message::ToolNetworkLoaded(
        ToolId::GitHub,
        Ok(ToolNetworkRead {
            auth: Err(UnityError::new("AUTH_FAILED", "no keyring")),
            update: Ok(ToolUpdate::Available { current: "2.106.0".into(), latest: "2.106.1".into(), release_url: Some("u".into()) }),
        }),
    ));
    let PageVm::Toolchain(vm) = app.view_model().page else { panic!("page") };
    assert!(vm.tools[2].update.state.data().is_some());
    assert!(vm.tools[2].auth.state.error().is_some());
}
```

Add the `installed`/`missing` helpers in the test module.

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-hub-controller navigating_to_toolchain -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Add state, messages, and read loaders**

- In `App::boot`, `toolchain: Toolchain::new(cli.clone())`, arrays with `std::array::from_fn(|_| Loadable::default())`, and an empty cache. Give `ToolNetworkState` a manual `Default` so the array initializer stays one expression. Add `pending_tool_update: None` here too.
- Add `ToolNetworkRead { auth: Result<ToolAuth, UnityError>, update: Result<ToolUpdate, UnityError> }` private to the controller.
- `load_toolchain(force)`: queue identity tasks first, then network tasks for all three tools.
- `load_tool_status(tool)`: start that one tool's identity and network reads if they should start. Use it from the page refresh and from the post-update hook.
- `load_tool_identity` and `load_tool_network` use `run_blocking` and `Task::perform`.
- `Message::ToolIdentityLoaded(tool, result)`: `succeeded`/`failed` + `note_read_failed`. `Message::ToolNetworkLoaded(tool, result)`: apply auth and update independently; clear the retry only when both succeed; set `loading = false`.
- `ReadKind::id`: add nested matches returning static strings. Add `RetryRequest` handling in the retry dispatch: identity/network re-run that tool's loader.
- Add `kind_of` mapping `ToolId::{Unity,YouTrack,GitHub} -> ToolKind` and use it in every loader.
- Add `ensure_page(Page::Toolchain) => self.load_toolchain(false)` and `refresh_page` arm.
- Add `view_model` arm and `toolchain_vm`.

- [ ] **Step 4: Map the cards**

- `identity`: map `Loadable<ToolIdentity>` to `LoadState<ToolIdentityVm>`; `previous` is the last good value; `version_error` maps through `ui_error`.
- `update`: `Loadable<ToolUpdate>` → `ToolUpdateInfoVm`; `can_review` true when data exists and no job is running; label "Review update" for Available, "Review latest notes" for UpToDate.
- `auth`: `Loadable<ToolAuth>` → `ToolAuthInfoVm`; tone mapping: Authenticated→Success, Stale→Warning, Expired/Invalid→Danger, NotConfigured→Neutral.
- Counts: installed tools, update-available tools, any auth row with Warning/Danger.
- Commands: `install_command` for a missing tool is the per-tool install hint (Unity: install from Overview; YouTrack: `curl -fsSL https://jb.gg/youtrack-cli/install | bash`; GitHub: `https://github.com/cli/cli#installation`); `sign_in_command` is `unity auth login`, `youtrack auth login`, `gh auth login`.

- [ ] **Step 5: Run the controller tests**

Run: `cargo test -p unity-hub-controller toolchain`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/unity-hub-controller/src/app.rs
git commit -m "feat(toolchain): load and map tool status"
```

---

### Task 9: Controller update review, notes cache, and jobs

**Files:**
- Modify: `crates/unity-hub-controller/src/app.rs`
- Test: inline tests in `app.rs`

**Interfaces:**
- Consumes: `Toolchain::release_notes`, `Toolchain::update_plan`, `ToolReleaseSet`, `ToolUpdatePlan`, `start_job`, `handle_finished_job`.
- Produces: `Modal::ToolUpdate(Box<ToolUpdateState>)` with `{ tool, current, target, channel, notes: Loadable<ToolReleaseSet>, plan: Option<ToolUpdatePlan>, plan_loading: bool }`.
- Produces: `RetryRequest::ToolNotes { tool: ToolId, current: String, target: String, channel: Option<String> }`.
- Produces: `ToolUpdateRead { notes: Result<ToolReleaseSet, UnityError>, plan: ToolUpdatePlan }`.
- Produces: `pending_tool_update: Option<(ToolId, String)>` on `App`.
- Produces: job kinds `tool-update-unity`, `tool-update-youtrack`, `tool-update-gh`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn review_opens_the_modal_and_loads_notes() {
    let (mut app, _) = App::boot();
    seed_available(&mut app, ToolId::GitHub, "2.106.0", "2.106.1");
    let _ = app.update(Message::ReviewToolUpdate(ToolId::GitHub));
    assert!(matches!(app.modal, Modal::ToolUpdate(_)));
    let modal = app.modal_vm().expect("modal");
    let ModalVm::ToolUpdate(vm) = modal else { panic!("tool modal") };
    assert!(vm.notes.is_loading());
    assert!(!vm.can_apply);
}

#[test]
fn copy_only_plan_never_starts_a_job() {
    let (mut app, _) = App::boot();
    open_modal_with_plan(&mut app, ToolId::GitHub, plan_copy_only());
    let task = app.update(Message::ApplyToolUpdate(ToolId::GitHub));
    drop(task);
    assert!(app.active_job.is_none());
    assert!(app.notice.is_some());
}

#[test]
fn apply_is_blocked_until_notes_load() {
    let (mut app, _) = App::boot();
    open_modal_with_plan(&mut app, ToolId::Unity, plan_run());
    let task = app.update(Message::ApplyToolUpdate(ToolId::Unity));
    drop(task);
    assert!(app.active_job.is_none());
}

#[test]
fn successful_tool_update_closes_the_modal_and_refreshes_that_tool() {
    let (mut app, _) = App::boot();
    open_modal_with_plan(&mut app, ToolId::YouTrack, plan_run());
    let _ = app.update(Message::ToolNotesLoaded(ToolId::YouTrack, Ok(ToolUpdateRead {
        notes: Ok(release_set("1.1.0")),
        plan: plan_run(),
    })));
    let _ = app.update(Message::ApplyToolUpdate(ToolId::YouTrack));
    assert!(app.active_job.is_some());
    let _ = app.handle_finished_job("tool-update-youtrack".into(), JobState::Succeeded, None, None);
    assert!(matches!(app.modal, Modal::None));
    assert!(app.tool_identity[ToolId::YouTrack.index()].loading);
}
```

Add the test helpers `seed_available`, `open_modal_with_plan`, `plan_copy_only`, `plan_run`, `release_set`.

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-hub-controller copy_only_plan -- --nocapture`
Expected: compile error.

- [ ] **Step 3: Implement the modal load**

- `ReviewToolUpdate(tool)`: read current/latest/channel from `tool_identity` and `tool_network`; if missing, do nothing. Set `Modal::ToolUpdate` with `notes.begin()`, `plan: None`, `plan_loading: true`.
- `load_tool_update(tool, current, target, channel)`: check `tool_notes_cache` for `(tool, target)`; if present, use it and compute the plan synchronously. Otherwise run one `run_blocking` task that returns `ToolUpdateRead { notes, plan }`; the notes result is kept even when it fails, and the plan is always computed.
- `Message::ToolNotesLoaded(tool, result)`: store notes in the modal and the cache when Ok; store the plan; clear `plan_loading`; on outer error fail the notes state and insert `RetryRequest::ToolNotes { .. }`.
- On `RefreshToolchain`/page refresh, clear the cache.

- [ ] **Step 4: Implement apply and post-job**

- `ApplyToolUpdate(tool)`: verify `Modal::ToolUpdate` matches, `job_running` is false, `notes.data()` exists, and `plan.spec` is `Some`. Start `tool-update-{tool}` with the spec. Copy-only or blocked plans produce a notice and start nothing.
- `CopyToolUpdateCommand(tool)`: copy the modal's `plan.command` via the existing clipboard path and show the success notice.
- In `handle_finished_job`, add the three kinds: on success close the modal and call `load_tool_status(tool)`; on failure keep the modal open and leave the error to the job card. Add `pending_tool_update: Option<(ToolId, String)>`; set it before starting, and in `ToolIdentityLoaded` compare the old and new version. If the job succeeded but the version did not change (YouTrack), push an Info notification: "The CLI reported no version change. Check the job log for its upgrade instructions." Clear the pending value in both cases.
- After a Unity update, also refresh the Overview status so the sidebar badge stays accurate.

- [ ] **Step 5: Build the modal VM**

Map `ToolReleaseSet` to `ToolNotesVm`: each release's parsed sections and breaking notes, `breaking_count` aggregated, `latest_only` passed through, `parse_empty` true when sections are empty and raw is non-empty. `can_apply` is false while `job_running`, notes are loading/failed, or the plan has no spec. `blocked_reason` names the exact reason. `command_kind` is Run when `spec.is_some()`, Copy otherwise.

- [ ] **Step 6: Run the controller tests**

Run: `cargo test -p unity-hub-controller toolchain`
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add crates/unity-hub-controller/src/app.rs
git commit -m "feat(toolchain): review release notes and run safe updates"
```

---

### Task 10: Toolchain page UI, sidebar, and card fixtures

**Files:**
- Create: `crates/unity-hub-ui/src/pages/toolchain.rs`
- Modify: `crates/unity-hub-ui/src/pages/mod.rs`
- Modify: `crates/unity-hub-ui/src/shell.rs` (label, icon, nav order)
- Modify: `crates/unity-hub-ui/src/fixtures.rs`
- Test: existing `every_fixture_renders` plus a new fixture test

**Interfaces:**
- Consumes: `ToolchainVm`, `ToolCardVm`, `LoadState`, `ToolId`, `UiAction`.
- Produces: `pub fn view(vm: &ToolchainVm) -> Element<'_, UiAction>`.
- Produces fixtures: `Toolchain · three tools`, `Toolchain · one missing`, `Toolchain · update available`, `Toolchain · auth attention`, `Toolchain · loading`, `Toolchain · load error`.

- [ ] **Step 1: Add failing fixture tests**

In `fixtures.rs` tests:

```rust
#[test]
fn toolchain_fixtures_cover_the_three_cards_and_states() {
    let names: Vec<_> = all().into_iter().map(|f| f.name).collect();
    for name in ["Toolchain · three tools", "Toolchain · one missing", "Toolchain · update available"] {
        assert!(names.iter().any(|n| n == name), "missing {name}");
    }
}

#[test]
fn toolchain_fixture_has_three_tools() {
    let vm = fixture("Toolchain · three tools");
    let PageVm::Toolchain(page) = vm.page else { panic!("toolchain") };
    assert_eq!(page.tools.len(), 3);
    assert_eq!(page.tools[0].id, ToolId::Unity);
    assert_eq!(page.tools[2].id, ToolId::GitHub);
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-hub-ui toolchain -- --nocapture`
Expected: compile error / missing fixtures.

- [ ] **Step 3: Build the page**

- Header: `page_header("Toolchain", "Version, updates, and sign-in state for the CLIs this Hub drives.", Some(refresh_button()))`.
- Summary: `stat_strip` with installed, updates, auth attention.
- Three `card_with(tool.name, trailing_badges, body)` cards in one column, each full width.
- Card header: name + summary, version badge (or "Not installed"), `status_label`.
- Detail grid: `detail_column("Version", ...)`, `detail_mono("Path", ...)`, update row, sign-in rows.
- Identity states: `LoadState::Idle/Loading` → `loading("Reading version…")`; `Failed` → `error_text`; `Ready` → details. A missing tool shows `empty("Not installed", install hint)` and a Copy install command button.
- Update row: UpToDate badge; Available badge + latest; `button("Review update")` emitting `UiAction::ReviewToolUpdate(id)`; failure text + retry.
- Auth row: one line per account/host with `status_label`, login, detail; no accounts → "Not signed in" + copy sign-in command.
- Use only `components.rs` vocabulary and tokens; no literal colors.

- [ ] **Step 4: Register the page**

- `pages/mod.rs`: `pub mod toolchain;` and `PageVm::Toolchain(vm) => toolchain::view(vm)`.
- `shell.rs`: label "Toolchain", icon `icons::TERMINAL`, order after Overview. Update the `page_icon` and `page_label` matches.
- `Page::ALL` already controls the sidebar.

- [ ] **Step 5: Add the fixtures**

Build `ToolchainVm` values directly; no CLI calls. Cover: all up to date with signed-in accounts; one missing YouTrack; GitHub update available; YouTrack auth invalid; loading identity/network; identity error.

- [ ] **Step 6: Run the UI tests**

Run: `cargo test -p unity-hub-ui`
Expected: PASS, including `every_fixture_renders`.

- [ ] **Step 7: Commit**

```bash
git add crates/unity-hub-ui
git commit -m "feat(toolchain): add toolchain page and fixtures"
```

---

### Task 11: Update modal UI and fixtures

**Files:**
- Modify: `crates/unity-hub-ui/src/modals.rs`
- Modify: `crates/unity-hub-ui/src/fixtures.rs`
- Test: fixture render test

**Interfaces:**
- Consumes: `ToolUpdateModalVm`, `ToolNotesVm`, `ToolReleaseNotesVm`, `ToolBreakingVm`, `ToolCommandKindVm`.
- Produces: `ModalVm::ToolUpdate(vm) => tool_update_modal(vm)` in `modals::view`.

- [ ] **Step 1: Add failing modal fixtures**

```rust
#[test]
fn tool_update_fixtures_cover_breaking_copy_only_and_errors() {
    let names: Vec<_> = all().into_iter().map(|f| f.name).collect();
    for name in [
        "Toolchain update · breaking changes",
        "Toolchain update · copy-only method",
        "Toolchain update · notes error",
        "Toolchain update · raw fallback",
    ] {
        assert!(names.iter().any(|n| n == name), "missing {name}");
    }
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p unity-hub-ui tool_update -- --nocapture`
Expected: missing fixtures.

- [ ] **Step 3: Build the modal**

- Use `dialog_sized(760.0, ...)` because notes are wide.
- Title: tool name; subtitle: `current → target` and the release source.
- Body:
  - Loading: `loading("Reading release notes…")`.
  - Error: `error_text` + Retry (re-emit `ReviewToolUpdate(tool)`) + "Open release page" when a URL exists.
  - Ready: a danger `notice` when `breaking_count > 0`, listing each `ToolBreakingVm` with its reason; then one section group per release with sections and entries; if `parse_empty`, show the raw body in `mono_wrapping` inside `scroll`. A quiet line when notes have no breaking changes.
  - Method and exact command preview, with `CopyToolUpdateCommand(tool)` when copy-only.
- Footer: Cancel (`CloseToolUpdate`), `OpenExternalUrl(url)` when present, primary `Update` (`ApplyToolUpdate`) when `can_apply`; otherwise the disabled primary plus `blocked_reason` in a hint.
- No new colors or spacing literals.

- [ ] **Step 4: Add the fixtures**

Cover breaking changes, copy-only (pacman) with a sudo command, notes error with a release URL, raw fallback with empty parsed sections, and a job running (Apply disabled).

- [ ] **Step 5: Run the UI tests**

Run: `cargo test -p unity-hub-ui`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/unity-hub-ui
git commit -m "feat(toolchain): add update review modal"
```

---

### Task 12: Documentation and full verification

**Files:**
- Modify: `README.md`
- Modify: `docs/design/contract.md`

- [ ] **Step 1: Update the docs**

- README Features: add a **Toolchain** bullet describing the three cards, safe updates, auth, release notes, and breaking-change review.
- `docs/design/contract.md`: change "9 destinations" to ten and add Toolchain after Overview; add the toolchain page states, the update modal states, and the new actions to the inventory.

- [ ] **Step 2: Run the full gates**

```bash
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p unity-hub
```

Expected: all pass. If clippy flags the large Toolchain enum variants, follow the existing `#[allow(clippy::large_enum_variant)]` pattern in `view.rs`. If `cargo fmt` changed files, include them in a separate `style(toolchain): format` commit so the docs commit stays docs-only.

- [ ] **Step 3: Manual read-only smoke (optional, developer machine)**

With the installed CLIs, open Toolchain and confirm:

- Unity 1.3.0, YouTrack 0.8.2, gh 2.106.0 are detected.
- YouTrack reports 1.1.0 available and shows 1.0.0 + 1.1.0 notes.
- gh reports 2.106.1 available; its notes render under "What's Changed".
- This machine's gh is Arch-owned: the review shows `sudo pacman -S --needed github-cli` and no Update button.

- [ ] **Step 4: Commit**

```bash
git add README.md docs/design/contract.md
git commit -m "docs(toolchain): document the toolchain page"
```