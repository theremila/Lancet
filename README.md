<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="Lancet" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Simple Linux CLI for injecting Windows DLLs into running Proton and Wine games.</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>
</div>

## Features

- Finds running Proton/Wine games automatically.
- Works out of the box with Steam Proton prefixes — no manual env setup.
- Single standalone binary, drop it anywhere.
- Supports `LoadLibraryA` (`lla`, default) and `LoadLibraryW` (`llw`).

## Usage

List running Wine/Proton processes:

```sh
./lancet --list
```

Inject a DLL into a game:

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

Output: `target/release/lancet`.

## License

[MIT License](LICENSE)
