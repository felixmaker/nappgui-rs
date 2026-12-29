# nappgui-macros

Internal procedural-macro crate for [`nappgui`](../nappgui/README.md). Applications should depend on `nappgui` directly rather than using this crate standalone.

## Exported Macros

| Macro | Re-exported as | Purpose |
| :--- | :--- | :--- |
| `ui!` | `nappgui::nappgui_ui!` | Parses an XML UI description at compile time and generates a strongly typed struct with fields, topological layout/menu attachment, and `setter_*` handler/property methods. |
| `include_resource!` | `nappgui::include_resource!` | Reads a resource directory (`.msg` string tables, images, raw files) at compile time and generates a `ResPack` loader compatible with `gui_respack`. |
| `#[derive(DataBind)]` | `nappgui_macros::DataBind` | Generates `dbind_register()` for structs with named fields of type `NappguiString` (mapped to `String*`), `NappguiInt`/`i32`, `NappguiReal`/`f32`, or `NappguiBoolean`/`bool`. |

## XML UI Reference

See [docs/xml-ui.md](../docs/xml-ui.md) for the complete list of supported XML elements, attributes, value formats, and generated setters.

## Notes

- `ui!` attaches controls in topological order (cells & items → layouts → submenus → control attributes → window panel → window menubar) while preserving XML sibling order, ensuring valid NAppGUI initialization across Win32, macOS, and GTK3.
- `include_resource!` safely escapes message string literals, handles missing file extensions, null-checks the incoming `locale` pointer, and falls back gracefully when a resource exists only in a non-default locale.

## Version & License

- Version: `0.3.0` (Rust MSRV `1.88.0`)
- License: **MIT**
