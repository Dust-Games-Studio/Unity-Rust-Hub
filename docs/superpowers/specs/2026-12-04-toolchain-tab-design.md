# Toolchain tab — design

Date: 2026-12-04
Status: proposed (awaiting approval)

## Intent

Unity Rust Hub is the daily driver for the Unity CLI. Two more CLIs are now part of
the same daily work: `youtrack` (YouTrack data and the Dust Games board) and `gh`
(GitHub PRs, releases, and API access). Today the Hub can only see, update, and
sign in the Unity CLI, and it says nothing about the other two.

The Toolchain tab is one screen that answers, for each of the three CLIs:

- Is it installed, which version, and where is it?
- Is a newer release available?
- Am I signed in, and as whom?
- What does the available release change, and does it break anything?
- Can I update from here, or do I need a terminal?

The point is not to become a general package manager. It is to keep the small set of
CLIs this Hub depends on visible and current, and to make "update" a reviewed action
instead of a terminal round-trip.

## Goals

- A new **Toolchain** page with three cards: Unity CLI, YouTrack CLI, GitHub CLI.
- Per card: installed path, version, update availability, authentication state, and
  the release notes for the available version.
- A shared update review modal that shows release notes and possible breaking changes
  **before** the update is enabled, matching the Unity self-update posture.
- Updates run where the CLI or a user-level package manager can do it safely; every
  other case shows the exact copyable command and the release page.
- Graceful partial failure: one missing CLI, one offline update check, or one expired
  token never blanks the other cards.
- Cross-platform (Linux, macOS, Windows) and usable offline.

## Non-goals

- Installing a missing CLI automatically. v1 shows the install command and link;
  Unity keeps its existing install flow on Overview.
- Interactive sign-in or token entry. Auth is read-only; each card offers its
  `auth login` command as copy text.
- Privilege escalation. The app never invokes `sudo`, `pkexec`, or a UAC helper.
- Background polling, scheduled checks, or auto-update on launch.
- Managing other tools (node, go, git, editors).
- Replacing the Overview Unity card or the existing Changelog page. Toolchain is
  additive and reuses the same commands, not a second implementation in core.
- A general shell or arbitrary command runner.

## Anti-goals

- Updating a CLI without showing what the target release changes.
- Reading, storing, or rendering a token. Auth output is parsed for status only.
- Claiming a release "breaks" something the notes do not say. The card says
  "possible breaking change" with the Changelog page's wording for Unity and a
  stricter explicit-marker rule for GitHub-hosted notes.
- Running YouTrack's `upgradeCommand` JSON string. It is a shell pipeline; the app
  runs `youtrack update --yes` and shows the fallback text instead.
- Running an update in the background while the user is elsewhere.

## Constraints

- Layer rules from `AGENTS.md`: core adapter → model contract → controller → UI.
  The UI never sees `UnityError`, command specs, or raw JSON.
- CLI-as-source-of-truth. Everything is an argv array passed to
  `CommandSpec`; nothing is interpolated into a shell string.
- Reads go through the single serialized reader with a 30 s deadline. GitHub
  release fetches get a 20 s timeout. Updates go through `JobManager` and share the
  one job slot.
- No new HTTP dependency. Release metadata comes from the GitHub REST API through
  `gh api` when an authenticated `gh` exists, else through `curl` (present on
  Linux, macOS, and Windows 10+). Both calls are read-only.
- Tokens never reach the app. `gh auth status` output contains a masked token; it is
  parsed for account/host/scopes and the field is dropped.
- Anonymous GitHub API limit is 60 requests/hour per IP. Release lookups are cached
  for the session and only run on page load, refresh, or opening a review modal.
- Windows children go through `process::hidden`; children never open a console.
- The app must remain usable when the network is down: local version and auth still
  render, remote checks show a retryable row.

## Approaches considered

### A. Normalized toolchain adapter (chosen)

A `toolchain` module in `unity-core` defines `ToolKind` and one normalized
`ToolSnapshot` shape. Each tool has a small adapter that builds its commands and
parses its output. The controller maps that shape once; the UI draws one card type.
The public `ToolId` lives in `unity-hub-model`; the controller owns the one-line
`ToolId → ToolKind` mapping so neither crate depends on the other.

- **Trades:** most structure up front, including a command/parse layer for two new
  CLIs and a platform probe table for gh.
- **Buys:** one view model, one changelog modal, one update gate, and a place to add
  a fourth tool later without touching the page.
- **Chosen because:** the three tools differ enough in command surface that a UI-level
  aggregation would leak three shapes into the view contract and duplicate the
  changelog/breaking logic.

### B. UI aggregator over existing Unity code

The page reuses Unity's existing overview state directly and adds two thin cards for
youtrack and gh.

- **Trades:** faster to first render, no normalization.
- **Costs:** three differently-shaped cards in the model, changelog handling twice,
  and the Unity update flow wired from two places. Rejected.

### C. Status-only page

Version, auth, update availability, and an external release-notes link; update
commands copy-only everywhere.

- **Trades:** smallest surface.
- **Costs:** drops the in-app changelog and breaking-change analysis, which is half
  of the request. Rejected.

## Design

### Core: `unity-core/src/toolchain/`

A new module, not a new crate. `unity-core` keeps its name for now; the module is
namespaced so a later extraction is mechanical. It uses the existing
`CommandSpec`, `process::hidden`, `run_command`, envelope parsing, the existing
Unity changelog parser for Unity notes, and a dedicated GitHub release-note parser
for the other two.

```rust
// Core-side kind. The public `ToolId` lives in unity-hub-model.
pub enum ToolKind { Unity, YouTrack, GitHub }

pub struct ToolSnapshot {
    pub kind: ToolKind,
    pub installed: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub channel: Option<String>,          // Unity only
    pub update: ToolUpdate,
    pub auth: ToolAuth,
    pub detail: Option<String>,           // e.g. commit/build date
}

pub enum ToolUpdate {
    Unknown,
    UpToDate { latest: String },
    Available { current: String, latest: String, release_url: Option<String> },
    Failed { message: String },
}

pub enum ToolAuth {
    Unknown,
    NotConfigured,
    Accounts(Vec<ToolAccount>),
    Failed { message: String },
}

pub struct ToolAccount {
    pub host: String,          // URL for youtrack, host for gh, "Unity" for unity
    pub login: String,
    pub active: bool,
    pub status: AuthState,     // Authenticated | Stale | Expired | Invalid | NotConfigured
    pub detail: Option<String>,// token source, scopes, instance alias
}

pub struct ToolRelease {
    pub version: String,
    pub tag: String,
    pub url: Option<String>,   // Unity has no per-release URL
    pub published_at: Option<String>,
    pub notes: String,         // Markdown body
}

pub struct ToolReleaseSet {
    pub releases: Vec<ToolRelease>, // newest first, newer than installed
    pub latest_only: bool,          // true when the list read fell back
}
```

Per-tool adapters:

| Tool | Version read | Update check | Auth read |
|---|---|---|---|
| Unity | existing `unity version --format json` | existing `self-update --check` on the installed channel | existing `auth status` |
| YouTrack | `youtrack -v` (human line, parsed) | `youtrack update --json` (no `--yes`) | `youtrack auth status --json` |
| GitHub | `gh --version` (human first line) | GitHub releases API for `cli/cli` | `gh auth status --json hosts` |

Unity update notes keep using `self-update --changelog`, so the existing provider and
parsing stay authoritative. YouTrack and GitHub notes come from
`GitHub API /repos/{owner}/{repo}/releases/{latest|tags/vX.Y.Z}`.

#### Discovery

- Unity: existing resolution (Settings override, then PATH), unchanged.
- YouTrack and GitHub: PATH lookup by executable name, plus the resolved absolute
  path for display. No custom path override in v1; Settings keeps the Unity path only.
- Missing executable is a normal card state, not a page error.

#### GitHub release fetch

`github.rs` owns one read:

1. If `gh` is installed and at least one host is authenticated, run
   `gh api repos/{repo}/releases?per_page=30`; otherwise run
   `curl -fsSL --max-time 20 -H "Accept: application/vnd.github+json"` against the
   same URL. One request returns every newer release, so a large jump such as
   youtrack 0.8.2 → 1.1.0 shows the intermediate 0.9/1.0 notes where a breaking
   change may actually live, not only the newest note.
2. Parse `tag_name`, `name`, `body`, `html_url`, `published_at`, `prerelease`.
   Keep releases newer than the installed version, up to the tool's reported latest,
   newest first. Compare tags with a tolerant numeric comparator (leading `v`,
   two- and three-part versions, prerelease suffix ordering).
3. If the list read fails or returns nothing usable, fall back to
   `/releases/latest` and label the modal "only the newest release is shown".
4. Cap each body (for example 256 KiB) and mark it truncated; the modal shows the
   truncation note.
5. Failure is a typed error with a retry action; the release URL is still offered so
   the user can open it in the browser through the existing OS opener.

The repo constants are `JetBrains/youtrack-cli` and `cli/cli`. For YouTrack, the
version from `youtrack update --json` is authoritative; the API only fetches the
notes that match it. If the list read is unusable, the latest release is shown with
a "only the newest release is shown" note.

Unity has no per-release URL: `self-update --check` returns no URL and
`--changelog` returns only a version and Markdown. Unity's `ToolRelease.url` is
`None`, its `published_at` is `None`, and the modal omits "Open release page" —
the in-app notes are the source. YouTrack and GitHub use the release `html_url`.

#### Release-note parsing

The existing `changelog::parse_changelog` is tuned to Unity's CLI notes and is not
enough for GitHub release bodies: real `cli/cli` notes use `##` sections, prose
paragraphs, numbered lists, and fenced command examples. v2.106.0, for example, is
mostly prose and numbered security items, which the Unity parser would drop.

- **Unity** keeps using `changelog::parse_changelog` unchanged, including its
  removal/rename wording heuristic.
- **GitHub-hosted notes** use a dedicated `release_notes` parser in the toolchain
  module. It treats `##`/`###` as section headings, takes bullets and numbered
  items as entries, keeps prose paragraphs as entries under the current heading,
  ignores lines inside fenced code blocks, and strips inline Markdown like the
  existing parser does. If it produces no entries, the modal shows the raw Markdown
  body instead of an empty card.
- **Possible breaking changes** use a stricter rule for GitHub notes: only an
  explicit marker (`BREAKING CHANGE`, `**Breaking:**`, `Breaking:`) or a section
  whose heading contains "breaking" counts. Generic removal/rename wording is
  disabled, and chore/dependency/docs/new-contributor/installation sections are
  ignored. Without this, "chore: remove the unused .teamcity.yml" would be presented
  as breaking and erode trust. A security section is shown normally but is not
  labelled breaking unless its own text says so.

The UI labels the result **Possible breaking changes**, with the parser's reason per
entry. A body with no matches shows "The release notes do not mark any breaking
change", never "safe to update".

#### gh install method and update action

`gh` has no self-update. The review modal probes the install method lazily, only
after the user asks to review the update:

| Method | Probe (read) | Action |
|---|---|---|
| Homebrew | `brew list --versions gh` | run `brew upgrade gh` |
| Scoop | `scoop which gh` | run `scoop update gh` |
| WinGet | `winget list --id GitHub.cli --exact` | run `winget upgrade --id GitHub.cli --exact --silent --accept-source-agreements --accept-package-agreements` |
| Chocolatey | `choco list --local-only gh` | copy `choco upgrade gh -y` |
| Debian/Ubuntu | `dpkg-query -S <path>` | copy `sudo apt install --only-upgrade gh` |
| Fedora/RHEL | `rpm -qf <path>` | copy `sudo dnf upgrade gh` |
| Arch | `pacman -Qo <path>` | copy `sudo pacman -S --needed github-cli` |
| Alpine | `apk info -W <path>` | copy `sudo apk upgrade github-cli` |
| Unknown | none | copy the release URL and platform install docs |

"Run" means user-level, no password. WinGet can still show an OS UAC prompt for a
machine-scoped package; that prompt is the user's OS decision, and the app neither
suppresses nor automates it. A probe failure or an ambiguous result falls back to
copy-only. Probe commands are reads with a 10 s timeout and never run on page load.

YouTrack's own `update` command detects Homebrew/Scoop/Chocolatey/WinGet/npm/
go install/install script and upgrades through that channel. The app runs
`youtrack update --yes --json`; it never runs the `upgradeCommand` string from the
check JSON, because that is a shell pipeline.

Unity applies with `self-update --yes` plus the target version (and the installed
channel when the CLI reported one), exactly as Overview does.

### Update flow

1. Entering the page starts two independent reads per tool:
   - an **identity** read (resolved path and version) that is local and fast;
   - a **network** read that returns authentication status and the update check as
     two independent outcomes.

   This keeps the local version visible while a GitHub/YouTrack request is still in
   flight, and lets auth fail without hiding the update row (or the reverse). Each
   row has its own loading and error state.
2. "Review update" opens the update modal. The modal loads the release notes and, for
   gh, the install method. The primary action stays disabled until the notes have
   loaded.
3. The modal shows: current → target, release source and publish date (when the
   source has one), possible breaking changes, one section group per release version,
   the exact command, and the release page when a URL exists.
4. Apply starts a job (`tool-update-unity`, `tool-update-youtrack`,
   `tool-update-gh`) with the exact command in the job card. Cancel is available.
5. On a terminal job state, the controller re-reads that tool's version and auth and
   raises a toast. YouTrack is only reported "updated" when the version actually
   changed; otherwise the CLI's own instructions are shown as a warning, not a
   success.
6. The page-level Refresh repeats the checks; a release-notes cache is invalidated
   when the target version changes or the page is refreshed.

### Authentication display

- **Unity**: existing signed-in/signed-out/stale states, user name and email.
- **YouTrack**: every configured instance from `auth status`, with alias, URL,
  login/full name, and the CLI's status string (`authenticated`, `invalid token: …`,
  `not configured: …`). The active instance is marked.
- **GitHub**: every host and account from `auth status --json hosts`, with login,
  active marker, token source (keyring, env, file), and scopes. The masked token is
  never parsed into the view model.
- Every card offers its `auth login` command as copy text. The Unity card may also
  reuse the existing sign-in job; the other two stay copy-only in v1.
- Auth read failure is a row-level message with a copy-login hint, not a card failure.

### Missing and partial states

| State | Card shows |
|---|---|
| Not installed | "Not installed", install command copy, release/install link; update/auth rows hidden |
| Installed, check failed | Version and auth still visible; update row "Could not check" + Retry + release link |
| Auth failed | Update row unaffected; auth row "Could not read sign-in state" + copy login |
| Notes failed | Modal shows the error, Retry, Open release page when a URL exists; Apply disabled |
| Up to date | "Up to date" badge and a read-only "Review latest notes" action |

### Model (`unity-hub-model`)

- `Page::Toolchain` joins `Page::ALL` (10 destinations). Sidebar order: Overview,
  **Toolchain**, Editors, Projects, Templates, Processes, Skills, Diagnostics,
  Changelog, Settings. Icon: the existing `TERMINAL` glyph.
- `PageVm::Toolchain(ToolchainVm)`.
- `ToolchainVm { tools: Vec<ToolCardVm>, summary: ToolchainSummaryVm }`, with the
  vector in fixed order (Unity, YouTrack, GitHub) so the layout is stable.
- `ToolId` is defined here, because this crate has no dependencies and the UI must
  name the tool in an action. `unity-core` defines `ToolKind`; the controller owns
  the mapping. There are two small parallel enums, not a stringly-typed action.
- `ToolCardVm { id, name, summary, installed, version, path, channel, update:
  ToolUpdateVm, auth: ToolAuthVm, release_url: Option<String>, install_command,
  sign_in_command }`.
- `ToolUpdateVm { state: LoadState<ToolUpdateInfoVm>, latest, can_review, review_label }`.
- `ToolAuthVm { state: LoadState<Vec<ToolAuthRowVm>> }`, `ToolAuthRowVm { host,
  login, active, tone, detail }`.
- `ModalVm::ToolUpdate(Box<ToolUpdateModalVm>)` containing the tool, target,
  notes state (one or more releases, newest first), aggregated possible breaking
  changes, command, command kind (`Run` or `Copy`), release URL, and `can_apply`.
- Actions carry `ToolId`, never an index: `RefreshToolchain`,
  `ReviewToolUpdate(ToolId)`, `ApplyToolUpdate(ToolId)`,
  `CopyToolUpdateCommand(ToolId)`, `CloseToolUpdate`. `OpenExternalUrl(String)`
  already exists for release pages.

### Controller (`unity-hub-controller`)

- `ToolchainState` holds the identity and network outcomes per tool, a
  `Loadable<ToolReleaseSet>` per modal, and a session cache keyed by
  `(ToolId, target_version)`.
- **Two reads per tool**, with separate read kinds and retry keys:
  `ReadKind::ToolIdentity(ToolId)` (path/version) and
  `ReadKind::ToolNetwork(ToolId)` (auth + update check). The network read returns
  both outcomes in one message, but each row is applied independently, so an auth
  failure and an update success coexist.
- `ensure_page(Page::Toolchain)` queues all identity reads first, then the network
  reads (cached update checks may be reused); `refresh_page` forces both. Retrying
  an auth or update row re-runs that tool's network read only.
- The review modal's release-notes read is separate again; Apply is refused until it
  succeeds and, for gh, the install method is decided.
- Update jobs go through `JobManager` with the exact `CommandSpec`; the post-job
  hook re-reads that tool's identity and network rows only.
- Identity reads are local and cheap. Auth for YouTrack is network, so the network
  read is allowed to fail or time out without affecting the version row.

### UI (`unity-hub-ui`)

- Header: "Toolchain" / "Version, updates, and sign-in state for the CLIs this Hub
  drives." with a Refresh action.
- Summary strip: installed count, updates available, sign-in attention.
- Three full-width cards in one column, each with a header (icon tile, name,
  path, version badge, status dot), a three-row detail grid (Version, Update,
  Sign-in), and actions (Review update, Open release notes, Copy sign-in command).
  Status is always text + tone, never color alone.
- The update modal uses the same vocabulary as the existing changelog and rollback
  modals: title with `current → target`, a danger-toned "Possible breaking changes"
  callout aggregated across the shown releases, one collapsible section group per
  release version, raw-Markdown fallback when the parser finds no entries, command
  preview, and a footer with Cancel / Open release page (when a URL exists) /
  Copy command or Update. Long notes scroll inside the modal body.
- Loading, empty, error, missing, up-to-date, multi-account, copy-only, and
  breaking-change states get fixtures. `every_fixture_renders` covers the gallery.
- No new component vocabulary: `card_with`, `badge`, `notice`, `button`,
  `stat_strip`, `scroll`, `empty`, `error_text`, `hint` from `components.rs`.

### Docs and tests

- README feature bullet; `docs/design/contract.md` screen inventory updated to ten
  destinations and the new modal.
- Core unit tests: exact argv for every new spec; YouTrack version/update/auth
  parsing; gh version/auth parsing; GitHub release JSON and URL construction; install
  method classification from probe output; the GitHub release-note parser on prose,
  numbered lists, `##` sections, and fenced code; the strict breaking rule ignoring
  a chore "remove ..." line and honoring an explicit "breaking" heading; Unity's
  parser behavior unchanged; truncation and the empty-parse raw fallback.
- Controller tests: `App::boot()` + `view_model()` for three cards, partial failure,
  apply gating until notes load, post-job refresh, and cache invalidation.
- UI: one fixture per state above; the existing gallery test renders them.
- No test calls a live CLI. An ignored live check may cover read-only
  `youtrack update --json` and `gh auth status --json` on a developer machine.
- Standard gates: `cargo fmt --all`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo build -p unity-hub`.

## Decisions already made

- Approach A (normalized adapter).
- gh: run safe user-level upgrades; copy the exact command for privileged package
  managers. No sudo/pkexec.
- Toolchain is additive: Overview's Unity card and the Changelog page stay.
- Auth is display + copy-login, not an interactive login flow.
- No new HTTP crate; release notes come from the GitHub API via gh/curl.
- Public `ToolId` in the model, core-side `ToolKind`, mapped in the controller.
- Two reads per tool: identity (local) and network (auth + update), with notes on
  demand.
- GitHub notes use a dedicated release-note parser, not the Unity changelog parser.
- Unity has no per-release URL; its modal is the only release-notes surface.

## Left to the builder

- Exact card and modal dimensions, spacing, and copy.
- Whether the release fetch prefers `gh api` or `curl` per platform (the design
  prefers gh when authenticated, curl otherwise).
- Exact truncation limit for release bodies.
- Whether to extract the module into a separate crate later; not now.
