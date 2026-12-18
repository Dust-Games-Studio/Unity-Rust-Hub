# Unity Rust Hub — design/controller contract

This document is the handoff surface for a visual redesign. The designer supplies
Figma screens and tokens; implementation happens in `unity-hub-ui` against the
view models in `unity-hub-model`.

## Layer map

```
unity-core              CLI adapter: commands, envelopes, DTOs, errors
        ↑
unity-hub-controller    state, actions, jobs, settings, domain → view-model mapping
        ↓
unity-hub-model         pure contract: view models + UiAction
        ↑
unity-hub-ui            design tokens, components, shell, pages, modals, gallery
        ↑
unity-hub               binary: iced application, window/icon, runtime wiring
```

Dependency rules, enforced by Cargo:

- `unity-hub-ui` depends only on `unity-hub-model` and iced. It must never
  depend on `unity-core`, `unity-hub-controller`, or a CLI error type.
- `unity-hub-controller` contains no widget or screen code. It may use iced
  `Task`/`Subscription` to schedule work, but it does not build `Element`s.
- `unity-hub` has no business logic. It boots the controller, caches the view
  model, maps `UiAction` to a controller `Message`, and calls the UI entry
  point.
- `unity-hub-model` has no dependencies. It is the stable boundary.

## How a screen is wired

1. Controller state changes in `unity-hub-controller/src/app.rs`.
2. `App::view_model()` maps domain/CLI data into `unity_hub_model::ViewModel`.
3. The binary stores that snapshot and passes `&ViewModel` to
   `unity_hub_ui::view`.
4. The UI draws the snapshot and emits `UiAction`.
5. The binary converts the action with `Message::from(action)` and calls
   `App::update`.

The UI never reads `Loadable`, `UnityError`, `UnityCli`, `JobManager`, or
controller fields.

## Contract files

- View models: `crates/unity-hub-model/src/view.rs`
- User actions: `crates/unity-hub-model/src/action.rs`
- UI entry point: `crates/unity-hub-ui/src/lib.rs`
- Placeholder content for every screen: `crates/unity-hub-ui/src/fixtures.rs`
- Design primitives: `crates/unity-hub-ui/src/tokens.rs`

## Screen and state inventory

The redesign needs a visual treatment for each state below. The gallery covers
every screen plus representative loading, error, modal, and job states; add a
fixture when a new state needs review.

### Shell

- Sidebar navigation (9 destinations in order: Projects, Toolchain, Editors,
  Templates, Processes, Skills, Diagnostics, Changelog, Settings), active state.
  Projects is the default screen at boot.
- Sidebar footer: CLI status (checking / connected with version / missing).
- Page header: title, subtitle, and actions (Refresh on Toolchain, Editors,
  Projects, Templates; Refresh plus Copy report on Diagnostics).
- Sidebar notifications affordance: centered count badge, collapsed by default.
  The Toolchain nav item shows a yellow warning-tone dot when any tool card
  reports an update (`ShellVm::update_available`).
- Body text is selectable by default through `ui::text` (labels, hints, notices,
  changelog prose, dialog copy, diagnostics, and command/log text), using the
  `TOKENS.selection` token (`palette.text` at 25% alpha), the same tint as text
  inputs. Icons opt out with `selectable(false)`. Selection does not change layout
  or text scaling. Every command and output block also carries a Copy action (the
  job command and its full log, install/update/skill/prune command previews, and
  repair commands).
- Icon-only actions carry an accessible label shown as a delayed (400 ms) tooltip on
  hover: copy PID/port, project favorite toggle, remove project, dismiss notification
  and toast, and close dialog. A disabled icon-only action has no press handler, is
  left unwrapped, and shows no tooltip. The tooltip is an overlay, so it never shifts
  layout, and its bubble uses the app font and palette tokens. The gallery covers
  these actions in the Processes, Projects, Notifications, and Modal fixtures.
- Notification rail: unread, empty, overflow, long message, dismissed, and one
  item per action state (action available, confirming, running, failed). A
  dismissed entry disappears from the rail, and the gallery covers that
  post-dismiss state. The shared scroll reserves the scrollbar's painted lane,
  so cards never run under the thumb.
  Advisory entries come from the CLI's `notifications[]` and `warnings[]` on any
  read or streamed job frame: a CLI update notice keeps its code as the label
  and shows the exact remediation command with Copy, a plugin beta warning shows
  the CLI's text verbatim, and unknown codes keep the CLI's own message.
- Toast: bottom-right overlay above the main content (not the rail), never
  shifts page layout, auto-expires after about five seconds, dismissible. A
  notice (a copy confirmation, a settings error) uses its own id and the same
  overlay slot, so a stale timer can never clear a newer toast or notice.
- Job card: running with progress, succeeded, failed with the shared error
  rendering (stable code, CLI message, detail, and a non-retry action when the
  mapping has one), cancelled, with collapsible-looking log area. A running
  job's log follows new output while the view is at the bottom; scrolling up
  suspends following and returning to the bottom resumes it. Finishing,
  failing, or cancelling a job leaves the current scroll position alone, and
  logs shorter than the inset are unaffected. A 1.1.0
  parallel install reports `downloads[]`; the job keeps one percentage per
  `sha256` and shows their mean, clamped to a monotonic high-water mark, so a
  frame for the second file never pushes the bar back to 0.
- Error rendering (`components::error_text`): the stable CLI code as a danger
  badge, the CLI's message verbatim, the CLI detail plus mapping guidance, and
  one primary action. Unknown codes render code/message/detail with no action.
  Used by failed reads on every page and by failed jobs.
- Minimum window 1040×680; default 1280×840.

### Toolchain

- Page header: title/subtitle and Refresh (re-reads every card).
- Summary strip: tools installed, updates available, and sign-in needs attention.
  The counts are computed from the same cards the page renders, so the strip and the
  cards cannot disagree. Sign-in attention counts cards with at least one account row
  that has a warning or danger tone (stale, expired, invalid).
- Three full-width cards in fixed order (Unity, YouTrack, GitHub), one card shape for
  all three:
  - Card header: tool name, version badge, and status label (Not checked / Checking… /
    installed / Not installed / Unknown / version unavailable).
  - Identity: loading with the previous data still visible, the shared error rendering
    with its own retry, installed version/channel/path (Unity additionally shows
    platform, runtime, executable, resolved via, editor install path, and build date),
    a version probe failure that keeps the tool's path visible, and the missing state.
    Missing Unity shows an **Install Unity CLI** button that opens the existing install
    modal; YouTrack and GitHub show their install command or docs link. A missing tool
    hides the update and sign-in rows entirely: the card is the badge, the hint, and the
    install action, never a failed-check row.
  - Update: idle ("not checked yet"), checking, up to date, update available
    (`current → latest`), and failed with its own retry. For YouTrack and GitHub the
    ready states show Review latest notes/Review update and the release page when the
    check returned one, disabled while any job runs. Unity renders the full CLI update
    flow inline (channel picker, target input, Load release notes, Preview --dry-run,
    Apply update, Roll back…, release notes and dry-run preview) instead of a Review
    button, and shows the Unity license block (active/inactive, products, or failure)
    below its sign-in rows.
  - Sign-in: idle/loading, not signed in with the tool's `auth login` command to copy,
    one or many accounts (host, login, active marker, the normalized state word and
    tone, with the tool's raw status text in `detail`), and a read failure with its own
    retry. An account whose tone is warning or danger (stale, expired, invalid) also
    shows the tool's `auth login` command to copy, so every counted sign-in problem has
    an action on its card. The update and sign-in rows fail independently, so one bad
    read never blanks the other.
  - The dialog's release URL is the one the update check returned; Unity has no
    per-release URL, so its dialog omits Open release page.
- Update review dialog (`ModalVm::ToolUpdate`):
  - Title is the tool name; the subtitle is `current → target`, the newest shown
    release's version and publish date, and the release source when a URL exists.
  - Notes states: loading, failed with Retry (Update stays disabled), and ready. For
    YouTrack and GitHub, ready notes aggregate every fetched release between the
    installed and target versions, newest first; Unity's changelog read returns only
    the target release. A danger callout counts the possible breaking changes and names
    each one's section and parser reason; with no marked entries it says the notes do
    not mark a breaking change, never "safe to update".
  - Each release renders its section groups and entries. A body the parser could not
    read shows a `raw` badge and the raw Markdown instead of an empty card; a target
    that was not in the fetched set adds "only the newest release is shown"; an empty
    parse adds a quiet line.
  - Update plan: the resolved method and the exact command. A runnable plan (a CLI
    self-update or a user-level package manager) enables Update; a copy-only plan
    (apt, dnf, pacman, apk, Chocolatey, or an unattributed `gh` install) shows the
    command under "Command · run it outside the Hub" with Copy and no Update. A
    blocked dialog always leaves the disabled Update visible and names its reason
    (notes loading or failed, plan loading, copy-only, job running).
  - Job running: an "Updating…" notice points at the job card for the raw log and
    Cancel; closing the dialog does not stop the job.
  - Footer: Cancel, Open release page (when a URL exists), Update.
- A successful update closes its review (when open) and re-reads that tool's identity
  and network rows (plus the sidebar CLI status for Unity); Unity's inline flow reloads
  the CLI status and toolchain/tool update rows. A failed or cancelled update keeps a
  review open; the job card carries the error.
- Actions: `RefreshToolchain`, `RetryToolNetwork(ToolId)`, `ReviewToolUpdate(ToolId)`,
  `ApplyToolUpdate(ToolId)`, `CopyToolUpdateCommand(ToolId)`, `CloseToolUpdate`, plus
  the inline Unity CLI update actions (`CliUpdateChannelChanged`,
  `CliUpdateTargetChanged`, `LoadCliUpdateChangelog`, `PreviewCliUpdate`, `StartCliUpdate`,
  `OpenCliRollback`, rollback dialog actions) and `OpenInstallCli` for the missing
  Unity card. `OpenExternalUrl(String)` opens the release page, and `CopyText` copies
  the install and sign-in commands.
- Gallery fixtures: `Toolchain · three tools`, `Toolchain · Unity missing`,
  `Toolchain · one missing`, `Toolchain · update available`,
  `Toolchain · Unity update flow and license`, `Toolchain · up to date with release link`,
  `Toolchain · auth attention`, `Toolchain · loading`, `Toolchain · load error`,
  `Toolchain update · breaking changes`, `Toolchain update · copy-only method`,
  `Toolchain update · notes error`, `Toolchain update · raw fallback`,
  `Toolchain update · running`.

### Editors

- Installed Editors: loading, error, empty, one/many, default badge, long module
  list. One row is one installed build; two builds of the same version show as
  two rows with their architecture. Each row offers Manage modules and Set
  default (or Clear default when it is the stored default).
- The architecture picker samples: Host default, `x86_64`, `arm64`. Host default
  is the only preselection and keeps `--architecture` out of the command.
- Install a new Editor: version input, architecture picker next to it, module
  catalog loading/error/empty/loaded for the chosen build, select all/clear,
  headless option on Linux with the CLI's availability note, EULA, preview
  loading/ready/raw fallback with the resolved architecture, second-build
  warning, install enabled and disabled.
- Advanced install area (collapsed by default): `--resume`, `--download-only`,
  `--no-wait`, `--timeout <seconds>`, `--set-default`, plus the
  `UNITY_INSTALL_RETRIES` count. The exact `unity install` command is shown
  below. No-wait and timeout clear each other with an explanation of the lock
  conflict; resume, download-only, and set-default clear the combinations the
  CLI refuses with `BAD_ARGS`. Invalid timeout/retry text disables install and
  shows why.
- Resume offer: after a failed/interrupted install whose CLI result reports a
  cache or an interruption class, a warning card names the version and build,
  explains that the cache is reused, and offers **Resume install**. It is
  consumed when clicked; the resumed command keeps the original build, modules,
  and EULA but never grows download-only, set-default, no-wait, or timeout.
- Download-only report: a success card names the folder the CLI reported under
  `data.path`, says nothing was installed or registered, and does not add an
  installed row.
- Available releases picker in the install card: loading, error, empty,
  selected state matched on version and architecture, installed state in the
  option label, and a selection that fills the build and loads its modules. The
  install card spans the page; the architecture segmented control wraps rather
  than clipping its options.
- Maintenance card: last prune report summary (unused count and reclaimable
  size from the CLI) and a **Review unused Editors** action that opens the scan
  dialog. It never scans or removes on its own.
- Editor verify: each row has a Verify action for exactly that
  `(version, architecture)` build. The dialog shows pass/warn/fail rows, the
  failing path, the CLI's repair command, and the raw log when the verify
  fails. A stale row action for a build that is gone does nothing.

### Projects

- Search field and count, plus an Add project action that opens the native
  folder picker and registers the chosen folder with `unity projects add`.
- Loading, error, no projects registered, no matching projects, populated table.
- Each row names its Editor version and architecture (when the CLI reports one).
- Badges: Folder missing, Unity Cloud, VCS, Editor not installed, local project;
  favorites are the star toggle beside the title (CLI pin/unpin), not a badge.
  "Folder missing" comes from the CLI's 1.4.0 `missing` marker and uses Danger;
  Open and Change version are hidden while the row can still be removed.
  "Editor not installed" matches both version and architecture; an older row
  with no architecture falls back to a version match.
- Pipeline badge or empty, long title, long path, modified date.
- Row actions: favorite star, Open, Change version, Remove (confirmation modal;
  files on disk are untouched); a missing-folder row keeps only favorite and Remove.
- Gallery fixture: `Projects · missing folder` covers the Danger badge and reduced
  action set.

### Templates

- Editor picker, All/Core/Custom filters, installed-only toggle.
- Loading, empty filter, error-with-retry, no-Editor, and CLI-missing states.
- Row: display name, package id, render pipeline, version, status.
- Detail: description, versions, installed state, packages.
- Authoring form validation matches CLI 1.4.0 before submission: package id,
  optional SemVer version, display name at most 100 characters, description at
  most 1000 characters; invalid fields keep the submit action disabled and list
  the reason.

### Processes

- Merged read-only list: project name/path, Editor version, PID, port, state,
  phase, Play mode, frame count, Safe Mode, and blocking dialog.
- No Editor running, Pipeline missing, unreachable instance, Safe Mode, and
  blocking-dialog states.
- Optional CPU/memory/uptime columns; the first CPU sample is unknown.
- Hub subprocesses card: a read-only tree rooted at Unity Rust Hub with indented
  descendant rows (name, command line, PID, optional CPU/memory/uptime), unavailable
  and empty states. The tree refreshes with the visible page tick; metrics toggle off
  hides CPU/memory/uptime while keeping the rows.
- Copy PID/port/path and Open folder actions.

### Skills

- Page header: title/subtitle and Reload (re-reads registered projects plus both
  scoped `gh skill list` calls).
- **User skills** card (`gh skill list --scope user`): one row per user-installed
  skill with name, version, pinned badge, cross-agent or agent-specific badge, GitHub
  source repository (or source URL), agent hosts, path, a recommendation hint for
  agent-specific locations (`~/.agents/skills` for cross-agent use), and a warning
  badge/hint when the skill is not from a GitHub repository. Independent loading,
  error + Retry, empty, and loaded states with a card-level non-GitHub warning.
- **Project skills** card (`gh skill list --scope project` from the selected project's
  Git root): a project picker (registered Projects plus Choose folder…) and selected
  path/Git-root lines, with notes for no project, a missing folder, or a folder outside
  Git. It has its own loading, error + Retry, empty, and loaded states; choosing a
  project resets and reloads only this card. Selection is initialized once at
  boot/first entry from the launch Git root and persists for the session across
  navigation, Refresh, and job reloads until the user picks another project.
- Skill rows for agent-specific locations show **Migrate to .agents** and every row
  shows **Install to agent…**. Both open the migration dialog; mutation controls are
  disabled while a job runs.
- **Migrate or install skill** dialog: shows source name/scope/agents/path and
  GitHub-vs-local source, target agent picker (`universal` first/default, includes
  documented gh agent ids), target Project/User segmented control (Project disabled
  with a note when no selected project Git root exists), `--force` checkbox, exact
  `gh skill install` command preview, validation/error, and Apply/Cancel. Project and
  User targets run with the selected Git root or user home as `cwd`.
- **Confirm old-copy removal** dialog appears only after a successful migration when
  the old path still validates as a skill directory and the target scope differs or
  the target agent is absent from the source row's `agent_hosts` (and the old path is
  not the universal destination). It names the old path and target, defaults to
  **Keep both**, and deletes only on **Remove old copy** through the guarded removal
  check (absolute path, regular directory, final component matches skill name,
  `skills` ancestor, `SKILL.md`, contained under the user/project root, not a symlink
  or root). Removal errors stay in the dialog.
- Install from GitHub card: repository (`owner/repo`), optional skill name/path,
  optional version/pin, agent picker (default `universal`, hint about `.agents/skills`),
  Project/User scope segmented control (Project needs the selected project's Git root,
  whose path is shown; otherwise a note explains why and User is selected), `--all`
  and `--force` checkboxes, validation hints, exact command preview, and Install from
  GitHub. Disabled while a job runs.
- Update installed skills card: Preview updates (`--dry-run`) and Update all buttons,
  exact command previews, the selected project Git root (or user home) working-directory
  note, and the note that `gh skill update --all` skips skills without a GitHub source.
- Export install commands card: separate **User skills** and **Project skills**
  copyable `gh skill install` blocks for GitHub-backed rows in each scope (sorted by
  name; pinned uses `--pin`, unpinned uses `skill@version`, agent is the
  lexicographically first host, shell-quoted as needed), included count, per-scope
  skipped non-GitHub names, warnings for pinned skills without a recorded version, and
  empty hints (including select-a-project for project export).
- Running a skill job disables mutation controls; the shell job card owns progress,
  the log, and Cancel. Completion reloads both skill lists; migration completion may
  open the removal confirmation instead of deleting automatically.

### Diagnostics

- Page header: title/subtitle, Refresh, and Copy report. Copy is disabled until
  at least one of doctor, environment, or proxy has data. Refresh re-runs the
  automatic section reads but never `unity doctor`.
- Every section has its own load state, so one slow or failed read never gates
  the others. Each failure renders the shared error treatment and its own Retry;
  Retry re-runs only that section.
- Doctor card (`unity doctor`): **opt-in**, because doctor's credential probe
  can trigger a polkit password prompt. The idle card explains that and offers
  Run doctor; a loaded card offers Refresh doctor. Platform/architecture,
  runtime, Node, CLI version, install path, log directory, auth/license
  summaries, and the check list. Checks use pass/warn/fail/info/unknown
  styling, a humanized label from the check `id` (CLI message, then
  `messageKey`, then a generic label as fallbacks), and a detail line built
  from the CLI's `params`. A support-safe raw report is visible in a scrollable
  inset: known credential fields are replaced with `***` and proxy URLs lose
  their user-info. Loading, error + Retry, empty, and loaded.
- Environment card (`unity env`): user data path, Editor install path, download
  cache, config path, CLI and Hub versions, plus the resolved proxy URL, source,
  auth source, and no-proxy list. A missing proxy section is stated explicitly.
  Loading, error + Retry, and loaded.
- Proxy, Accelerator, and Update cards (`unity diagnose <topic>`): the CLI's
  redacted report as preformatted, scrollable text with a per-report Copy.
  Loading, error + Retry, empty, and loaded states.
- Copy report writes the combined plain-text doctor + environment + proxy
  report. A failed section is named as unavailable rather than omitted. The
  copied doctor document is the same sanitized raw report the card shows. An
  empty report or a failed clipboard write (the OS clipboard reports a real
  result) becomes an error notice; success is shown only after the write
  succeeds.
- No mutation controls appear on this screen.

### Changelog

- Not loaded, loading, error, no data.
- Header with version/source/entry count.
- Filter bar: "Affects this app (N)" off by default; the count is exactly the
  entries the filter keeps. Docs scope picker (Automatic, script reference,
  manual, CLI, Hub, Cloud, package) with a package-name field for the package
  scope.
- No breaking changes panel; breaking changes list with section/reason badges
  (unchanged generic heuristic).
- Section cards for Removed/Changed/Added/Fixed/Security/Other. When the filter
  is on, only impactful entries render and an empty filter shows a quiet notice.
- Per-entry docs line: lookup action, "Finding docs…", resolved URL with an
  Open docs action and, when the CLI returns 1.4.0's `markdownUrl`, an Open
  Markdown action (search results carry a Search badge), "No docs page found",
  and a quiet failure message. Both URLs pass the same HTTP(S) safety filter.
  The entry text always stays visible.
- Long section with truncation note.
- Raw Markdown toggle: idle, loading, loaded, error. Entry text and the raw
  Markdown stay plain, selectable text, never interpreted; rendering them through
  iced's markdown widget is deferred (OPS-54) pending a UI-owned parse cache.

### Settings

- Resolved CLI executable/source, path input, save/clear, re-check.
- Config directory and settings file.
- Font picker fed by the installed PC font families plus the bundled `Inter`
  default.
- Text-scale picker with preview.
- About/engine/version badges.

### Modals

- Install CLI: channel picker, installer command preview, consent checkbox,
  disabled/enabled run action.
- Project upgrade: current version/path, target picker, no target installed
  warning, confirmation, disabled/enabled upgrade; a target with two installed
  builds is explained, not silently resolved. A target at or above Unity 6.7
  shows the CLI's required Cloud choice (No Cloud, New Cloud project, or
  Existing Cloud project with an id/name input); the confirmation disables
  Upgrade until an existing project is named.
- Remove project: path, "files on disk are not deleted" warning, cancel/remove.
- New project wizard: details, Editor/architecture (including no-Editor state),
  template (with built-ins hidden by default), review with command preview,
  license preflight, and partial-success result.
- Template authoring: create and pack forms, validation issues, overwrite
  confirmation, command preview, job card, and result path.
- Editor modules: installed module list for one build (version + architecture),
  available module loading/error/empty/loaded, selection count, EULA,
  `--retries <n>` (0 disables), optional portable `--download-directory`, the
  exact command, disabled/enabled install.
- CLI rollback: names the kept version being restored (or "the most recent kept
  CLI version" when the field is empty), the exact rollback command, and a
  confirmation checkbox. The command contains only `--rollback [version]`
  plus `--yes`; no check/changelog/target/channel/dry-run flag is ever added.
  A `BAD_ARGS` job failure keeps the dialog open and renders the code plus its
  copy-the-command action.
- Project upgrade: current version/path with its architecture, target version
  picker (one entry per installed version, because the CLI upgrades by version),
  a note naming any target version with two installed builds, no target
  installed warning, confirmation, disabled/enabled upgrade. A target at or
  above Unity 6.7 shows the required Cloud choice (No Cloud, New Cloud, or
  Existing Cloud with an id/name input) and explains that linked projects get
  build-profile diagnostics. While the upgrade job runs the dialog stays open,
  Upgrade is disabled, and Close does not cancel the job; a failed or cancelled
  run keeps the same target and choice with the error and its remediation, so
  the user can retry without reopening the dialog.
- Prune review: the report-only scan command, unused candidates (version,
  architecture, size when the CLI reports one, CLI reason, path), and the
  reclaimable total. A confirmation checkbox enumerates every build to delete
  before the primary danger button enables. `--force` appears only after a
  remove run failed because the running-Editor check could not complete.
  While the removal job runs, the dialog shows a "Removing…" line and points at
  the job card for the raw log and Cancel. Cancelling removes nothing.
- Prune missing paths: a separate outlined block with an info notice stating
  that no files are deleted, its own candidate list, confirmation, and registry
  only button. It never implies `--remove`.
- Verify results: one row per checked component with pass/warn/fail/unknown
  badges, the exact failing path, a per-component repair command, the CLI
  verdict summary, and a raw-log toggle whenever the verify failed.

## Changelog docs and app-impact contract

`ChangelogSectionVm.entries` is `Vec<ChangelogEntryVm>`:

- `ChangelogEntryVm { text, app_impact, docs: EntryDocsVm }`.
- `EntryDocsVm` is `Unavailable`, `Idle { topic, scope }`,
  `Loading { topic }`, `Ready { topic, url, search }`,
  `Missing { topic }`, or `Failed { topic, message }`. Every non-`Unavailable`
  state keeps the entry text rendered; `Missing` says "No docs page found" and
  `Failed` is a quiet inline line.
- `ChangelogDataVm::app_impact_count` is computed from the same
  `ChangelogEntryVm::app_impact` flags the cards filter on, so the checkbox
  count and the visible list cannot disagree.
- `ChangelogVm` adds `app_impact_only: bool` (default false),
  `docs_scope: DocsScopeVm` (default `Automatic`), `docs_package: String`, and
  `docs_scope_note: Option<String>`.

Actions: `ToggleChangelogImpact(bool)`, `ChangelogDocsScopeChanged(DocsScopeVm)`,
`ChangelogDocsPackageChanged(String)`,
`LookupChangelogDocs { topic, scope }`, and `OpenExternalUrl(String)`.

The adapter side is `unity-core::changelog` plus `unity-core::docs`:

- Entry parsing keeps the raw Markdown just long enough to extract backticked
  candidates. A `unity <command> [<subcommand>]` sequence wins; otherwise a
  class-like identifier (`MonoBehaviour.Start`) is the topic. Flags and
  `<placeholders>` are stripped.
- `unity-core::surface` is the single command/flag/error-code registry. Command
  builders take their tokens from it, and `app_impact` is true only when an
  entry names one of those commands, a flag the app passes, or a recognised
  error code / mapped exit code. A command-specific flag counts only when the
  entry does not name an unknown subtree (`unity pipeline automation ...`);
  the global machine flags (`--format`, `--no-pager`, `--no-banner`,
  `--non-interactive`) always count. Do not add a second list in the
  controller or UI.
- Breaking detection honours a leading `**Breaking:**`, a section whose
  title contains `breaking` or the `deprecat` stem, and the contract wording
  below. 1.2.0 added a dedicated `### Breaking changes` section, so the section
  title itself is a signal.
- `surface::EXIT_CODES` is the one exit-code table (`name`, `message`,
  `retryable`, `remediation_code`). `code_for_exit_code`,
  `message_for_exit_code`, `is_retryable_exit_code` and `is_mapped_exit_code`
  project it, so adding a code is one row. Exit `11` stays unmapped because
  1.1.0 moved several different not-found failures onto it.
- `command_path` resolves a backticked `unity <command> [<subcommand>]`. A
  second token outside the registered subcommands is an argument only when the
  command declares one (`docs <topic>`) or has no subcommands; otherwise it is
  an unknown subtree and returns `None`, so `pipeline automation` never counts
  as the app's `pipeline editors` / `cloud-build` surface. `CLI_CODES` lists
  recognised codes that have no dedicated remediation (`DEPRECATED_USAGE` and
  `PREFLIGHT_PARTIAL` since 1.2.0; `NO_LICENSES_AVAILABLE`,
  `OPEN_LAUNCH_TIMEOUT`, `UNINSTALL_UNSUPPORTED_LOCATION`,
  `INSTALL_MODULE_UNVERIFIED`, and `UVCS_DRY_RUN_REQUIRES_CLOUD_LINK` since
  1.4.0); `ERROR_CODES` is the remediated subset.
- `UnityCli::docs_spec` always passes `--url`, so the CLI never opens a
  browser. `--manual`, `--cli`, `--hub`, `--cloud`, and `--package <name>` are
  optional scopes; no scope means the script reference. A search URL is a
  normal `Ready` result with `search: true`; `DocsPage.markdown_url` carries a
  safe `markdownUrl` when the CLI returns one.
- Resolved URLs are cached for the session by topic + loaded changelog version
  + resolved scope. A `DOCS_NOT_FOUND` answer maps to `Missing`; any other error
  maps to `Failed`. Lookups run on the serialized reader worker and never block
  a frame.
- `OpenExternalUrl` is handled only by the controller, validates HTTP(S), and
  uses a platform opener (`cmd /C start`, `open`, or `xdg-open`/`gio`/
  `sensible-browser`). No lookup ever launches a browser.

Gallery fixtures: `Changelog`, `Changelog · filter on`,
`Changelog · docs action`, and `Changelog · docs failure`.

## Editor maintenance contract

`EditorsVm::prune: LoadState<PruneReportVm>` is the page's last report.
`PruneReportVm { unused: Vec<PruneCandidateVm>, missing: Vec<PruneCandidateVm>,
reclaimable, removed }`; `PruneCandidateVm { version, architecture, path,
size: Option<String>, reason }`. `size` and `reclaimable` are formatted from
the CLI's `bytes`/`total`; `reason` is the CLI's `reason`/non-status text, or
the command's own classification when the CLI omits it. Nothing is computed
from the project registry locally.

`ModalVm::PruneEditors(PruneEditorsVm)` carries the report plus
`confirmed`, `missing_confirmed`, `force`, `force_available`, the three exact
command previews (`scan_command`, `remove_command`, `missing_command`), labels
that name the count and total, confirmation labels that enumerate every
candidate, `can_remove`, `can_remove_missing`, the failed-run `error`, and
`job_running`.

Counts, labels, and confirmations are derived only from
`LoadState::Ready`. A loading or failed report keeps its previous data for
display but renders no confirmation, missing section, or danger button; the
controller also rejects confirmations and both remove actions until the report
is Ready again. `job_running` renders an in-dialog "Removing…" line that points
at the job card, and both removal buttons stay disabled.

`ModalVm::VerifyEditor(VerifyEditorVm)` carries the build, the exact
`unity editors verify` `command`, and `LoadState<VerifyResultVm>`;
`VerifyResultVm { version, architecture, ok, checks, failed_count,
repair_command, raw }` and `VerifyCheckVm { component, kind, status:
CheckStatus, path, repair_command }`. `ok` is the CLI's own verdict; `raw` is
its full JSON envelope.

Actions: `OpenPrune` (open + report scan), `PruneScan` (report scan only),
`PruneConfirmed(bool)`, `PruneMissingConfirmed(bool)`, `PruneForceToggled(bool)`,
`StartPruneRemove` (streamed `--remove --yes [--force]`),
`StartPruneRemoveMissing` (streamed `--remove-missing --yes`, registry only),
`OpenVerify(version, architecture)`, and `ToggleVerifyRaw`.

Both remove commands are streamed jobs; their raw NDJSON log is the job card.
A job failure keeps the dialog open and only
`EDITORS_PRUNE_EDITOR_CHECK_FAILED` / `_UNAVAILABLE` enables `--force`.
Verify is a read with its own `read:editor-verify` retry target that repeats
the exact build.

Gallery fixtures: `Editors · default cleared`, `Modal · prune candidates`,
`Modal · prune loading`, `Modal · prune rescanning`, `Modal · prune failed`,
`Modal · prune empty`, `Modal · prune confirm`, `Modal · prune remove missing`,
`Modal · prune running`, `Modal · prune force offer`, `Modal · verify results`,
`Modal · verify loading`, `Modal · verify all passed`,
`Modal · verify failed read`.

## Install resilience and CLI rollback contract

`InstallEditorVm` carries `advanced: InstallAdvancedVm`, the exact
`command_preview`, `resume_offer: Option<ResumeInstallVm>`, and
`download_report: Option<String>`.

- `InstallAdvancedVm { expanded, resume, download_only, no_wait,
  timeout_input, set_default, retries_input, conflict_note, timeout_error,
  retries_error, can_install }`. All flags default off so the untouched command
  stays `unity install <version> --yes` plus the standard machine flags.
- `ResumeInstallVm { version, architecture, reason, can_resume }`. The
  controller only creates it after a failed/cancelled `editor-install` whose
  error code is an interruption/timeout/network class or whose terminal result
  reports `resumable`, `resumeAvailable`, `interrupted`, or a cache path.
  Download-only failures never offer it: `editors-install.md:363` documents
  that `--download-only` cannot be combined with `--resume`, and resuming as a
  normal install would break the "installs nothing" promise. The Advanced
  resume control still lets the user ask for a normal cached resume.
- `EditorModulesVm` adds `retries_input`, `download_directory`,
  `retries_error`, and `command_preview`; the adapter appends `--retries <n>`
  and `--download-directory <dir>` only when set.
- `ToolchainVm::unity_update_flow: CliUpdateFlowVm` carries the channel, target input,
  `LoadState<CliChangelogVm>`, `LoadState<String>` dry-run preview, the three
  exact command previews, `can_apply`, and `apply_blocked_reason`. `can_apply`
  is false until the target changelog is `Ready`; changing target or channel
  clears both reads.
- `ModalVm::RollbackCli(RollbackCliVm)` carries `version_input`,
  `restore_label`, `confirmed`, `can_rollback`, `command`, the failed-run
  `error`, and `job_running`.

Actions: `InstallAdvancedToggled`, `InstallResumeToggled`,
`InstallDownloadOnlyToggled`, `InstallNoWaitToggled`, `InstallTimeoutChanged`,
`InstallSetDefaultToggled`, `InstallRetriesChanged`, `ResumeInstallEditor`,
`DialogRetriesChanged`, `DialogDownloadDirectoryChanged`,
`CliUpdateChannelChanged`, `CliUpdateTargetChanged`, `LoadCliUpdateChangelog`,
`PreviewCliUpdate`, `StartCliUpdate`, `OpenCliRollback`,
`CliRollbackVersionChanged`, `CliRollbackConfirmed`, `StartCliRollback`.

The CLI builders live in `unity-core::runner`:
`install_editor_spec(..., &InstallOptions)`,
`install_modules_spec(..., &ModuleInstallOptions)`,
`self_update_check_on`, `self_update_changelog(_spec)`,
`self_update_dry_run(_spec)`, `self_update_apply_spec`, and
`self_update_rollback_spec`. `unity install` has no `--retries`, so the retry
count is passed only as the `UNITY_INSTALL_RETRIES` child environment;
`install-modules` uses the flag. Secrets never enter argv.

Gallery fixtures: `Editors · advanced install options`,
`Editors · resume offered`, `Editors · download-only finished`,
`Toolchain · Unity update flow and license`, `Modal · project upgrade`,
`Modal · project upgrade (two builds)`, `Modal · project upgrade (cloud choice)`,
`Modal · CLI rollback`, and `Modal · CLI rollback BAD_ARGS`.

## Advisory contract

`ShellVm::advisories: Vec<AdvisoryVm>` is the single surface every CLI advisory
uses; later pages (#9 plugins) reuse it instead of drawing their own banners.

- `AdvisoryVm { id, tone, title, message, detail, command, run_label,
  requires_approval, dismissible }`.
- `message` is always the CLI's own (localized) text. The controller derives
  `title` and `detail` only for documented codes (`CLI_UPDATE_AVAILABLE`,
  `PLUGIN_UPDATE_AVAILABLE`, `FEX_EMU_EXPERIMENTAL`,
  `AGENT_PLUGIN_AVAILABLE`); unknown codes and warnings keep the CLI text and a
  neutral title.
- `id` is the adapter's stable identity: origin + `code` + the documented
  stable `data` fields (update/plugin versions, plugin id). Plain warnings use
  their text. The controller dedupes on it, so a polled refresh cannot stack
  identical banners.
- Dismissal is persisted in `settings.json` as
  `dismissedAdvisories: { "<cli version>": ["<id>", …] }`. A CLI version change
  drops the stored list and the old dismissals, so the new version shows its
  advisory once.
- `UiAction::DismissAdvisory(id)`, `UiAction::CopyAdvisoryCommand(id)` (clipboard
  only), and `UiAction::RunAdvisoryRemediation(id)`. Run exists only when the
  adapter has an explicit command builder; otherwise the command is
  visible/copyable and no button is drawn.

## Diagnostics contract

`DiagnosticsVm` carries one independent `LoadState` per section:

- `doctor: LoadState<DoctorVm>` — `DoctorVm { platform, arch, runtime_version,
  node_version, cli_version, install_path, log_directory, checks, auth, license,
  raw }`. `auth`, `license`, and `raw` are sanitized at the mapping boundary:
  credential-bearing keys become `***` and URL user-info is redacted before the
  document reaches the view model or the combined copy.
- `environment: LoadState<EnvironmentVm>` — `EnvironmentVm { user_data_path,
  editor_install_path, download_cache_path, config_path, cli_version,
  hub_version, proxy: Option<ProxyVm> }`.
- `proxy_report`, `accelerator_report`, `update_report:
  LoadState<DiagnoseReportVm>` — `DiagnoseReportVm { topic, text }`.
- `can_copy: bool` — true when doctor, environment, or proxy has data.

`DoctorCheckVm { id, label, status: CheckStatus, detail }`. `CheckStatus` is
`Pass | Warn | Fail | Info | Unknown`; unknown CLI statuses are shown neutrally
instead of guessed. `label` is never a raw localization key unless the key's
last segment is the only available text. `detail` renders `params` as
`Humanized key: value` pairs, preserving the CLI's values verbatim.

Actions: `UiAction::CopyDiagnosticsReport` (combined plain text),
`UiAction::CopyDiagnoseReport(DiagnoseTopic)` (one redacted report),
`UiAction::LoadDoctor` (explicitly runs or refreshes `unity doctor`), and
`UiAction::Refresh` (re-runs the automatic section reads; it does not run
doctor). Retry uses the same
`ErrorActionKind::Retry("read:doctor" | "read:environment" |
"read:diagnose-proxy" | "read:diagnose-accelerator" | "read:diagnose-update")`
targets as every other read.

Gallery fixtures: `Diagnostics`, `Diagnostics · not loaded`,
`Diagnostics · doctor not run`, `Diagnostics · loading`,
`Diagnostics · partial failure`, `Diagnostics · fully failed`.

## Skills contract

`SkillsVm` is the read-first surface for agent skills managed through `gh skill`:

- `user_skills: LoadState<Vec<SkillRowVm>>` and
  `project_skills: LoadState<Vec<SkillRowVm>>` — independent reads for
  `gh skill list --scope user` and `gh skill list --scope project` (project list uses
  the selected project's Git root as `cwd`; no Git root leaves it Idle/empty).
  `SkillRowVm { name, scope, scope_kind, version, pinned, path, source_url,
  repository, github_backed, agent_hosts, cross_agent, migration_hint, warning }`
  maps from `GhSkill` (`gh skill list --json
  skillName,sourceURL,scope,pinned,path,version,agentHosts`). `repository` is the
  normalized `owner/repo` when `source_url` parses as a GitHub repository; otherwise
  `github_backed` is false and `warning` explains that update cannot update it and
  export excludes it. `cross_agent` is true for paths containing `.agents/skills`;
  agent-specific rows carry a scope-specific `migration_hint` recommending `.agents`.
- `project: SkillProjectVm { options, selected_path, selected_label, git_root, note }`
  — registered Projects plus a custom selected folder (`SkillProjectOptionVm { path,
  label, git_root, registered }`). Selection is initialized once at boot from
  `git_repo_root_context()` and persists for the session across navigation, Refresh,
  and job reloads; choosing a folder validates it is a directory, resolves
  `git_repo_root`, resets only `project_skills`, and reloads its read.
- `install: SkillInstallFormVm { repository, repository_error, skill, skill_error,
  version, version_error, agent, agent_options, agent_error, scope,
  project_scope_available, project_scope_path, project_scope_note, all, force,
  command, can_install }`. `agent_options` is `gh_skill::supported_agents()` with
  `universal` first; the default agent is `universal`. `SkillScopeVm` is
  `Project | User`; Project is available only when the selected project resolves to a
  Git root, which becomes the install/update `cwd`; no selected Git root makes Project
  unavailable with a note and selects User. Validation uses
  `validate_github_repository`, `validate_gh_skill_token`, `validate_gh_skill_version`,
  and `validate_gh_skill_agent`; a skill name or `--all` is required.
- `user_export` / `project_export: SkillExportVm { command, included, skipped,
  warnings }` — separate copyable install commands for each scope's GitHub-backed rows
  (sorted by name). Pinned rows with a version use `--pin <version>`; unpinned rows
  with a version use `skill@version`; a pinned row without a version exports bare
  `skill` and adds a warning. Tokens are shell-quoted with single quotes when they
  contain characters outside `[A-Za-z0-9._/@:+-]`.
- `update_command`, `update_dry_run_command`, `update_cwd_note`, `job_running` — exact
  `gh skill update --all [--dry-run] [--force]` previews, the working directory
  (selected project Git root or user home), and the shared mutation gate.

Modal VMs:

- `ModalVm::SkillMigration(Box<SkillMigrationVm>)` — `source_name, source_path,
  source_scope, source_agents, github_backed, repository, version, pinned, agent,
  agent_options, scope, project_scope_available, project_scope_path,
  project_scope_note, force, command, can_apply, job_running, error`.
  `can_apply` requires a valid migration command and no running job; Project target
  requires a selected Git root.
- `ModalVm::ConfirmSkillRemoval(Box<ConfirmSkillRemovalVm>)` — `skill_name,
  source_path, target_agent, target_scope, can_remove, job_running, error`.

Adapter surface (`unity-core::toolchain::gh_skill`):

- `list_scoped(&ToolCli, Option<GhSkillScope>, cwd)` runs scoped
  `gh skill list [--scope user|project] --json ...` with prompts and the update
  notifier disabled; `list` remains the unscoped wrapper. Missing `gh` maps to
  `CLI_NOT_FOUND`, non-zero exit to `GH_SKILL_LIST_FAILED` with stderr detail,
  invalid JSON to `UNEXPECTED_OUTPUT`.
- `SUPPORTED_AGENTS`/`supported_agents()` carry the documented `--agent` ids with
  `universal` first. `migration_args`/`migration_spec` build `gh skill install` argv
  (never a shell) for GitHub sources (`owner/repo skill@version`, or `--pin <version>`
  for pinned rows) or local directories (`<path> <skill> --from-local`, requiring an
  existing directory with `SKILL.md`), with optional `--agent`, `--scope`, `--force`
  and the same gh env.
- `install_spec`/`update_spec` build argv through `ToolCli`/`CommandSpec`. Installs,
  updates, and migrations run as streamed `gh-skill-install`, `gh-skill-update`, and
  `gh-skill-migrate` jobs through `JobManager`. Completion reloads both scoped lists;
  there is no structured outcome table, the job card log carries the CLI output and
  completion raises the normal notice.
- Removal after migration is a controller filesystem action:
  `skills::remove_skill_directory(skill_name, path, allowed_roots)` validates the
  skill name/final component, absolute real directory (not symlink), `skills` ancestor,
  regular `SKILL.md`, and containment under an allowed root before `remove_dir_all`;
  failures use code `SKILL_REMOVE_FAILED` with detail. It runs only on explicit
  `ConfirmSkillRemoval`; `KeepSkillRemoval` closes without deleting.
- Validators live in `unity-core::versions`; the old `unity skill` adapter surface was
  removed.

Actions: `SkillRepositoryChanged(String)`, `SkillNameChanged(String)`,
`SkillVersionChanged(String)`, `SkillAgentChanged(String)`,
`SkillScopeChanged(SkillScopeVm)`, `SkillAllToggled(bool)`, `SkillForceToggled(bool)`,
`InstallSkillFromRepo`, `PreviewSkillUpdate`, `UpdateSkills`,
`SkillProjectSelected(String)`, `ChooseSkillProjectFolder`,
`OpenSkillMigration { scope, path, migrate_to_agents }`, `CloseSkillMigration`,
`SkillMigrationAgentChanged(String)`, `SkillMigrationScopeChanged(SkillScopeVm)`,
`SkillMigrationForceToggled(bool)`, `ApplySkillMigration`, `ConfirmSkillRemoval`,
`KeepSkillRemoval`. Retry targets are `read:skill-user-list` and
`read:skill-project-list`; controller messages also cover
`SkillProjectFolderPicked(Option<PathBuf>)`.

Gallery fixtures: `Skills`, `Skills · empty`, `Skills · installed`,
`Skills · project scope unavailable`, `Skills · no project selected`,
`Skills · project not a git repo`, `Skills · job running`, `Skills · loading`,
`Skills · error`, `Modal · skill migration`, `Modal · skill migration (local)`,
`Modal · confirm skill removal`.

## Toolchain contract

`ToolchainVm` is the one screen for the three external CLIs:

- `tools: Vec<ToolCardVm>` in `ToolId::ALL` order (Unity, YouTrack, GitHub);
  `installed`, `updates`, and `auth_attention` are counted from those same cards,
  so the summary strip cannot disagree with them.
- `unity_update_flow: CliUpdateFlowVm` — the Unity CLI self-update surface (channel,
  target, release notes, dry-run preview, apply, rollback command previews) rendered
  inline in the Unity card.
- `license: LoadState<LicenseVm>` — Unity license state shown below the Unity card's
  sign-in rows.
- `job_running` disables every review action; the job card owns Cancel.
- `ShellVm::update_available` is true when any tool's update state is Available; the
  sidebar shows a yellow dot on Toolchain while true.

`ToolCardVm { id, name, summary, identity, update, auth, release_url,
install_command, sign_in_command }`:

- `identity: LoadState<ToolIdentityVm>`; `ToolIdentityVm { installed, path, version,
  channel, detail, version_error, install_path, platform, runtime, build_date }`.
  The last four are Some only for Unity (platform is `platform arch`, build_date is
  formatted for display). A missing executable is `installed: false`;
  YouTrack and GitHub leave `version_error` empty there, while Unity may copy its CLI
  status error into `version_error` even when the tool is not installed. An installed
  tool whose version probe failed keeps `installed: true` and carries
  `version_error`. Unity reuses the app's CLI resolution; YouTrack and GitHub resolve
  from `PATH`, with no Settings override.
- `update: ToolUpdateVm { state, can_review, review_label }`;
  `ToolUpdateInfoVm` is `UpToDate { latest, release_url }` or
  `Available { current, latest, release_url }`. `can_review` is true when the check
  has an answer and no job is running.
- `auth: ToolAuthVm { state }`; `ToolAuthInfoVm { configured, accounts }` and
  `ToolAuthRowVm { host, login, active, status, tone, detail }`. `status` is the
  controller's normalized state word (`authenticated`, `stale`, `expired`,
  `invalid`, `not configured`), not the tool's raw text (YouTrack's
  `invalid token: 401` becomes `invalid`, and gh's `success` becomes
  `authenticated`). `detail` carries the tool's extra text where it has one: the raw
  YouTrack status, gh's token source, scopes, and `git_protocol`, or Unity's
  credential source.
  `tone` maps the state to success/warning/danger/neutral. No token is read or
  stored: `gh auth status` is
  parsed down to host, login, scopes, and token source, and the masked token is
  dropped.
- `install_command` exists only for YouTrack or GitHub when not installed; a missing
  Unity card uses the Install Unity CLI button (`OpenInstallCli`) instead. `sign_in_command`
  is always the tool's own `auth login` command, shown as copy text when the tool is
  not signed in or an account's tone is warning or danger.

Reads:

- Two per tool: `ReadKind::ToolIdentity(ToolId)` (local path/version) and
  `ReadKind::ToolNetwork(ToolId)` (auth + update check). The network read returns
  both answers in one message, but the controller applies them independently, so an
  auth failure never blanks the update row or the reverse.
- Retry targets are `read:tool-identity-<tool>` and `read:tool-network-<tool>`;
  entering or refreshing the page ensures both. The error's embedded Retry repeats the
  failed read id (the network id re-runs auth and update together); the retry icon on a
  failed update or sign-in row emits `RetryToolNetwork(ToolId)`, which re-reads only
  that tool's pair and leaves the release-notes cache alone. A missing tool is a no-op.
  The identity row's icon keeps the page-level `RefreshToolchain`; a version-probe
  failure has no controller retry target, so it shows no Retry action.
- Entering the page starts the identity reads first and then the network reads, so the
  local version appears without waiting for GitHub or YouTrack. One tool's failure
  leaves the other cards intact. A tool the identity read already reported missing
  never gets a network read, and a network answer that lands after the identity said
  the tool is gone is dropped: the rows reset to Idle instead of turning into
  CLI_NOT_FOUND errors the page never shows.
- The review's notes read is `read:tool-notes`; its `RetryRequest::ToolNotes` keeps
  the tool, current, target, and channel the dialog was opened with. The generic review
  modal is used by YouTrack and GitHub; Unity's inline card flow supersedes it.

Update review:

- `ToolUpdateModalVm { tool, name, current, target, notes, method, command,
  command_kind, command_note, release_url, can_apply, blocked_reason, job_running }`.
- `notes: LoadState<ToolNotesVm>`; `ToolNotesVm { releases, latest_only,
  breaking_count }` and `ToolReleaseNotesVm { version, published_at, url, sections,
  breaking, raw, parse_empty }`. `releases` is newest first. `parse_empty` makes
  the dialog show `raw` instead of an empty release card; `latest_only` renders
  "only the newest release is shown".
- `can_apply` is true only when the target is newer than the current version (a
  review opened from an up-to-date card is read-only, whatever its plan says), the
  notes are Ready, the plan carries a runnable spec, and no job is running.
  `command_kind` is `Run` for a plan with a spec and `Copy` otherwise.
  `blocked_reason` always explains a disabled Update.
- Unity notes come from `unity self-update --changelog` (the existing changelog
  parser). YouTrack and GitHub notes come from the GitHub releases API through `gh
  api` when `gh` is installed, else `curl`, and use the dedicated release-note
  parser. Within the 30 releases the fetch requests, every release between current
  and latest is kept, so a large jump shows the intermediate notes instead of only the
  newest. Reviewed notes are cached per `(tool, target)` for the session and cleared
  by the page Refresh.
- Possible breaking changes: the dedicated parser counts only an explicit
  `BREAKING CHANGE` / `Breaking:` marker or a heading containing "breaking";
  generic removal/rename wording is not enough. Unity keeps its existing changelog
  heuristic.
- Jobs are `tool-update-unity`, `tool-update-youtrack`, and `tool-update-gh` and
  stream into the shared job card. A successful job closes its review and re-reads
  that tool's identity and network rows (Unity also refreshes the sidebar CLI status);
  a failed or cancelled job keeps the review open. If the re-read version still equals
  the version from before the job, the controller posts an info notification that the
  CLI reported no version change.
- `ApplyToolUpdate` refuses when the notes are not Ready, the plan has no spec
  (copy-only), or another job is running. An update never starts without the reviewed
  notes.

Plans (`unity-core::toolchain`):

- Unity: `unity self-update --yes` for the target version and selected (or installed)
  channel; `Toolchain::update_on(kind, Some(channel))` lets the inline channel picker
  refresh the Unity update check on the chosen channel. The inline flow uses the same
  release-notes gate as the CLI self-update flow.
- YouTrack: `youtrack update --yes --json`. The shell pipeline in the check's
  `upgradeCommand` is never executed.
- GitHub: Homebrew (`brew upgrade gh`), Scoop (`scoop update gh`), and WinGet
  (`winget upgrade --id GitHub.cli --exact --silent --accept-source-agreements
  --accept-package-agreements`) run as child processes; WinGet's note says Windows may
  ask for elevation. Chocolatey (`choco upgrade gh -y`), apt, dnf, pacman, and apk
  are copy-only because they need administrator rights. An install no probe attributes
  is copy-only and points at the install docs. The app never runs `sudo`, `pkexec`,
  or a UAC helper.
- Install-method probes run lazily when the review opens, never on page load, and only
  for the current platform.

## Error contract

Every failed read and failed job reaches the UI as `UiError`:

- `code: String` — the CLI's stable machine code, passed through unchanged.
  Adapter failures use `CLI_NOT_FOUND`, `SPAWN_FAILED`, `UNEXPECTED_OUTPUT`,
  `INVALID_INPUT`, or `INTERNAL`.
- `message: String` — the CLI's own (localized) text, never rewritten.
- `detail: Option<String>` — the CLI's `detail` plus a code-specific guidance
  paragraph appended by the controller.
- `action: Option<ErrorActionVm>` where
  `ErrorActionVm { label, command, kind }`:
  - `label` is the button text.
  - `command` is the exact command the CLI named as `remediation`, when it
    named one. It is displayed and copied only; the app never executes a
    command from an error.
  - `kind` is one of `Retry(id)`, `SignIn`, `OpenSettings`, `PickVersion`,
    `OpenEditor`, `EnterToken`, `InstallGit`, `ShowCommand`, `Confirm`,
    `ShowBusy`, `AnswerDialog`, `FixPermissions`.

Resolution order in `unity-core::errors::remediation_for`:

1. The CLI's own `remediation` field (`UnityError.extra["remediation"]`), as a
   copy-only command (`ShowCommand`).
2. Exit `18`: the CLI's dialog signal wins over a streamed `EDITOR_TIMEOUT` code
   (1.1.0), so a blocked command or close always offers the dialog action.
3. The stable `code` table: auth codes → Sign in; `NETWORK_UNREACHABLE`,
   `VCS_PROVIDER_UNREACHABLE`, and `AUTOMATION_SERVER_ERROR` → Retry (the
   automation hint forbids replaying a start or trigger); `INSTALL_LOCKED`, `TIMEOUT`,
   `EDITOR_TIMEOUT` → Retry; `RELEASE_NOT_FOUND` → Pick another version;
   `EDITOR_UNREACHABLE` → Open a project; `EDITOR_BUSY` / `UNAVAILABLE` /
   `STATUS_SAFE_MODE` → Show status; `AWAITING_INPUT` / `EDITOR_BLOCKED_BY_DIALOG` /
   `PROJECTS_CLOSE_BLOCKED_BY_DIALOG` → Answer the Editor dialog;
   `INVALID_COMMAND_ARGS` → Show the command and name the proxy/PAC variable;
   when the CLI does not repeat the invocation, the adapter attaches the exact
   attempted `CommandSpec` to the error and the action copies that; with no
   command attached, no ShowCommand action is rendered;
   `EDITOR_NOT_INSTALLED` → Install that version;
   `NOT_A_PROJECT` → Choose a project;
   `PROJECTS_REMOVE_NOT_FOUND` → Refresh the project list;
   `VCS_TOKEN_REQUIRED` → Enter a token (env var or `--git-token-from-stdin`,
   explicitly not a Unity sign-in); `GIT_START_FAILED` → Install git;
   `LOCAL_STORE_UNWRITABLE` → Fix permissions;
   `LINK_VCS_DELETE_REMOTE_REQUIRES_YES` → Confirm explicitly;
   `INSTALL_HEADLESS_UNAVAILABLE` → Pick another version or clear headless;
   `BAD_ARGS` → Show the command.
4. Exit-code semantics for unknown codes (`2`, `3`, `7`, `9`, `12`, `14`, `17`,
   `18`). Exit `11` is deliberately absent: 1.1.0 moved several different
   not-found failures onto it, so the code must name the target. Exit `19`
   (`PARTIAL_RESULT`) is retryable but stays generic until preflight lands
   (OPS-28). Exit codes outside that table stay generic.

Retry is a controller-side target, not a closure in the view model:

- `UnityError::is_blocked_by_dialog()` keys on exit `18` or the three dialog
  codes. `close_editor_spec` / `close_project_spec` exist in the adapter but no
  Processes flow wires them yet; when it lands, 1.4.0's default no-force close
  leaves the Editor open on unsaved scenes or Prefab Stage edits (exit `6`),
  while `--force` still implies `--discard`. The dialog must offer explicit
  Save, Discard, and Keep open choices, never add `--force` on its own, and a
  dialog-blocked or unsaved-work close never offers Retry.

- The controller keeps `retry_targets` keyed by the stable read id carried in
  `ErrorActionKind::Retry("read:…")`. Parameterised reads (`modules`,
  `dialog-modules`, `preview-install`) keep the request they started with, so
  Retry repeats exactly what the user saw fail.
- No target means no Retry button; a successful retry clears the target.
- A job that already started a mutation is never offered Retry. Every job in
  this app (CLI install/update, Editor/module install, sign-in, project upgrade)
  is in that category. Jobs can still show non-retry actions (for example Enter
  a token) and always show their code.

Network errors name the proxy the CLI will use. The app has no proxy setting of
its own; the controller reports `UNITY_PROXY` (or `HTTPS_PROXY`, `HTTP_PROXY`,
`ALL_PROXY`) from the environment with credentials redacted. With no configured
proxy, the hint says the app has none and names the CLI's env vars and persisted
`unity config proxy` setting instead.

Gallery fixtures: `Error · actionable (retry)` and `Error · unknown code`, plus
the failed job fixture that has no Retry.

## Platform constraints to design around

- Dialogs replace the shell as full-screen views. Do not design stacked overlays
  above the scrollable shell; the shell composes the notification rail and toast
  inline, and dialogs remain standalone screens.
- Tables are built from header/row containers, not `iced::widget::table`, so rows use
  the app's component vocabulary.
- Text scaling is a user preference. Components must tolerate 100–150% text
  without clipping critical actions.
- Changelog and release-note Markdown is displayed as plain, selectable text.
  Markdown rendering is deferred (OPS-54) until the UI can own a persistent parse
  cache across view rebuilds.
- Windows: the release binary is a GUI-subsystem app with no console, so every
  CLI child must be spawned through `unity_core::process::hidden`. Otherwise
  Windows creates a console window per invocation, and a page's read batch
  flashes a terminal on each tab open/switch.
- Linux: CLI commands read the stored sign-in through the CLI's resident auth
  broker; without it each command reads the Secret Service keyring itself and a
  locked keyring asks to unlock once per command. The app runs
  `unity auth broker ensure` before its first credential read and before
  `unity open`. `UNITY_NO_AUTH_BROKER` disables that sharing, so it is surfaced
  as a notification.

## Design gallery

```bash
cargo run -p unity-hub-ui --bin unity-hub-design-gallery
```

The gallery renders every fixture without a Unity CLI and is the fastest way to
review loading/error/modal/job states against Figma. It covers the notification rail,
the inline toast, and the four notification action states without a CLI installed.
`cargo test -p unity-hub-ui` also constructs every fixture, so a broken screen fails
CI without opening a window.

Environment variables for review:

- `GALLERY_FIXTURE=<index>` opens a specific fixture.
- `GALLERY_FONT=Tahoma` renders every fixture with a system font family.
- `GALLERY_TEXT_SCALE=1.5` renders every fixture at a larger text size.
- `GALLERY_HEIGHT=<px>` opens a taller window.
- `GALLERY_SCREENSHOTS=<dir>` captures every fixture from inside the gallery
  window as raw RGBA (`NN-WxH.rgba`) and exits. Convert one with
  `magick -size WxH -depth 8 rgba:<file> out.png`.
