# Bundled NAppGUI source

- Upstream: https://github.com/frang75/nappgui_src
- Commit: `e11521d6dc7ff44bf6a2c7760b976f76fa8b69fe` (2026-10-30)
- Version: **1.7.0.7270**, development/WIP snapshot (latest release tag: v1.6.3).
- Synchronized: 2026-11-04.
- Source is an unmodified Git submodule; run `git submodule update --init --recursive`.
- Generated Windows FFI: bindgen-cli 0.73.2 with libclang 18.1.8, using the checked-in `bind.h` and `bind.bat` options.

Regenerate from this directory after installing bindgen-cli and libclang:

```bat
bind.bat
```

The build script compiles and statically links the same pinned source. No
network downloads occur during a normal build. Version 0.4 migration:
[guide](../docs/migration-0.4.md).
