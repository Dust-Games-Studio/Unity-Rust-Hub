# Iced 0.15-dev port — implementation plan

## Context

Unity Rust Hub is a native Rust/iced desktop GUI for the Unity CLI. It is currently on iced 0.14. The target is iced master pinned at `1778a675d3183f40c2e7cc2ab3234fe03cdba734` (`0.15.0-dev`, 2026-12-11).

The port is one crate-wide break: widgets are content-generic, `From<W> for Element` is gone, the palette takes a seed, the CPU renderer is `vello-cpu`, and the text-input icon API is removed. First check measured 358 unique errors across 18 files, 259 view functions returning `Element`, and 272 `.into()` call sites.

The payoff is native selectable text, `scrollable::auto_scroll`, delayed tooltips, and the markdown widget.

## Spec

- YouTrack epic **OPS-37 Iced dev port rewrite**
- Tickets **OPS-38 … OPS-55**; each task below names its ticket.
- Repository rules: `AGENTS.md` (layers, command construction, tests, docs, commits).

## Global Constraints

- Work on branch `iced-dev-rewrite`, base commit `817a45b`. Do not create another branch.
- Pin every iced dependency to `1778a675d3183f40c2e7cc2ab3234fe03cdba734` with features `advanced`, `crisp`, `thread-pool`, `vello-cpu`, `wayland`, `x11`; the binary keeps its feature set.
- Only one iced version can compile. The full workspace stays red until Task 13. Each task's acceptance is **zero errors originating in its assigned surface**, verified with `cargo check --workspace --all-targets --message-format=json` filtered to that surface. Do not fix files outside your task.
- Do not change CLI command construction, error codes, remediation, or notification semantics. The CLI remains the source of truth.
- Never interpolate a token into a shell string. Commands are argv vectors.
- No test may call a live `unity` binary.
- Keep the layer rules: `unity-hub-ui` uses only `unity-hub-model` and iced; the controller never builds `Element`s; `unity-core` has no UI knowledge.
- Use `/tmp/opencode/iced-master` as the API reference for 0.15.
- Conventional commit subjects, imperative, lower case after the prefix; put the ticket in the body (`Refs OPS-XX`). One ticket per commit.
- Do not push and do not merge. Task 18 prepares the merge and asks the human partner.
- Do not reformat unrelated files. Run `cargo fmt --all` before committing only the files you changed.
- Keep behavior and visual tokens identical unless the ticket asks for a new capability.

## Execution notes

- Each task gets a fresh implementer and a fresh reviewer.
- Tasks 3–12 are independent and may be reordered, but only one implementer runs at a time.
- Task 13 is the first full-workspace green checkpoint.


## Task 1: Pin iced 0.15-dev and rebuild the text seam

**Ticket:** OPS-38

## What to build

Replace the 0.14 dependency with the pinned 0.15-dev revision and rebuild the seam every screen depends on: the scaled text wrapper, font resolution, the theme, the icon set, and the controller's clipboard tasks.

The text wrapper must remain a first-class widget so the persisted text-size setting, style, font, and new selection support keep working. Fonts, colors, spacing, and icon codepoints stay identical.

## Acceptance criteria

- [ ] Every iced dependency points at `1778a675d3183f40c2e7cc2ab3234fe03cdba734`; the lockfile resolves the fallback renderer with `vello-cpu` and `wgpu`.
- [ ] The scaled text wrapper compiles as a `Widget` without colliding with the text builder's `size`/`state` methods; `.font`, `.style`, and `.selectable` chain correctly.
- [ ] The persisted text-size setting still scales body text.
- [ ] Named and dynamic font families resolve through the new font API.
- [ ] The app theme builds from a seed, keeps every token, and text styles carry a selection color.
- [ ] Pick-list handle and status styling compile, including the disabled status.
- [ ] The removed text-input icon helper is no longer referenced by the seam.
- [ ] Clipboard writes compile against the result-returning task and still report a failed write.
- [ ] `cargo check` reports zero errors originating in the text, font, theme, icon, and controller seams; remaining errors are confined to downstream UI surfaces.
- [ ] The default CPU renderer and the `gpu` feature both resolve the dependency graph.

### Technical notes

- Start by applying the partial migration, excluding the component vocabulary:
  `git apply --exclude='crates/unity-hub-ui/src/components.rs' /tmp/opencode/iced-master-wip.patch`.
- The patch pins the revision and features, and partially ports the text wrapper, fonts, theme, icons, and lockfile. It is a starting point, not a finished state.
- `ScaledText` is currently generic over the theme in its widget impl, which cannot work. Make it concrete on `iced::Theme` (the app has one theme). Use fully-qualified `Widget` calls (`Widget::size(&self.inner)`, etc.) because `Text` also has a `size(Pixels)` builder.
- `Font::with_name` is gone. Constants become `Font::new("Inter")` / `Font::new("lucide")`; the dynamic family becomes `Font::with_family(iced::font::Family::name(family()))`.
- The text-input style lost its `icon` field; remove it. The icon itself is composed in the component task.
- The pick-list handle now wants `line_height: Option<LineHeight>`.
- `clipboard::write` returns `Task<Result<(), Error>>`; discard the result at both call sites, preserving the notification behavior.
- Reference source for the new API: `/tmp/opencode/iced-master`.
- Verify by running `cargo check --workspace --all-targets --message-format=json` and filtering errors whose primary span is in `ui.rs`, `fonts.rs`, `theme.rs`, `icons.rs`, or the controller. Do not fix downstream files.


## Task 2: Port the component vocabulary to content-generic widgets

**Ticket:** OPS-39

## What to build

Move the shared component vocabulary onto content-generic widgets: buttons, icon buttons, cards, rows, dividers, badges, notices, checkboxes, segmented controls, scroll containers, and command blocks.

Search inputs keep a leading icon through composition instead of the removed text-input icon API. Every helper returns a type that boxes cleanly at the view boundary, and no caller has to name an unnameable widget generic.

## Acceptance criteria

- [ ] Every helper compiles and boxes cleanly at the view boundary.
- [ ] Buttons, icon buttons, cards, rows, dividers, badges, notices, checkboxes, and segmented controls keep their current layout and styling tokens.
- [ ] Search inputs keep a leading search glyph without the removed text-input icon API.
- [ ] Scroll and column helpers no longer leak unnameable generics.
- [ ] `max_width`/`max_height` users express the same constraint with the length maximum.
- [ ] Command blocks keep their copy action and wrapping behavior.
- [ ] `cargo check` reports zero errors from the component vocabulary.

### Technical notes

- Start by applying the component hunk: `git apply --include='crates/unity-hub-ui/src/components.rs' /tmp/opencode/iced-master-wip.patch`.
- The patch has a partial start (some `_boxed`, one signature). Finish the file.
- Widget content is generic. Return types must name a concrete content type or `impl Widget`; box at the boundary with `.boxed()` (`use iced::widget::Widget as _;`).
- `Button<'a, Message, W, Theme>` defaults its content to `Element`; helpers that build custom content must either box it or return the generic type.
- The search input no longer has `.icon()`. Compose a row: leading icon, input, and keep the same padding/inset styling.
- `Scrollable<'a, Message, W, Theme>` defaults `W` to `Element`; the current return annotation is wrong.
- Use `Length::Fill.max(px)` where `max_width`/`max_height` was used.
- Verify with `cargo check` filtered to `components.rs`; zero errors.


## Task 3: Port the shell and notification chrome

**Ticket:** OPS-40

## What to build

Port the application frame: sidebar navigation, top bar, notification rail, toast, and job card.

Notification behaviour stays as fixed: an open rail owns the message and does not also toast, and opening the rail clears a toast that duplicates a stored entry. Job command and log copy actions keep working.

## Acceptance criteria

- [ ] Sidebar, top bar, notification rail, toast, and job card compile on the new widgets.
- [ ] Opening the rail still marks entries read and clears a duplicate entry toast.
- [ ] A closed rail still toasts new entries; standalone notices stay independent.
- [ ] Job command and log copy actions still work.
- [ ] `cargo check` reports zero errors from the shell.

### Technical notes

- Surface: `crates/unity-hub-ui/src/shell.rs`.
- Box grouped rows and columns at their boundaries; `job_view`, `notification_card`, and `toast_view` each return `Element`.
- Preserve the notification rule: an open rail does not toast; opening the rail clears a duplicate entry toast.
- Verify with `cargo check` filtered to `shell.rs`; zero errors.


## Task 4: Port the Editors page

**Ticket:** OPS-41

## What to build

Port the Editors page: installed editor rows, the architecture-aware install card, version selection, module controls, and prune entry points.

The exact install command preview and every install affordance stay unchanged. Search and filter inputs keep their leading icon.

## Acceptance criteria

- [ ] Editor rows, install card, architecture and module controls, and version pickers compile.
- [ ] The install command preview is unchanged.
- [ ] Search and filter inputs keep their leading icon.
- [ ] Loading, empty, error, and installed states still render.
- [ ] `cargo check` reports zero errors from the Editors surface.

### Technical notes

- Surface: `crates/unity-hub-ui/src/pages/editors.rs`.
- The search field uses the component vocabulary's composed search input, not the removed text-input icon API.
- Use `Length::Fill.max(px)` for the removed maximums.
- Verify with `cargo check` filtered to this page; zero errors.


## Task 5: Port the Overview and Projects pages

**Ticket:** OPS-42

## What to build

Port the dashboard and project surfaces: overview cards, project rows, project creation entry, upgrade entry, and the Unity Cloud choice.

Every existing empty, loading, and error state stays reachable, and the project upgrade flow still offers the Cloud choice.

## Acceptance criteria

- [ ] Overview cards and project rows compile.
- [ ] Project create and upgrade entry points remain reachable.
- [ ] The upgrade flow still offers the Cloud choice.
- [ ] Empty, loading, and error states still render.
- [ ] `cargo check` reports zero errors from the Overview and Projects surfaces.

### Technical notes

- Surfaces: `crates/unity-hub-ui/src/pages/overview.rs` and `pages/projects.rs`.
- Box grouped content at boundaries; use `Length::Fill.max(px)` where needed.
- Do not change the Cloud-choice flow or command construction.
- Verify with `cargo check` filtered to both files; zero errors.


## Task 6: Port the Changelog page

**Ticket:** OPS-43

## What to build

Port the changelog surface: entry list, filters, scope pickers, and raw versus structured output.

Breaking-change and deprecation classification, copy actions, and the release selector stay unchanged.

## Acceptance criteria

- [ ] Changelog entries, filters, and scope pickers compile.
- [ ] Breaking-change and deprecation classification is unchanged.
- [ ] The raw and structured toggle still works.
- [ ] Copy actions still work.
- [ ] `cargo check` reports zero errors from the Changelog surface.

### Technical notes

- Surface: `crates/unity-hub-ui/src/pages/changelog.rs`.
- Pick-list options must be borrowed as a slice and the display closure takes `&T`.
- Verify with `cargo check` filtered to this page; zero errors.


## Task 7: Port the Toolchain and Templates pages

**Ticket:** OPS-44

## What to build

Port the toolchain status surface and the template registry: update checks, installed tool rows, template cards, and template metadata actions.

The CLI remains the source of truth; no update is offered automatically.

## Acceptance criteria

- [ ] Toolchain rows, update checks, and template cards compile.
- [ ] Template metadata and action affordances are unchanged.
- [ ] No automatic update or install is introduced.
- [ ] Loading, empty, and error states still render.
- [ ] `cargo check` reports zero errors from the Toolchain and Templates surfaces.

### Technical notes

- Surfaces: `crates/unity-hub-ui/src/pages/toolchain.rs` and `pages/templates.rs`.
- Pick-list slice bounds and generic signatures are the main failures.
- Verify with `cargo check` filtered to both files; zero errors.


## Task 8: Port the Skills and Processes pages

**Ticket:** OPS-45

## What to build

Port the skills inventory and the process metrics surface: skill rows, command lines, process table, and CPU/memory sampling display.

Skill command copy actions and the process refresh controls stay unchanged.

## Acceptance criteria

- [ ] Skill rows, command lines, and the process table compile.
- [ ] Skill command copy actions still work.
- [ ] Process refresh and metrics display are unchanged.
- [ ] Empty and error states still render.
- [ ] `cargo check` reports zero errors from the Skills and Processes surfaces.

### Technical notes

- Surfaces: `crates/unity-hub-ui/src/pages/skills.rs` and `pages/processes.rs`.
- Preserve the terminal icon and command copy action on the skills command line.
- Verify with `cargo check` filtered to both files; zero errors.


## Task 9: Port the Diagnostics and Settings pages

**Ticket:** OPS-46

## What to build

Port the doctor/diagnostics report and the settings form: checks, status rows, CLI path, text-size control, and persisted preferences.

Settings persistence and the text-size control behave exactly as before.

## Acceptance criteria

- [ ] Diagnostics checks and status rows compile.
- [ ] The settings form, CLI path, and text-size control compile.
- [ ] Settings persistence is unchanged.
- [ ] `cargo check` reports zero errors from the Diagnostics and Settings surfaces.

### Technical notes

- Surfaces: `crates/unity-hub-ui/src/pages/diagnostics.rs` and `pages/settings.rs`.
- Settings uses the composed search/input helpers; no native text-input icon.
- Verify with `cargo check` filtered to both files; zero errors.


## Task 10: Port dialog chrome, CLI install and tool updates

**Ticket:** OPS-47

## What to build

Port the shared dialog frame, labelled fields, and styled pick lists, then the CLI install, tool update, release notes, command preview, and editor module dialogs.

Exact command blocks and their copy actions stay unchanged.

## Acceptance criteria

- [ ] The shared dialog frame, labelled fields, and styled pick lists compile.
- [ ] CLI install, tool update notes, release blocks, and command blocks compile.
- [ ] Editor module selection compiles.
- [ ] Exact command previews and copy actions still work.
- [ ] `cargo check` reports zero errors from this dialog family.

### Technical notes

- Surface: `crates/unity-hub-ui/src/modals.rs`, this family only.
- Shared dialog frame, labelled fields, styled pick list, CLI install, tool update, release notes, command blocks, editor modules.
- Keep exact command previews and copy actions.
- Verify with `cargo check` filtered to the dialog family's line ranges; zero errors from those functions.


## Task 11: Port verify, rollback and Editor maintenance dialogs

**Ticket:** OPS-48

## What to build

Port the verify result, check rows, rollback, editor prune, and project removal dialogs.

Error recovery and the exact commands shown for each action stay unchanged.

## Acceptance criteria

- [ ] Verify result, check rows, and status lines compile.
- [ ] Rollback, prune, and remove dialogs compile.
- [ ] Error recovery actions and exact commands are unchanged.
- [ ] `cargo check` reports zero errors from this dialog family.

### Technical notes

- Surface: `crates/unity-hub-ui/src/modals.rs`, this family only.
- Verify result, check rows, status lines, rollback, prune, remove.
- Do not touch the tooling or project-wizard families.
- Verify with `cargo check` filtered to the family's line ranges; zero errors from those functions.


## Task 12: Port the project wizard and template authoring

**Ticket:** OPS-49

## What to build

Port the new-project wizard end to end: steps, details, editor choice, template choice, review, result, preflight, and job block. Port the template authoring dialog too.

The Unity Cloud choice and upgrade recovery behaviour stay preserved.

## Acceptance criteria

- [ ] Every wizard step, template choice, review, result, preflight, and job block compiles.
- [ ] Template authoring compiles.
- [ ] The Cloud choice and upgrade recovery are preserved.
- [ ] Validation and preflight messaging is unchanged.
- [ ] `cargo check` reports zero errors from this dialog family.

### Technical notes

- Surface: `crates/unity-hub-ui/src/modals.rs`, this family only.
- New-project wizard, template choice, review, result, preflight, job block, template authoring.
- Preserve the Cloud choice and upgrade recovery.
- Verify with `cargo check` filtered to the family's line ranges; zero errors from those functions.


## Task 13: Regenerate the design gallery on the ported widgets

**Ticket:** OPS-50

## What to build

Make the design gallery the first full-workspace green checkpoint: port every fixture to the new view models, render every loading, empty, error, loaded, and modal state, and open the gallery binary.

Add fixtures for states the port exposes as missing rather than hand-testing the gallery.

## Acceptance criteria

- [ ] Fixtures compile on the pinned revision; `every_fixture_renders` passes.
- [ ] The gallery binary opens and renders every fixture without panic.
- [ ] Loading, empty, error, loaded, and modal states exist for every screen.
- [ ] `cargo check --workspace --all-targets` is green.
- [ ] The gallery remains usable without a Unity CLI.

### Technical notes

- Surfaces: `crates/unity-hub-ui/src/fixtures.rs` and the gallery binary.
- This is the first full-workspace green checkpoint. Run `cargo check --workspace --all-targets`, `cargo test --workspace`, and open the gallery.
- Add missing fixtures instead of hand-testing.
- Note: `fixtures.rs` may have been untouched by the port; the errors surface through the page functions it calls.


## Task 14: Make body text selectable

**Ticket:** OPS-51

## What to build

Make body text selectable using the 0.15 selection model: labels, hints, notices, changelog prose, dialog copy, and diagnostics.

Selection uses the themed selection color. Command and log blocks keep their Copy action, and selection must not change layout or text scaling.

## Acceptance criteria

- [ ] Body text is selectable by default; the selection color comes from the design tokens.
- [ ] Selection works in labels, hints, notices, changelog prose, dialogs, and diagnostics.
- [ ] Dragging across wrapped text selects the expected range and survives resizing.
- [ ] Command and log blocks keep Copy and are not broken by selection.
- [ ] The README limitation about non-selectable body text is removed; the design contract records selection.

### Technical notes

- The text wrapper already sets `.selectable(true)` from Task 1. Verify it survives the port and theme it.
- Selection color belongs in the text style tokens (`theme::*_text`), not a literal.
- Remove the README known limitation and update `docs/design/contract.md`.
- Verify by selecting text in the gallery; add/adjust a fixture if useful.


## Task 15: Follow running job output automatically

**Ticket:** OPS-52

## What to build

Let a running job's log follow new output. While the user is at the bottom, new lines keep the view pinned; scrolling up suspends following, and returning to the bottom resumes it.

A finished or failed job must not yank the viewport.

## Acceptance criteria

- [ ] A running job log follows new output while the view is at the bottom.
- [ ] Scrolling up suspends following; an explicit jump or returning to the bottom resumes it.
- [ ] Finishing or failing a job leaves the current scroll position alone.
- [ ] The behavior is covered by a fixture or controller test at the job seam.
- [ ] Short logs that do not scroll are unaffected.

### Technical notes

- The job log lives in the shell job card. Use `scrollable(...).auto_scroll(running)` and `on_scroll` to suspend/resume following when the user scrolls away.
- Do not yank the view when the job finishes.
- Add a fixture or controller-level test at the job seam.


## Task 16: Add delayed tooltips to icon-only actions

**Ticket:** OPS-53

## What to build

Add delayed tooltips to icon-only actions: copy command, copy log, close, reveal, refresh, and similar.

Tooltips use the existing labels and the design tokens. Disabled actions do not show a tooltip.

## Acceptance criteria

- [ ] Icon-only actions show a delayed tooltip with their existing accessible label.
- [ ] Tooltips appear for copy, close, reveal, and refresh actions.
- [ ] A disabled action shows no tooltip.
- [ ] Tooltips use theme tokens and do not shift layout.
- [ ] The gallery covers at least one tooltip-bearing action.

### Technical notes

- Use `iced::widget::tooltip(content, tooltip)` with a short delay.
- Apply to icon-only copy/close/reveal/refresh actions, using the existing accessible labels.
- Disabled actions must not show a tooltip.


## Task 17: Render changelog and release notes as markdown

**Ticket:** OPS-54

## What to build

Render changelog entries and tool release notes through the markdown widget, themed to the app's fonts and colors. Code spans, blockquotes, task lists, links, and headings should render as markdown.

This is a stretch ticket: drop it if it delays the merge.

## Acceptance criteria

- [ ] Changelog entries and release notes render through the markdown widget with themed fonts and colors.
- [ ] Code spans, blockquotes, task lists, links, and headings render correctly.
- [ ] Missing or malformed markdown falls back to plain text instead of failing.
- [ ] Parsing stays incremental; long release notes remain responsive.
- [ ] Breaking-change and deprecation classification is unchanged.

### Technical notes

- Stretch ticket. The markdown widget lives at `/tmp/opencode/iced-master/widget/src/markdown.rs`.
- Theme fonts/colors; keep the existing breaking-change classification.
- Fall back to plain text on malformed input.


## Task 18: Prove the port and update the docs

**Ticket:** OPS-55

## What to build

Prove the port and land it: run the four repository gates, the gallery, and the GPU feature build; remove 0.14-only workarounds; update README, the design contract, and an ADR; then merge the integration branch.

## Acceptance criteria

- [ ] `cargo fmt --all -- --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo build -p unity-hub` pass.
- [ ] The design gallery renders every fixture; the GPU feature build compiles.
- [ ] No iced 0.14-only workaround remains, including the non-selectable text limitation.
- [ ] README, the design contract, and an ADR record the pinned dev dependency, the migration shape, and the adopted capabilities.
- [ ] A changelog or release note entry describes the port.
- [ ] The branch is merged to `main`, pushed, and the epic acceptance checklist is complete.

### Technical notes

- Run all four gates: fmt check, workspace tests, clippy with `-D warnings`, binary build; run the gallery and the `gpu` feature build.
- Update README, `docs/design/contract.md`, and add an ADR.
- Do not merge or push. Prepare the branch and ask the human partner for the merge/push decision; the SDD stop rules forbid those side effects without explicit consent.


## Task tracking

The YouTrack tickets are the shared record. Update each ticket to `In Progress` when its task starts and `Done` only when its task review is clean. Do not close the epic until Task 18 is complete.
