# Bundled NAppGUI source

- Upstream: https://github.com/frang75/nappgui_src
- Commit: `e6e7df24d7fb37125eadffda6d6cdf8df4aa37b9` (2026-12-20)
- Version: **1.7.0.7497**, development/WIP snapshot (latest release tag: v1.6.3).
- Synchronized: 2026-12-24.
- Source is an unmodified Git submodule; run `git submodule update --init --recursive`.
- Generated Windows FFI: bindgen-cli 0.73.2 with libclang 18.1.8, using the checked-in `bind.h` and `bind.bat` options (incrementally synced for `e11521d6..e6e7df24` header changes).

Regenerate from this directory after installing bindgen-cli and libclang:

```bat
bind.bat
```

The build script compiles and statically links the same pinned source. No
network downloads occur during a normal build. Version 0.4 migration:
[guide](../docs/migration-0.4.md).
