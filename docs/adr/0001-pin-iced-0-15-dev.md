# Pin iced 0.15-dev for the desktop UI

Status: accepted

The UI was on iced 0.14, which lacks native text selection, auto-following
scrollable logs, and delayed tooltips, and paints its software fallback with
`tiny-skia`. We now track iced `0.15.0-dev` pinned to revision
`1778a675d3183f40c2e7cc2ab3234fe03cdba734` across the workspace. The six
features `advanced`, `crisp`, `thread-pool`, `vello-cpu`, `wayland`, and
`x11` are unified across the workspace rather than enabled in every manifest:
`unity-hub` omits `advanced`, and `unity-hub-controller` enables only its
trio (`thread-pool`, `wayland`, `x11`); Cargo feature unification gives the
final binary all six. The default `gpu` feature still enables `wgpu`; the CPU
fallback now renders through `vello-cpu` instead of `tiny-skia`.

The migration was a wide, codegen-free refactor of the visual seam: widgets are
content-generic, `From<W> for Element` is gone, the component vocabulary boxes
at boundaries, the text wrapper forwards to a concrete theme, fonts use
`Font::new`/`Font::with_family`, and the theme builds from a palette seed. It
bought selectable body text with a themed selection color, job logs that follow
output while at the bottom without yanking a finished job, delayed tooltips on
enabled icon-only actions, and a path to the markdown widget.

Markdown adoption is deferred (OPS-54): the stateless view cannot give the
markdown widget a persistent item/viewer lifetime without breaking link state
and rebuilding the widget tree per event. Changelog entries and release notes
stay plain, selectable text until the UI owns a persistent parse cache.

Consequences: only one iced revision may compile in the workspace, and upgrading
means re-pinning this revision and re-running the full gates. Depending on a
pinned development revision carries churn risk, but the exact git revision plus
the checked-in lockfile keep builds reproducible and make the move to stable
0.15 a deliberate change.
