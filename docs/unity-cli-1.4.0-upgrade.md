# Unity CLI 1.4.0 upgrade audit

The app was aligned to Unity CLI `1.3.0`. The installed CLI is now `1.4.0`
(stable, build `2026-12-18T00:26:05Z`), so this document records the breaking
changes, the compatibility work, the new functionality adopted or deferred, and
the order to pick it up.

This pass updates the error contract, template limits, the Projects missing
folder marker, and the docs Markdown link. Close/unsaved-work handling stays
deferred with the close flow; the Skills screen continues to use `gh skill`.

## Verification

- `unity --version` reports `1.4.0`; `unity version --format json` reports
  channel `stable`, platform `linux`, arch `x64`, runtime `Rust 1.100.1`,
  commit `b308d0ecf74362f6d1ae1eed5aa91eede287dc40`, and build date
  `2026-12-18T00:26:05Z`.
- `unity self-update --check` reports current = latest = `1.4.0`.
- The notes were read from `unity changelog --target 1.4.0`.
- `unity commands --format json` still reports `data.schemaVersion = 1` and now
  54 top-level commands (up from 53; `wait` is new).
- The ignored live suite's command-surface test checked all 32 registered app
  paths against `unity commands` and passed.
- Live reads confirmed `unity editors --format json` includes `installed`,
  `unity projects --all --format json` includes `missing`, and
  `unity docs MonoBehaviour.Start --url --format json` returns `markdownUrl`.
  `unity doctor --format json` and `unity env --format json` still return
  success envelopes.
- `cargo fmt --all`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo build -p unity-hub` pass.

## Breaking changes

| 1.4.0 change | App impact | Verdict |
|---|---|---|
| `unity pipeline install` / `upgrade` install the `unity-pipeline` agent skill in the project rather than the home folder (`--install-global-skill` restores), and fail outside a project when several Editors are running. | The app only runs `unity pipeline editors`; it never calls pipeline install/upgrade. | **Inert now.** A future Pipeline install flow must pass `--project-path` when several Editors are open and needs an explicit choice between project and global skill location. |
| `unity close` and `unity projects close` leave the Editor open and exit `6` when scenes or the Prefab Stage have unsaved edits, or when the Editor cannot answer the check. `--save` saves then closes, `--discard` closes without saving and names what was lost, `--if-saved` is the default, and `--force` still works and implies `--discard`. | The app does not wire close yet; the adapter has `close_editor_spec` / `close_project_spec` with only `force`. Without `--force`, those specs now describe the safe leave-open behavior instead of quitting and discarding. | **Inert now; close flow must be updated when wired.** Offer explicit Save, Discard, and Keep open choices; never auto-add `--force`; exit `6` on unsaved work is not a retryable failure. |
| `unity skill sync --format json` changes `upToDate`, adds `removed` / `keptRetired` / `retirePending`, and `skill refresh --yes/--force` removes unedited retired skills without asking. | The app removed its Unity skill adapter; the Skills page uses `gh skill`. | **Inert.** `unity self-update` can still update or remove Unity-installed skill copies as the CLI side effect described below. |
| `unity templates edit` and `unity templates create` now refuse non-semver `--version`, a `--display-name` over 100 characters, and a `--description` over 1000 characters (exit `2`, nothing written). | The app calls `unity templates create` and `pack`; its form only validated package id and SemVer version. | **Fixed in this pass.** Local validators enforce the 100/1000 character limits in the form and adapter before the CLI is called. |

Unmarked but compatibility-relevant:

- **`EDITOR_BUSY` (exit `17`).** A command sent while the Editor's main thread
  is busy now reports `EDITOR_BUSY` with exit `17`, instead of `COMMAND_FAILED`
  and a bug-report hint. The app already mapped exit `17` to `UNAVAILABLE` →
  Show status, but the new stable code was not registered. `EDITOR_BUSY` now
  maps to Show status with guidance to check whether the operation ran before
  retrying. The related `EDITOR_TIMEOUT` wording that the Editor may still be
  running the command is passed through as the CLI's message.
- **Other new stable codes.** `NO_LICENSES_AVAILABLE` (license activate,
  previously a false exit `0`), `OPEN_LAUNCH_TIMEOUT` (open --until-ready),
  `UNINSTALL_UNSUPPORTED_LOCATION` (uninstall/prune safety refusal),
  `INSTALL_MODULE_UNVERIFIED`, and `UVCS_DRY_RUN_REQUIRES_CLOUD_LINK` are
  recognised in `surface::CLI_CODES`; the app does not call those commands yet
  except in the background for prune, and their messages still pass through.
- **`unity projects` `missing` marker.** Registered projects whose folder is
  gone now carry `missing: true`; the row stays in the registry. The app now
  reads the flag, shows a Danger **Folder missing** badge, and hides Open and
  Change version while keeping Remove available.
- **`unity docs --url` `markdownUrl`.** A docs.unity.com page now returns the
  address of its Markdown version. The app parses it through the same HTTP(S)
  safety filter and adds an **Open Markdown** action beside **Open docs** when
  present. `--content` is also offered by `docs --help`; an in-app Markdown
  docs viewer remains deferred.
- **`unity self-update` updates Unity skills.** After installing the new CLI,
  it updates copies it installed and removes retired ones; a failure there is a
  warning while the update still succeeds, and `--format json` reports
  `data.skills`. The app runs the apply job with human output for progress, so
  it does not parse `data.skills`; warnings remain visible in the job log.
- **`unity editors --json` `installed` boolean.** The app still reads
  `editors --installed --long`; release rows are matched by
  `(version, architecture)`. The new boolean is safe to ignore and no extra
  call is needed.
- **`unity commands --format json` `--compact`, `--path`, `--depth`.** Output
  without them is unchanged; the ignored live suite keeps using the full
  listing.
- **`unity recompile` waits for the domain reload.** The app does not call it
  yet; the stronger completion contract is recorded for a future Build flow.
- **`unity editors verify` missing module files and `unity install` module
  copies.** Verify now reports an installed module whose files are missing,
  and install fails a module whose installer copied nothing. Existing Verify
  and install job surfaces show these as failures without app changes.
- **`unity status` unreachable reasons.** The CLI now says when a sandbox or
  proxy blocks local Editor access. The app passes the message through.
- **`unity doctor` / `unity auth` unreadable keyring.** A saved sign-in the
  keyring cannot read is reported as unreadable instead of signed out. Doctor
  `auth` and `license` stay raw defensively-summarized sections, so no shape
  parsing changed.
- **`unity projects --limit` and `templates` pack/create validation.** The app
  always passes `--all` for projects, so the `--limit` exit `2` change is
  inert. Template validation is handled above.
- **`unity open --until-ready` timeout and sign-in updates.** The app calls
  `unity open` without `--until-ready`; the CLI's automatic sign-in refresh
  updates open Editors as a transparent improvement.
- **Cloud Build, Pipeline Automation, Build, Publish, Bug, MCP plugin, VCS,
  and `wait` additions.** These subtrees are not wired into the app. They are
  recorded under workflows below rather than implemented.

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

Nothing in 1.4.0 removes a command the app builds. No exit code was added;
`EDITOR_BUSY` joins the existing exit `17` (`UNAVAILABLE`) semantics.

## Fixed in this pass

| Item | Change |
|---|---|
| Error codes | `EDITOR_BUSY` maps to Show status in `surface::ERROR_CODES` and `errors::code_remediation`; new 1.4.0 codes are registered in `CLI_CODES`; tests cover the mappings. |
| Template limits | `validate_template_display_name` / `validate_template_description` enforce 100/1000 characters in `versions.rs`, the `templates create`/`pack` builders, and the authoring dialog's issues. |
| Projects missing | `Project.missing` parses; Projects rows show a Danger **Folder missing** badge, hide Open/Change version, and keep Remove. New `Projects · missing folder` fixture and controller test. |
| Docs Markdown URL | `DocsPage.markdown_url` parses and validates `markdownUrl`; `EntryDocsVm::Ready` carries it; the Changelog docs line adds **Open Markdown**; tests cover unsafe URLs. |
| Changelog guard | A real-shaped `V1_4_0` fixture pins the Breaking changes section, the Fixed contract entries, `EDITOR_BUSY`, `OPEN_LAUNCH_TIMEOUT`, `NO_LICENSES_AVAILABLE`, the template limits, and the additive Projects marker; the classifier now flags "now fails with ... exit ... instead of" wording. |
| Docs alignment | This audit, README version/alignment bullet, roadmap re-verification note, contract state inventory, and ignored live-suite label. |

## Workflows 1.4.0 enables

These are deferred features, one ticket each when the owning flow lands:

1. **Close unsaved work safely (Processes flow).** Add Save, Discard, Keep
   open, `--if-saved`, and timeout options to the close adapter and dialog;
   exit `6` unsaved-work refusals stay non-destructive and never auto-retry.
2. **`unity wait ready` / `wait operation` and `command <name> --wait`.**
   Replace polling waits and add a "wait for compile/test" control when a
   live Editor command surface lands.
3. **Docs Markdown content.** `unity docs --content` can render a Markdown
   page in-app; `markdownUrl` is already exposed for the browser/agent path.
4. **Self-update skill report.** If the apply job keeps JSON around, surface
   `data.skills`; otherwise keep human progress and the CLI warnings.
5. **Editor readiness and all-editor catalog.** `editors --json` `installed`
   can distinguish installed from downloadable rows if the Editors screen
   adopts a single combined read.
6. **Build execute-method `--no-quit`.** A Build page can let deferred
   `EditorApplication.delayCall` work finish, with explicit `--timeout` and an
   exit code from the method.
7. **Cloud Build / Pipeline Automation additions.** `ci init --provider
   cloud-build`, `--cloud-build-target`, target `diagnose` / `analyze` / `plan`
   / `delete`, branch builds, body validation with `--dry-run` / `--force`,
   and secret-stdin triggers belong to OPS-19/OPS-32.
8. **Plugin local MCP servers and Publish Play visibility.** Future plugin
   manager and Publish flows must handle MCP registration cleanup and the
   private-by-default visibility change.

## Recommended order

1. Land this audit and the compatibility fixes.
2. When the Processes close flow starts, implement the 1.4.0 unsaved-work
   choices instead of the old default quit.
3. Wire `wait ready` / `wait operation` with the first live Editor command or
   Build surface.
4. Add `docs --content` if the Changelog docs experience needs an in-app
   Markdown view.
5. Pick up Cloud Build / Pipeline Automation when OPS-19/OPS-32 starts.

## Known limitations after this pass

- Close is still not wired; the adapter's default close spec now means the CLI
  may leave the Editor open on unsaved work instead of quitting it.
- The Skills screen remains `gh skill`-based; Unity CLI self-update can still
  change Unity-installed skill copies, and its `data.skills` report is not
  surfaced because the job uses human output.
- `unity wait ready`, `wait operation`, `command --wait`, `docs --content`,
  Build, Cloud Build, Pipeline Automation, Plugin, Publish, Bug, and VCS
  additions remain unwired.
- `editors --json` `installed` is not consumed separately; the app keeps the
  existing `--installed --long` read and release matching.
- The live suite remains ignored by default and needs a Unity CLI and network
  access.
