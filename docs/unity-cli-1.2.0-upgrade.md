# Unity CLI 1.2.0 upgrade audit

The app was aligned to Unity CLI `1.1.0` and shipped as `v0.4.0`. The installed
CLI is now `1.2.0` (stable, build 2026-12-02), so this document records the
breaking changes, the compatibility work, the deferred features, and the order
to pick them up.

The tracking epic is **OPS-23 — CLI 1.2.0 compatibility and upgrade backlog** on
the Operations board, tagged `unity-rust-hub`.

## Verification

- `unity --version` reports `1.2.0`; `unity version --format json` reports
  channel `stable` and platform `linux`.
- `unity self-update --check` reports current = latest = `1.2.0`.
- The notes were read from `unity changelog --target 1.2.0`.
- `unity commands --format json` reports `data.schemaVersion = 1`, 53 commands,
  and the new `choices` / `required` fields (only `bug`, `build`, and `shell`
  carry `choices` today).
- `unity preflight --help` and `unity license server --help` were read; neither
  command was run. `preflight` calls `auth status`, which can start the auth
  broker described in
  [`docs/investigations/2026-11-06-systemd-creds-polkit-prompts.md`](investigations/2026-11-06-systemd-creds-polkit-prompts.md).
- `unity license servers --format json` answers with an empty list; `unity
  license server status` answers `LICENSE_SERVER_NOT_CONFIGURED` on this
  machine, which is a normal "no floating server" answer, not a failure.
- `cargo fmt --all`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo build -p unity-hub` pass.
- The ignored live suite's command-surface test was run and passed:
  `cargo test -p unity-core --test live app_command_surface_is_still_exposed -- --ignored`.
  The remaining live tests (which start the auth broker) were not run in this
  pass.

## Breaking changes

| 1.2.0 change | App impact | Verdict |
|---|---|---|
| `pipeline cloud-build builds timeline` lists each phase's parts (`waiting.queuedSeconds`, `cacheSave.packSeconds`, `upload.artifactUploadSeconds`) as their own rows; a part that did not run has no row. The `cacheRestoreResult` row is gone; JSON is unchanged. | The app does not call `timeline`; the Cloud Build page is OPS-19. | **Inert now.** OPS-32 records the parser rule: total only rows whose `phase` has no `.`, and read `cacheRestoreResult` from JSON only. |
| **Breaking:** `pipeline cloud-build` and `pipeline automation` report HTTP 5xx (including the token exchange's 502/503/504) as `AUTOMATION_SERVER_ERROR` with exit `6` instead of `NETWORK_UNREACHABLE` with exit `7`. Exit `7` now means only unreachable, timed out, or 408/429. | The app does not call either subtree yet, but the error table already knows `NETWORK_UNREACHABLE` as the retryable network code. | **Mapped now.** `AUTOMATION_SERVER_ERROR` is in `ERROR_CODES` and maps to Retry with "never re-run a start/trigger" guidance. |
| Flat Editor command names (`editor_status`) are deprecated in favour of `<group> <name>` (`editor status`). They warn once per run and stop working in the next major. `UNITY_CLI_DEPRECATIONS=error` turns any deprecated command, option, value, or environment variable into exit `2` with `DEPRECATED_USAGE`. | The app does not call `unity command` yet (OPS-11); the registry has no flat names. | **Recognised now.** `DEPRECATED_USAGE` is in `CLI_CODES`; exit `2` keeps the `BAD_ARGS` "Show the command" remediation. Use grouped names when OPS-11 lands. |

Unmarked but compatibility-relevant:

- **New exit `19` `PARTIAL_RESULT`.** `unity preflight` answers with exit `19`
  and `PREFLIGHT_PARTIAL` when some sections could not be read; `0` when every
  section was read, `6` when none were. Exit `19` is in `surface::EXIT_CODES`
  as retryable, with no dedicated remediation until the preflight card lands
  (OPS-28).
- **`unity commands` schema.** `data.schemaVersion` is the major version of the
  listing's schema. The ignored live suite now asserts it equals `1`, so a
  shape change fails loudly (OPS-27).
- **`unity plugin` runtime fields.** Every row carries
  `requiredRuntimeVersion` (null when nothing is blocked) and
  `blockedByCliVersion`. No Plugins page exists yet; the field is for that page.
- **`unity install` / `install-modules` download cache.** Set
  `UNITY_DOWNLOAD_CACHE` or `unity config set downloadCache <folder>` to reuse
  downloads across runs and CI jobs. The app can pass the env var per job
  without changing global CLI config (OPS-30).
- **`unity license server`.** `status`, `health`, `set`, `enable`, and
  `disable` are new. `set`/`enable`/`disable` need administrator rights, so
  the app may show the command but must never elevate (OPS-29).
- **`unity templates info` / `list`.** They now report the local template copy's
  version when the registry no longer lists it; the registry's newest stays in
  `remoteVersion` (OPS-31).
- **`unity projects create`** no longer fails `LICENSE_CHOICE_REQUIRED` when a
  healthy floating license server is configured; the machine summary shows
  `floating`. The app already passes the CLI's error through, so this only
  removes a failure mode.
- **`unity projects link vcs <path> <url>`** refuses `--vcs-region` with exit
  `2`. The app does not call `projects link`.
- **Modal dialog recognition on macOS/Linux** now matches Windows: `unity
  status` and `unity open` name the dialog, a blocked `unity command` exits
  `18`, and `unity close` stops unless `--force`. The app already treats exit
  `18` as dialog-blocked and does not call `close` yet.
- **`unity license status`** and the floating-server commands redact the server
  address. The app displays the CLI text and never parses the address.
- **`unity install --dry-run`** warns when entitlement was not checked. The
  preview must keep showing `warnings[]` and must not imply entitlement.

## Compatibility summary

The adapter still uses `--format json` for reads and `--format ndjson` for
streamed jobs. The command surface is unchanged:

`version`, `install-path`, `editors --installed --long`, `editors running`,
`editors info`, `editors default`, `editors verify`, `editors prune`,
`pipeline editors`, `status`, `releases`, `modules`, `projects --all`,
`projects add` / `remove` / `pin` / `unpin`, `projects create`,
`projects upgrade`, `templates`, `templates info`, `templates create`,
`templates pack`, `open`, `changelog`, `auth status`, `auth login`,
`auth broker ensure`, `license status`, `install --dry-run`, `install`,
`install-modules`, `self-update --check`, `self-update`, `doctor`, `env`,
`diagnose proxy` / `accelerator` / `update`, `docs`, `skills`, `skill`.

Nothing in 1.2.0 removes a command the app builds. The changelog classifier now
recognises the CLI's dedicated `### Breaking changes` and `### Deprecations`
sections; before this pass it only honoured a leading `**Breaking:**`, a
`removed`/`deprecated` section title, or specific wording, so 1.2.0's timeline
entry was silently not breaking.

## Fixed in this pass

| Issue | Change | Commit |
|---|---|---|
| OPS-25 | `AUTOMATION_SERVER_ERROR` (Retry, never replay a start), `DEPRECATED_USAGE`, `PREFLIGHT_PARTIAL`, and exit `19` `PARTIAL_RESULT` in `surface.rs` / `errors.rs`, with tests. | `0779518` |
| OPS-26 | `find_breaking_changes` treats a section titled `Breaking changes` as breaking and matches the `deprecat` stem for `Deprecations`; a `V1_2_0` fixture covers the timeline, 5xx, and flat-name entries. | `0779518` |
| OPS-27 | The ignored live suite asserts `commands --json` `schemaVersion == 1` and is labelled against 1.2.0. | `0779518` |
| OPS-24 | This audit, the README alignment, and the contract/roadmap notes. | this commit |

Two release blockers surfaced while cutting `v0.4.1` and are fixed in the same
tag:

| Issue | Change | Commit |
|---|---|---|
| OPS-33 | The close-project spec test no longer requires a real `unity` binary on the release runner; it points the builder at a placeholder override. | `59f6375` |
| OPS-33 | `cargo packager` 0.11.8 writes `AppRun` as 0764, which the current appimagetool rejects. A cross-platform example seeds the cache with the repo's 0755 launcher before packaging, so the workflow file stays unchanged. | `2b69a5b` |

## Workflows 1.2.0 enables

These are the deferred features, one OPS issue each:

1. **OPS-28 — preflight readiness card.** One explicit "Check readiness" action
   over sign-in, organizations, license, installed Editors, and terms; exit `19`
   renders a partial result. Do not run it at boot: it calls `auth status` and
   `cloud orgs`.
2. **OPS-29 — floating license server status.** Read-only `status`/`health` on
   the license card, with a copyable admin command. Never elevate.
3. **OPS-30 — install download cache.** A Settings field passed as
   `UNITY_DOWNLOAD_CACHE` on `install`/`install-modules`, so the app does not
   mutate global CLI config.
4. **OPS-31 — templates local vs registry version.** Surface `remoteVersion` and
   show "local X, registry Y" when they differ.
5. **OPS-32 — OPS-19 addendum.** Timeline sub-rows, `AUTOMATION_SERVER_ERROR`,
   `--cloud-project`, and bots for the Cloud Build / Pipeline Automation page.
6. **OPS-33 — release v0.4.1.** Patch release carrying this compatibility pass.

## Recommended order

1. Land this audit and the compiler/classifier fixes (done in `v0.4.1`).
2. OPS-31, then OPS-30: both are small and improve existing screens.
3. OPS-29: read-only, useful for studios with a floating license server.
4. OPS-28: one explicit action, with partial-state design.
5. OPS-32 with OPS-19: the large remote-mutation surface.

## Known limitations after this pass

- `unity preflight` is not wired; exit `19` is recognised but has no dedicated
  remediation. Until OPS-28, `PREFLIGHT_PARTIAL` renders generically.
- The app still does not call `close`, `projects close`, `command`, `timeline`,
  or `pipeline automation`. Their 1.2.0 changes are recorded, not exercised.
- `AUTOMATION_SERVER_ERROR` is mapped but no current screen produces it; the
  mapping is for OPS-19.
- The live suite remains ignored by default and needs a Unity CLI and network
  access.
