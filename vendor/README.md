# Changed copies of dependencies

Used through `[patch.crates-io]` in the workspace's `Cargo.toml`.

## wgpu-hal 30.0.1

From crates.io (MIT OR Apache-2.0, licence texts in its folder), without its examples and
`Cargo.lock`.

**Change** (`src/metal/adapter.rs`, `supported_msl_version`): wgpu picks the version of Metal's
shader language from the macOS version alone. Intel Macs running a newer macOS than Apple supports
on them (OpenCore Legacy Patcher) have older drivers whose compiler refuses it (`invalid value
'metal3.2' in '-std=metal3.2'`), so no window opens (issue #35). The copy tries a trivial shader
and steps down to the newest version the compiler accepts. Intel Macs only; the rest is unchanged.
After the fix proposed in https://github.com/gfx-rs/wgpu/issues/10592.

**Remove it** (this folder, the `[patch.crates-io]` entry, the lines in `NOTICE` and `CLAUDE.md`)
once egui uses a wgpu release that has https://github.com/gfx-rs/wgpu/pull/10725, merged
2026-12-09 after 31.0.1. That one tries versions only when it finds OpenCore Legacy Patcher's
marker on the system.

The copy only applies while `Cargo.lock` has wgpu-hal 30.0.x: after updating egui or wgpu, check
that cargo doesn't warn that the patch is unused.
