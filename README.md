<img src="docs/icons/wave-engine.svg" width="88" alt="">

# ShioCore

ShioCore makes the picture of a game bigger and sharper while you play. It is the engine inside
[Shiomi](https://github.com/delfostdev/shiomi), and other apps can use it too. For **Windows** and **Linux**, all in Rust.

If you only want to play, take [Shiomi](https://github.com/delfostdev/shiomi). ShioCore has no windows or settings of its own.

> [!NOTE]
> ShioCore has only been tested on one system so far.

## Use it in your app

```toml
[dependencies]
shiocore = { git = "https://github.com/delfostdev/shiocore" }
```

```rust
use shiocore::{Engine, Options, Wish};

let (engine, events) = Engine::start(&Options { folder, class: "my-game".into(), ..Options::default() })?;
Command::new("the-game").envs(engine.environment()).spawn()?;
engine.wish(&Wish { on: true, ..Wish::default() })?;
```

Your app also needs the engine's program beside it: `shiocore-screen` on Linux, `shiocore-windows.exe` on Windows. This example is for
Linux. The rest stands in [How to use ShioCore](docs/INTERFACE.md), also for Windows and for games that already run.

## Build it

On Linux, with Rust 1.101, clang and lld:

```
cargo build --release -p shiocore-screen
```

## Licence and thanks

ShioCore is free software under the [GPL, version 3](LICENSE) (GPL-3.0-only).

Work of others is inside, with thanks: the models of [CuNNy](https://github.com/funnyplanter/CuNNy) and
[ArtCNN](https://github.com/Artoriuz/ArtCNN), [FSR 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR) by AMD and
[Smithay](https://github.com/Smithay/smithay). The whole list stands in [docs/LICENCES.md](docs/LICENCES.md). The idea comes from
[Magpie](https://github.com/Blinue/Magpie).
