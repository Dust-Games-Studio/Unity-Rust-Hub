# Unity Rust Hub v0.5.1 changes — design

Date: 2026-12-16
Status: approved

## Intent

A batch of fixes and screen changes for release v0.5.1:

1. Move the Skills screen from the Unity CLI's skill installer to GitHub CLI
   `gh skill`, warn about skills that are not backed by a GitHub repository, and
   add a copyable export command that reinstalls GitHub-backed skills elsewhere.
2. Remove the top-of-window status/toast strip now that the notification rail
   exists; present transient notifications as a bottom-right popup that expires.
3. Fix UI pill bugs: the unread-number badge is not optically centred, and
   template row/template-card hover bubbles use the giant button-pill radius.
4. Remove the Overview (Home) screen and make Projects the default screen.
   Migrate all Unity CLI details and update/rollback options into the Unity
   card on the Toolchain screen. Show a yellow circle on the Toolchain nav item
   when any tool update is available.
5. Show the Hub's spawned subprocess tree in the Processes screen so the
   parent/child hierarchy visible in the system monitor is legible in-app.
6. Fix the window icon on Wayland by giving the window the desktop file's
   application id.

## Goals

- Skills screen reads/installs/updates through `gh skill` only; no Unity skill
  commands remain in the UI or adapter.
- Installed skills with no parseable GitHub source are visibly flagged and
  excluded from export with an explanation.
- Export produces one copyable command block containing exact
  `gh skill install` commands for every GitHub-backed installed skill, preserving
  skill, version, scope, and one applicable agent host.
- Notifications remain in the rail; transient toasts no longer shift page
  layout and disappear automatically (including standalone notices).
- Toolchain is the single home for Unity CLI identity, update flow, sign-in,
  and license information. Overview is gone; boot lands on Projects.
- Toolchain's sidebar item shows a yellow dot while any tool reports an update.
- Processes shows both connected Editors (existing behaviour) and a live tree
  of this app and its descendants, refreshed on the page tick.
- Linux window application id is `unity-rust-hub`, matching the desktop file and
  packaged icon.

## Non-goals

- Installing or authenticating `gh` from the Skills screen. If `gh` is missing,
  the screen shows the normal actionable error.
- Editing or authoring skill files in-app. Export is a command block, not a
  generated archive or saved file.
- Replacing the Unity CLI's own subprocess lifecycle or killing detached
  processes. The process tree is read-only.
- Interactive sign-in UI beyond the copyable sign-in command on Toolchain.
- Changing notification deduplication semantics or the rail layout.
- New package dependencies.

## Constraints

- Layer rules from `AGENTS.md`: `unity-core` owns commands and parsing,
  `unity-hub-model` owns pure view/action types, controller maps state, UI
  renders components. No UI code sees `UnityError`, raw JSON, or argv.
- Every `gh` command goes through `CommandSpec` (argv only, never a shell) and
  child processes use `process::hidden` / `ToolCli` conventions. Long-running
  install/update actions run through `JobManager` and disable mutation controls
  while a job runs.
- `gh skill` is preview CLI surface: parse every field defensively with defaults
  and never invent missing values.
- Token validation stays in `unity-core/src/versions.rs`: repo slugs, skill
  tokens, versions, agents, and scopes are validated before reaching argv.
- Existing tests and fixtures stay green; every new screen/state gets fixtures
  and `docs/design/contract.md` + README updates.
- The app must compile on Linux, macOS, and Windows (the Wayland app-id code is
  behind cfg(linux)).

## Approaches considered

### Skills backend

- **A. New `gh_skill` adapter in `unity-core/toolchain/` (chosen).** One list
  read and job specs for install/update, sharing the existing `ToolCli`/gh
  command conventions. The controller owns form/export VM mapping.
- B. Keep `unity skill` and add a `gh skill` toggle. Rejected: two backends,
  duplicated state, and the request replaces the Unity surface.
- C. Shell out to `gh` from the controller/UI. Rejected: breaks layer rules and
  loses argv validation/tests.

### Export shape

- **A. Copyable shell block (chosen).** Generated lines from the latest
  `gh skill list` snapshot, shown in a read-only inset with a Copy button.
  GitHub-backed rows only; non-GitHub rows are warned and listed as skipped.
- B. Save a script file. Rejected as primary; user asked to copy and paste in
  another terminal. Could be added later.
- C. Per-row copy buttons only. Rejected: user wants one paste to install all.

### Subprocess visibility

- **A. Read-only process tree in Processes (chosen).** A second `TreeSampler`
  around `sysinfo` walks descendants of the Hub PID; render indented rows with
  name/command/PID and optional CPU/memory/uptime. The existing Editor metrics
  sampler stays untouched.
- B. Detach spawned children from the Hub process tree. Rejected: changes CLI
  lifecycle semantics and complicates cancellation/tracking; the official CLI
  owns Editor process management.
- C. Only show active job PIDs. Rejected: misses Editors and helper processes
  that the user sees in the system monitor.

### Unity CLI migration

- **A. Delete Overview; inline CLI details + update flow in Toolchain's Unity
  card (chosen).** One source for CLI state; generic ToolUpdate modal remains
  for YouTrack/GitHub. Running Editors stay on Processes. License rows live in
  the Unity card; Toolchain auth rows remain the account source.
- B. Keep Overview and point it at Toolchain state. Rejected: still duplicate
  screen and state.
- C. Move only details, keep update flow in a modal. Rejected by user choice;
  inline keeps channel/target/notes/dry-run/apply/rollback together.

### Toast presentation

- **A. Bottom-right overlay (chosen).** Use `iced::widget::stack` over the main
  area (or shell) to anchor the existing toast card bottom-right with margin;
  no layout shift; auto-expire timer covers both notification toasts and local
  notices.
- B. Remove toasts entirely. Rejected: notification rail alone is easy to miss
  while working elsewhere; a transient popup is useful for copy/quick events.

## Design

### 1. Skills via `gh skill`

**Core.** Add `GhSkill` DTO in `models.rs` (`skillName`, `sourceURL`, `scope`,
`pinned`, `path`, `version`, `agentHosts`, all defaults tolerant). Add
`toolchain/gh_skill.rs` (or functions in `gh.rs`) with:

- `list(cli) -> Result<Vec<GhSkill>, UnityError>`:
  `gh skill list --json skillName,sourceURL,scope,pinned,path,version,agentHosts`
  with `GH_PROMPT_DISABLED`, `GH_NO_UPDATE_NOTIFIER`, `NO_COLOR`. A missing
  `gh` is `CLI_NOT_FOUND`; non-zero/unreadable output is a typed `GH_SKILL_*` /
  `UNEXPECTED_OUTPUT` error with stderr detail (never stdout).
- `install_spec(program, options) -> Result<CommandSpec, UnityError>`: argv
  `skill install <owner/repo> [<skill>] [--pin <version>] [--agent <agent>]
  [--scope project|user] [--all] [--force]`. Validate repository slug, skill
  token, version, agent, scope before building; no shell. Empty skill with
  `--all` is valid; empty skill without `--all` follows gh's own listing/error
  behaviour but the UI requires either a skill name or "all skills".
- `update_spec(program, dry_run, force) -> Result<CommandSpec, UnityError>`:
  `skill update --all [--dry-run] [--force]`.
- Remove obsolete `UnityCli` skill commands and Unity-specific skill DTOs that
  have no remaining callers (validators can be replaced or retained if reused).

**Model.** Replace `SkillsVm` Unity fields with:

- `skills: LoadState<Vec<SkillRowVm>>`: name, scope, version, pinned, path,
  source URL, optional normalized `owner/repo`, `github_backed: bool`,
  agent hosts, warning text when not GitHub-backed.
- `install: SkillInstallFormVm`: repo, skill, version, agent, scope
  (Project/User), all, force, each field's validation error, exact command
  preview, can_install (not job_running and valid).
- `update_command`, `update_dry_run_command`, `job_running`.
- `export: SkillExportVm`: command block text, included count, skipped names
  (and reason) for non-GitHub skills.
- Keep a load error state; empty list is a normal empty state.

**Export rules.** Parse `sourceURL` as GitHub `https://github.com/owner/repo`
(also tolerate `http://`, trailing `/`, `.git`, and `git@github.com:owner/repo`
if safe). Skills without a parseable GitHub repo get a warning row/badge and a
card-level notice: "`gh skill update` cannot update them and they are excluded
from export." For each GitHub-backed skill emit one line:
`gh skill install <owner/repo> <skill>[suffix] [--pin <version>] --scope <scope> --agent <agent>`
where `agent` is one host from `agentHosts` (first/only reported host; omitted
only if none). Pinned rows with a version use `--pin <version>` (and no
`@version` suffix); unpinned rows with a version use `<skill>@<version>`; rows
without a version use bare `<skill>`. A pinned row with an empty version is
exported as bare `<skill>` plus an export warning that the pin cannot be
reproduced. Order deterministic (sorted by skill name). Shell-quote any token
not matching safe slug/version characters. Empty exportable set shows a hint
and no copy button/block.

**Working directory / project scope.** `gh skill` defines project scope
relative to the current Git repository root. Add a controller helper that walks
up from `std::env::current_dir()` to find the nearest `.git` (directory or
file). All `gh skill` commands run with `CommandSpec.cwd` set to that Git root
when one is found (otherwise the inherited cwd). The UI shows the detected repo
path; Project scope is enabled only when a Git root exists, and otherwise shows
the reason "Project scope needs a Git repository context." and defaults to User
scope. User scope always works. `gh skill list` still scans both scopes
relative to that cwd; when no Git root exists it returns user-scope rows
cleanly (verified `gh skill list --json` exits 0 outside a repo).

**UI.** One page with: Installed skills card (rows grouped/listed with warning
badges; reload in header), Install from GitHub card (inputs + segmented scope +
checkboxes + command preview + Install button), Update card (dry-run preview and
Update all buttons + command previews), Export install commands card (copy block
+ skipped warnings). Drop the old Unity outcome table/refresh card; gh output
shows in the job card log and completion raises the existing notification and
reloads the list. Disable mutation controls while a job runs. `gh` missing
shows the standard actionable error with retry.

### 2. Notification toast

- Remove `toast_view` from the inline shell column. Keep the rail unchanged.
- Render toast as a bottom-right overlay anchored to the main content area
  (not covering the rail when open), using `stack` or equivalent iced overlay;
  cap width (~380 px scaled) and allow wrapping/long messages with the existing
  dismiss X.
- Give local `Notice` entries unique ids (separate high-range counter) so
  repeated copy/settings notices restart their own timer; `shell_vm` continues
  presenting notification toast or notice through `ToastVm`. Subscription timer
  keys on the displayed toast id (notification or notice) and clears only the
  matching one. Duration remains 5 seconds.
- Existing dismiss/rail-open clearing semantics stay intact.

### 3. UI bubbles

- Add a dedicated count badge helper (fixed min-width/height circle-ish pill
  with centered text via `align_x(Center)`/`align_y(Center)` and consistent line
  height) and use it for the unread count in sidebar and rail header; keep badge
  text padding consistent. Verify at 100% and scaled text.
- Add a row/card selection hover style in `theme.rs` with `radius::CONTROL` or
  `radius::TILE` (not `radius::PILL`) and a subtle hover/secondary fill; use it
  for template rows (`pages/templates.rs`) and new-project template cards
  (`modals.rs`) instead of `button_ghost`. Rows keep zero-padding inner content
  with proper horizontal padding so hover background doesn't clip content.

### 4. Delete Overview, migrate Unity CLI to Toolchain

**Page removal/default.** Remove `Page::Overview`, `PageVm::Overview`,
`OverviewVm`, `overview.rs`, nav entry/label/icon, `overview_vm`, fixtures and
related Overview-only controller reads/messages (`UpdateVm`, `AccountCardVm`,
`AuthVm` if unused, `RunningEditorVm`, `load_overview_data`, etc.). `Page::ALL`
has 9 pages with Projects first; `boot` starts on `Page::Projects`. After the
critical status read succeeds, boot background loads the Projects page data and
kicks off the Toolchain reads once so the update indicator can appear before
the user visits Toolchain. Error actions that navigated to Overview (show busy
/ answer dialog) navigate to the relevant screen (Projects/Toolchain/Editors as
appropriate); verify no lost flow.

**Toolchain Unity card.**

- A missing Unity CLI card shows an Install Unity CLI button that opens the
  existing Install CLI modal (`UiAction::OpenInstallCli`), replacing the old
  "Install from the Overview screen" text; keep the modal and its actions.
- Show full CLI details in the Unity identity section: platform/arch, runtime,
  executable, resolved via, editor install path, build date (reuse
  `CliDetailsVm` or extend `ToolIdentity`/VM with optional fields; avoid a
  second status read).
- Inline update flow from Overview: availability badge (from the Toolchain
  update check, single source), target version input, channel segmented
  control, Load release notes, Preview (--dry-run), Apply update (gated on
  notes/target/job state), Roll back… modal, release notes + dry-run preview
  blocks, command previews, blocked reason. Keep `CliUpdateFlowVm` contract and
  its existing controller state/actions; render it inside the Unity card instead
  of on Overview.
- Sign-in/auth section stays as the account source; add license rows (active /
  products) to the Unity card and load/license-refresh as part of Toolchain
  reads. Running Editors are not repeated here (Processes owns them). Remove
  duplicate CLI summary/stats strip.
- Toolchain update section for Unity no longer opens the generic Review update
  modal (inline flow replaces it); YouTrack/GitHub keep the existing modal and
  Review button. Update any wording/comments/contract.

**Yellow update dot.** Compute `ShellVm.update_available` (or count) from the
Toolchain update states (any `ToolUpdateInfoVm::Available`). Sidebar renders a
small warning-tone circle at the right of the Toolchain nav item when true.
Boot's background Toolchain read makes the indicator appear without requiring a
visit; refresh/reload updates it when checks finish. Changelog's version list
should derive the available CLI version from the tool update state instead of
the removed `self.update`.

### 5. Processes: Hub subprocess tree

- Add a small `TreeSampler` in `controller/metrics.rs` using its own
  `sysinfo::System`: refresh all processes on each tick, walk parent pointers
  from `std::process::id()` (bounded depth/size, stable ordering by pid/command),
  return nodes with pid, parent pid, depth, name, command line, and optional
  CPU % (first sample unknown), memory, uptime. Keep existing `Sampler` for
  connected Editors' metrics unchanged.
- Controller fields `process_tree_sampler`, `process_tree`; sample on
  Processes page load and on the 5 s `ProcessTick` (fix the tick so it actually
  refreshes the page data/tree while visible, with single-flight loading).
  Sampling works with metrics disabled for structure; CPU/memory/uptime are
  hidden when "Show CPU and memory" is off. Reset sampler on toggle/leaving
  or next sample as appropriate. Do not expose collected args that could be
  secret; Hub argv only has safe user inputs, truncate/escape at render.
- Model: `ProcessesVm` gains `tree: Vec<ProcessTreeNodeVm>` (plus any
  availability/status note). UI adds "Hub subprocesses" card beneath connected
  Editors: root row labelled `Unity Rust Hub` with pid, indented child rows
  (16 px per depth) showing name + monospace command, pid, optional metrics;
  empty state when no descendants; loading/error state never blocks the Editor
  card. Add gallery fixtures for tree populated, empty, metrics off.

### 6. Window icon on Wayland/Linux

- In `crates/unity-hub/src/main.rs`, set Linux window
  `platform_specific.application_id` to `FLATPAK_ID` when that environment
  variable is set (Flatpak installs the desktop entry and icon under
  `io.github.arreme.UnityRustHub`), otherwise `unity-rust-hub` (matching
  `packaging/unity-rust-hub.desktop` / StartupWMClass for AppImage/deb/Arch).
  Keep the existing raw-RGBA window icon for X11/Windows/macOS. Use cfg for Linux
  so other platforms compile unchanged. Confirm the generated/app desktop entry
  name and icon name agree; note that a dev binary without an installed desktop
  file may still show a generic icon on some compositors, but packaged builds
  map the icon.

## Verification

- `cargo fmt --all`, `cargo test --workspace --locked`, `cargo clippy --workspace
  --all-targets --locked -- -D warnings`, `cargo build -p unity-hub --locked`.
- Ubuntu, macOS, Windows checks/clippy in CI; `cargo run -p unity-hub-ui --bin
  unity-hub-design-gallery` fixtures render.
- Unit tests: gh skill list parsing/validation/export quoting/warnings; toast
  id expiry and isolation; process tree sampler with synthetic/current process
  descendants; Toolchain Unity details/license/update flow mapping; shell
  update dot; Page::ALL default Projects; Linux app-id if testable.
- Update `docs/design/contract.md` (Overview removal, Skills rewrite, Toolchain
  Unity flow/license/update dot, Processes tree, Shell toast overlay/update dot),
  README feature list/CLI alignment notes, fixtures/gallery.

## Open items decided by builder

- Exact visual dimensions of the count badge and row hover style within design
  tokens.
- Whether to keep any helper used only by removed Unity skill commands.
- Minor wording for new empty/error states.
