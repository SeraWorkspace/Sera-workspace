## What

## Why

## How it was checked

- [ ] `cargo test --release --lib --no-default-features --features audit,ffi,sysmon`
- [ ] `python tools/api/snapshot.py check` passes, or the change to the public API is explained above
- [ ] `docs/theme/js/doc-registry.js` and `v2/` are committed if the build rewrote them
- [ ] New chart, variant or method registered through the framework (`plot_family!`, inventory, aliases) rather than wired by hand
- [ ] Docs page or demo updated when users will notice the change
