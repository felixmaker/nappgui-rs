# Migrating to 0.4.0

## Bundled SDK

`nappgui` and `nappgui-sys` 0.4.0 use the unmodified NAppGUI 1.7.0.7270
source snapshot at `e11521d6dc7ff44bf6a2c7760b976f76fa8b69fe` (2026-10-30).
Upstream identifies this snapshot as development/WIP. The source is pinned
as a Git submodule; initialize it with `git submodule update --init --recursive`.
The matching procedural macro crate is `nappgui-macros` 0.3.0.

## API changes

- `Panel::scroll_size`, `TextView::set_units`, `FontStyle::Points`, and
  `FontStyle::Cell` were removed with their upstream APIs. Use panel scroll
  mode and viewport geometry, and the upstream DPI-aware font sizing model.
- `Window::overlay_at` accepts an explicit origin and alignment.
  `overlay(parent)` anchors to the parent origin.
- `gui_update(theme, scrollers)` takes two boolean arguments.
- `TablePositionEvent` includes an optional tree-node identity.
  `TableDataParams` and `TableDataResult` include tree-node and batch events;
  exhaustive matches need to handle those variants.
- GUI handles are confined to the GUI thread. Converting an existing control
  preserves its callbacks and cached state.
- XML supports `<tabs>` with `position`, `tooltip`, `length`, and `on-select`.
  The `webview` Cargo feature forwards to `nappgui-sys/webview`.

## Ownership and unsafe interfaces

Ordinary GUI operations run on the initialized GUI thread. OSApp initializes
and terminates the GUI libraries automatically. Manual `gui_start` and
`gui_finish` require callers to maintain initialization order and release
native resources before shutdown.

`set_on_notification_handler` replaces the SDK's notification listener and
is unsafe. Use it only with a manually hosted GUI: OSApp owns that listener
for language and menubar management. Theme and idle callbacks can be removed
with `clear_global_handlers`.

`Panel::set_data_raw` and `View::set_data_raw` transfer native user data with
an exactly matching destructor. Their getters return borrowed raw pointers.
Binding-object access and EvBind inspection require a matching registered
C type. `TableView::row_node` requires a valid visible row. Tree-node identities
must remain stable and unique. Each unsafe method documents its contract.

`View::set_key_buffer` retains an `Rc` for the native buffer's lifetime.
Table-cell text and images are retained until the next cell request.
The Rust formatting methods use a fixed `%s` C format, so literal percent
characters in user text are not treated as variadic format arguments.
