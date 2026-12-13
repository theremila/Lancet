<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="Lancet" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Minimal CLI for injecting Windows DLLs into running processes on Windows and Linux (Proton/Wine).</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>
</div>

## Features

- Native Windows support (`lancet.exe`) and automatic Proton/Wine prefix discovery on Linux (`lancet`).
- Works out of the box with Steam Proton prefixes — no manual env setup.
- Single standalone binary per platform, drop it anywhere.
- Supports `LoadLibraryA` (`lla`, default) and `LoadLibraryW` (`llw`).

## Usage

List running target processes:

```sh
./lancet --list
```

Inject a DLL into a process:

```sh
./lancet -p "Game.exe" -d ./mod.dll
```

You can also target a specific PID or switch the method:

```sh
./lancet --pid 12345 -d ./mod.dll -m llw -v
```

## Build

Requires `rustup`, `x86_64-pc-windows-msvc`, and [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin).

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
./build.sh
```

Output:
- Linux: `target/release/lancet`
- Windows: `target/x86_64-pc-windows-msvc/release/lancet.exe`

## License

[MIT License](LICENSE)
