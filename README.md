# risc96-rs

Rust `no_std` SDK crate for writing Risc96 cartridges.

## Install

Add the crate to your cartridge `Cargo.toml`:

```toml
[dependencies]
risc96-rs = "0.2"
```

For unreleased SDK changes, depend on the Codeberg repository directly:

```toml
[dependencies]
risc96-rs = { git = "https://github.com/isaiahpettingill/risc96-rs" }
```

## Cartridge Target

Risc96 cartridges are freestanding RISC-V ELF binaries. Install the Rust target used by the cartridge template:

```sh
rustup target add riscv32imac-unknown-none-elf
```

Your cartridge should set `panic = "abort"`, use a linker script that places code at `0x10000`, and export the cartridge entrypoint expected by the runtime. See the Risc96 cartridge template for a complete build setup.

## Freestanding Targets

RISC-V bare-metal targets are first-class cartridge targets:

```sh
cargo build --target riscv32imac-unknown-none-elf
```

Non-RISC-V bare-metal `target_os = "none"` builds are experimental and must opt in with the `experimental-freestanding` feature:

```sh
cargo build --target aarch64-unknown-none --features experimental-freestanding
```

The experimental gate covers ARMv7-A, AArch64, x86_64, and Cortex-M Thumb target families, including targets such as `armv7a-none-eabi`, `armv7a-none-eabihf`, `aarch64-unknown-none`, `aarch64-unknown-none-softfloat`, `x86_64-unknown-none`, `thumbv6m-none-eabi`, `thumbv7m-none-eabi`, `thumbv7em-none-eabi`, and `thumbv7em-none-eabihf`. RISC-V targets such as `riscv32imac-unknown-none-elf`, `riscv64imac`, and `riscv64gc` do not require the experimental feature. Non-RISC-V-32 targets compile with inert syscall stubs so platform runtimes can provide their own integration.

## What It Provides

- `no_std` ABI helpers.
- Framebuffer constants, including `FB_PIXEL_BYTES`, `FB_SIZE`, and `FB_PITCH`.
- Dynamic resolution constants and `set_resolution(width, height)`.
- Audio constants for `48000 Hz` stereo, `800` frames per video frame, and `AUDIO_SIZE`.
- Controller constants, `CONTROLLER_PACKED_BYTES`, and packed button helpers.
- SRAM constants and `sram_size`, `sram_read`, `sram_write` helpers for 64 KiB save RAM.
- Controller metadata helpers: `controller_count`, `controller_info`, `controller_connected`, and `controller_type`.
- Timing helpers: `time_ms` and `delta_ms`.
- Debug helpers: `debug_log`, `debug_trace`, `debug_mem_read`, and `debug_mem_write`.
- `rgb(r, g, b)` for `0x00RRGGBB` pixels.
- `framebuffer()`, `audiobuffer()`, `controller_1()` through `controller_4()`, and `present()` syscall wrappers.
- Process/debug wrappers for `exit`, `write`, and `write_str`; `write` routes to `debug_log`.

## ABI Notes

The host dynamically allocates framebuffer/audio/controller buffers in guest memory. Guests can request any framebuffer size up to `1024x1024`; the host clips larger requests and `set_resolution()` returns the active size. On `present()`, the host copies framebuffer/audio out of guest memory. Before each run slice, host input is copied into any requested controller buffers. SRAM is host-owned save memory exposed through guest read/write helpers and libretro `RETRO_MEMORY_SAVE_RAM`.

The host does not provide Linux `brk`, filesystem, socket, or general Go/Rust runtime syscalls. Cartridge heaps should be managed inside the cartridge.

Debug syscalls may be no-ops in release runtime builds unless explicitly enabled by the host.

## Release And Publish

Codeberg Actions checks every push and pull request. Pushes to `main` or `master` publish to crates.io using the `CRATES_IO_TOKEN` repository secret only when `Cargo.toml` has a version greater than it had at the start of the push.

Release process:

1. Update `version` in `Cargo.toml`.
2. Update `Cargo.lock` if it changed.
3. Commit the version change.
4. Push the commit to `main` or `master`.

The publish workflow runs `bash scripts/publish_crate_if_version_incremented.sh Cargo.toml`, which runs `cargo publish --locked --token "$CRATES_IO_TOKEN"` after the version-increment check passes.
