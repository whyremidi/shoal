# Shoal

Unofficial open-source tools that read and write `.riv` files current Rive runtimes can play. This is not official Rive.

The product spec is [docs/spec.md](docs/spec.md). Phase 2 adds drawing, text, assets, `sheet`, `drive`, and `preview`. Agent docs start at [AGENTS.md](AGENTS.md) and [llms.txt](llms.txt).

## Build

You need Rust 1.83 or newer, Clang, and the MIT runtime libraries for playback and screenshots. The pinned runtime archives are Clang LTO bitcode, so the player host is compiled with `clang++`.

```bash
# Format, project, and CLI without playback:
cargo build -p riv-cli --release

# Playback and screenshot: build the pinned MIT runtime first
./scripts/build-runtime.sh
RIVE_STACK_RUNTIME_OUT=/tmp/rive-runtime/tests/out/release cargo build -p riv-cli --release
```

The binary name is `shoal`. `rive-stack` remains as the same program, so older commands still run. New projects use `shoal.toml`. A project that still has `rive-stack.toml` continues to load. Local create, verify, export, and import do not need an account or a network.

## Command loop

```bash
./target/release/shoal create demo
./target/release/shoal verify demo --format=json
./target/release/shoal inspect demo --format=json
./target/release/shoal schema Rectangle --format=json
./target/release/shoal export demo --output demo.riv
./target/release/shoal screenshot demo --output demo.png
./target/release/shoal import demo.riv --project imported
./target/release/shoal sheet demo --output sheet.png
./target/release/shoal preview demo --set Color colorValue FF00AA00 --save
```

`screenshot` renders through the same player host used for playback. It needs an OpenGL ES context through EGL. A clean `verify` does not prove the frame looks right.

## Download

GitHub releases attach a Linux `shoal` binary built with the MIT runtime linked. The `v0.1.0-alpha.2` release stays available. The machine still needs EGL and OpenGL libraries to screenshot. Create, verify, export, and import stay local and offline.

## What this release does not do

It does not author state machines, bones, or listeners. Those stay Phase 3. It does not add a Rive account, a splash, or forged signatures. Luau and shader bytes are preserved on import. Official product runtimes still need a Rive signature to run them.
