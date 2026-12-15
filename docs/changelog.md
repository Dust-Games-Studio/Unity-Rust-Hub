# Changelog

## Unreleased

### Changed

- Ported the desktop UI from iced 0.14 to the pinned iced 0.15-dev revision
  (`1778a675d3183f40c2e7cc2ab3234fe03cdba734`). The port is a wide,
  codegen-free rebuild of the component vocabulary, shell, pages, dialogs, and
  gallery, and moves the software renderer fallback from `tiny-skia` to
  `vello-cpu`. CLI command construction, error codes, remediation, and
  notification semantics are unchanged.
- Added native selectable body text with a themed selection color, auto-following
  logs for running jobs (scrolling up suspends follow; a finished or failed job
  does not move the viewport), and delayed tooltips on enabled icon-only actions.
- Changelog and release-note Markdown remain plain, selectable text. Rendering
  through iced's markdown widget is deferred to OPS-54 pending a UI-owned parse
  cache; the README limitation about non-selectable text is removed.
