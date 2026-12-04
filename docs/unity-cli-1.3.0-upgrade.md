# Unity CLI 1.3.0 upgrade audit

The app was aligned to Unity CLI `1.2.0` and shipped as `v0.4.1`. The installed
CLI is now `1.3.0` (stable, build 2026-12-03), so this document records the
breaking changes, the compatibility work, the deferred features, and the order
to pick them up.

This is a compatibility-only pass. The Skills screen is being replaced by
`gh`-based skill management in separate work, so its 1.3.0 payload changes are
recorded here but deliberately not patched. No production behavior changed.

## Verification

- `unity --version` reports `1.3.0`; `unity version --format json` reports
  channel `stable`, platform `linux`, commit
  `606b60935028e747572baafab2ae9a3acaf5efdb`, and build date
  `2026-12-03T04:40:42Z`.
- `unity self-update --check` reports current = latest = `1.3.0`.
- The notes were read from `unity changelog --target 1.3.0`.
- `unity commands --format json` still reports `data.schemaVersion = 1` and 53
  commands.
- The ignored live suite's command-surface test checked all 32 registered app
  paths against `unity commands` and passed.
- `unity doctor --format json` reports auth as
  `{loggedIn, sessionState, mode, credentialSource}` with no name or email.
  `unity doctor --ci` reports a `network` check (`pass` when Unity services are
  reachable).
- Live `unity skills` and `unity skill install --list` calls confirmed the
  payload changes recorded below.
- `cargo fmt --all`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo build -p unity-hub` pass.

## Breaking changes

| 1.3.0 change | App impact | Verdict |
|---|---|---|
| `unity skill install` no longer installs `ui`, `ui-imgui`, `ui-ugui`, or `ui-uitk` (use `create-ui`). `2d-pixel-perfect`, `asset-transformer-toolkit`, and `audio-setup-mixers` are renamed to `configure-2d-pixel-perfect`, `import-and-optimize-cad-models`, and `route-audio-to-mixer-groups`. A retired `--skill` name exits with an error that lists the current names. | The Skills screen builds `unity skill install`/`refresh` and accepts a free-text `--skill`; a saved retired name now fails. The same screen also expects the old tracked-install `status` string and the old `--list` `client`/`path` fields; 1.3.0 sends `enabled` plus `kind`/`version`/`modified`/`current`/`behind`/`local`, and `key`/`displayName`/`installPath`. | **Owned by the `gh` migration, not patched here.** Until it lands, tracked rows may show a blank status and supported-client rows may show a blank id/path. |
| `unity pipeline cloud-build targets create` and `targets update` check the whole body against the service's field rules before sending. An unknown field, a `***` mask left from saved output, or a key repeated in one object fails with exit `2` and every invalid field in `data.fields`; the service previously refused the body with exit `6`. | The app does not call `pipeline cloud-build`; the Cloud Build page is deferred (OPS-19/OPS-32). | **Inert now.** When the page lands, pass `--dry-run`, render `data.fields`, branch on exit `2` for an invalid body, and never resend a `***` value. |
| With `--json` or `--format ndjson`, `unity command editor dialog`, `unity command editor dialog answer`, and `unity command editor lifecycle` return the Editor's own JSON as `data` instead of wrapping its text in `endpoint`, `exitCode`, and `output`. Only Unity 7.0 Editors answer these commands. `editor lifecycle` returns `pid`, `unityVersion`, `batchMode`, `phase`, `projectPath`, `safeMode`, `compiling`, and `dialog`; `editor dialog` returns the open dialog or `null`. Failures, other `unity command editor` commands, and text-only Editors keep the wrapper. | The app does not call `unity command`; blocking dialogs are read from `unity status` / `unity pipeline editors`. | **Inert now.** When dialog handling (C6) lands, parse `data` directly for these three commands and keep the wrapper path for failures and other editors. |
| `unity doctor` no longer prints the signed-in user's name and email; the JSON output drops `auth.name` and `auth.email`. | The Diagnostics page summarizes the doctor auth object generically and never parsed identity fields. The changelog classifier flags the drop as an output-shape change, not a security-only fix. | **Recognised.** No code change. Scripts that read those fields break; this app does not. The remaining auth keys are rendered, and the existing sensitive-key filter masks the session and credential values. |

Unmarked but compatibility-relevant:

- **`unity editors --releases` error behavior.** An unreachable releases
  service now fails with exit `7` (timeout `14`, auth `3`, other `6`) instead of
  returning an empty list with exit `0`. The app reads `unity releases`, not
  `editors --releases`, so its Editors page is unaffected.
- **Pipeline Automation hotfix versions.** `unity pipeline automation` commands
  accept versions such as `1.0.0-fix.1`. The app does not call that subtree;
  when it does, do not reuse the Editor-version validator.
- **Doctor network request.** `unity doctor` now probes Unity services through
  the configured proxy. The app already runs doctor only on an explicit click,
  so this stays an on-demand read; it can be slower or fail behind a bad proxy.
- **Proxy diagnostics.** Failures now name the proxy and reason (407, 403,
  untrusted TLS, timeout), and `--log-proxy` frames carry `route` and
  `proxyStatus`. The app has no proxy setting of its own and passes the CLI's
  error text through, so these improvements reach users without a change. A
  `--log-proxy` viewer is not built.
- **`unity plugin update`.** It is now an alias for `unity plugin upgrade`. The
  app does not call either; plugin updates remain copy-only remediation.
- **`unity ci init --container`.** It generates a Linux container workflow. No
  CI page exists, so it is deferred with B3.
- **Cloud Build `--dry-run` and `--force`.** Available on target create/update
  and `project update --file`. Deferred with OPS-19/OPS-32.
- **New skills.** `instrument-game-telemetry`, `create-ui`, `light-scene`, and
  `transform-cli` join the install set. The `gh` migration owns skill catalog
  changes; `--all` already installs whatever the CLI ships.
- **Skill metadata.** `unity skills` now reports `version`, `modified`,
  `current`, and `behind`, and `unity skill list` shows how far a copy trails.
  The `gh` migration owns this surface.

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

Nothing in 1.3.0 removes a command the app builds. No new exit code was added.
The changelog classifier already handles a `### Breaking changes` section, and
the new `V1_3_0` fixture pins all four entries above.

## Fixed in this pass

| Item | Change | Commit |
|---|---|---|
| Changelog guard | A `V1_3_0` fixture proves the three `### Breaking changes` entries and the doctor `### Security` output-shape change are flagged. | `ce95cc2` |
| Doctor guard | A controller test parses the real 1.3.0 auth object and a `network` check, and asserts no identity field is printed. | `d5dc996` |
| Audit and docs | This file, the README alignment, the roadmap verification note, and the ignored live-suite label. | this commit |

No production code changed. No Skills DTO, model, controller, UI, fixture, or
test was edited.

## Workflows 1.3.0 enables

These are deferred features, one ticket each when the owning page lands:

1. **CI container workflow (B3).** `unity ci init --container` generates a
   GitHub Actions workflow that runs in `unity/editor-base`, installs the
   Headless Editor, builds `StandaloneLinux64`, and needs Unity 6000.7+, a
   self-hosted Linux x64 runner, and the `UNITY_LICENSE_SERVER` repository
   variable.
2. **Cloud Build target authoring (OPS-19/OPS-32).** `--dry-run` previews the
   body without signing in; client-side field validation returns `data.fields`;
   `--force` is the explicit escape hatch for a service that changed first.
3. **Structured editor dialog and lifecycle (C6/C1).** The three
   `unity command editor` commands now return Editor JSON as `data`, which is a
   cleaner protocol for dialog titles, button labels, phase, safe mode, and
   compiling state. Unity 7.0 only.
4. **Doctor network and proxy triage (D1/D3).** The new `network` check and
   specific proxy failure reasons render in the existing checks list. A
   dedicated network card and a `--log-proxy` viewer remain open.
5. **Plugin update alias (F2).** When the plugin manager lands, call
   `unity plugin update`; it is the current spelling and upgrades everything by
   default.
6. **Skill metadata and lifecycle (owned by the `gh` migration).** If Unity
   skill management stays, surface `enabled`, `version`, `modified`, `current`,
   and `behind`, and add the `uninstall`/`disable`/`enable` actions needed to
   clear retired names.
7. **Pipeline hotfix versions (B6).** Any Pipeline Automation page must accept
   `1.0.0-fix.1`-style hotfix versions.
8. **Windows NTLM proxy support.** Transparent to the app; the CLI now signs
   in with the Windows identity when a proxy offers only NTLM.

## Recommended order

1. Land this audit and its guards.
2. Keep the Skills screen frozen for the `gh` migration.
3. When OPS-19/OPS-32 starts, add cloud-build `--dry-run` and `data.fields`.
4. When B3 starts, add `ci init --container`.
5. When C6 starts, parse the structured editor dialog/lifecycle `data`.
6. Add the doctor network/proxy card only if the generic checks list proves
   insufficient.

## Known limitations after this pass

- The Skills screen remains incompatible with 1.3.0 until the `gh` migration
  lands: tracked installs may show a blank status, and supported clients may
  show a blank id/path.
- There is still no Cloud Build, CI, command, plugin, or Pipeline Automation
  page, so most 1.3.0 additions are recorded rather than exercised.
- The doctor `network` check renders through the generic checks list; there is
  no dedicated network card or `--log-proxy` viewer.
- `unity editors --releases` and Pipeline Automation hotfix validation are not
  exercised because the app does not call those commands.
- The live suite remains ignored by default and needs a Unity CLI and network
  access.