# Workspace regression tests

Build `workspace.pro` with qmake and your matching Qt installation, then run the
resulting `workspace-tests` executable. This component and state-model suite
covers layout ratios, pane identity, keyboard routing,
reconnection state, fonts, responsive controls, menus and the compact footer.

On Windows, first build the release application, then run from an MSVC developer
shell: `python tests/workspace/run-window-tests.py --qt-dir <Qt MSVC directory>`.
Use `--build-dir` if the release app is not in `build/offline-release/app`, and
repeat `--runtime-dir <directory>` for runtime DLL directories absent from PATH.
Results and preview images go to `build/workspace-window-tests`; override with
`--output-dir`. This suite links the actual
release application objects, excluding the normal entry point, with a Qt Test
entry point. It exercises the real `WorkspaceWindow`, including editing, cancel,
hidden panes, tabs, presets, appearance, resizing and fullscreen transitions.
It also measures actual pane sizes when replacing unequal columns with the
four-pane template, and checks whole-layout balancing, frame identity, saved
settings, cancellation and reconstruction of the saved balanced layout.
Divider selection is independent of the pane/input selection. The four-pane
grid links the two vertical segments; the horizontal boundary spans the entire
grid. Free splits resize only their own region. A further split of one grid
pane leaves grid mode. Window tests cover these rules, divider selection reset,
ratio persistence/cancellation, and actual teal border pixels and stable content
rectangles in both themes and management/edit views.
Four-pane layouts also support explicit row-wise width or column-wise height
editing. Switching the slicing direction transposes the layout tree while
preserving each pane's spatial corner and runtime identity. If the old cross
positions differ, the selected pane's row/column supplies the new common cross
position. This is a draft edit with save/cancel; it is not arbitrary overlapping
rectangle placement. Tests cover different actual top/bottom widths, independent
left/right heights, saved ratios, preset restoration and unchanged pane settings.
Additional review regressions check that foreign dialog splitters cannot become
workspace targets, narrow/wide ratios match the slider, only left double-click
balances a divider, immersive mode removes content insets, and repeated draft
split/cancel cycles release never-committed preview runtimes while retaining
the committed runtime identities and state.
The test uses a temporary workspace, a separate QSettings organization/path,
empty host assignments and disabled discovery. User profiles and pairing state
are not read or changed. No streaming connection is started.

The window tests use a friend test class for state inspection; they do not add a
runtime automation endpoint. They complement live streaming and manual OS input
tests, and do not establish network/decoder behavior under active connections.
