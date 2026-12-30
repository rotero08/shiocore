# Licences

Our code is GPL-3.0-only. This list names everything that is taken from others. Nothing goes into the program before it
stands here.

## In the program

| What | Where from | Version | Licence | Where in our folder |
|---|---|---|---|---|
| CuNNy models `CuNNy-*-NVL.hlsl` (four of nine) | github.com/funnyplanter/CuNNy, `magpie/normal` | commit 906031bb00c15dd6a6bbbaa21c0eb0b724ca8437 | GPL-3.0-or-later (written in every file) | `crates/filters/models` |
| ArtCNN `C4F16`, `C4F32` | github.com/Artoriuz/ArtCNN | commit 0837e5326e710f49e2ab0a8d995da0708047442e | MIT (written in both files) | `crates/filters/models` |
| FSR 1, both parts | github.com/GPUOpen-Effects/FidelityFX-FSR, `ffx-fsr/ffx_fsr1.h` (sha256 93c3922362ea7fc99cbcc698ca30c98de4f8c246d1fbb0b09e015ddef38ce3a5) | commit a21ffb8f6c13233ba336352bdff293894c706575 | MIT | written new in `crates/filters/src/fsr.rs`, the licence text stands at its top |
| Smithay | crates.io | 0.7.1, with seven repairs and one more public function, see `vendor/smithay/CHANGES-HERE.md` | MIT | `vendor/smithay` |

The models are kept unchanged (`models/SHA256SUMS`). The program translates them while it loads them.

**Only the idea, no code:** thinner lines (Anime4K, github.com/bloc97/Anime4K, MIT). Less noise, smooth colour steps, colours, old
television, hard dots, Lanczos and the plain steps are our own.

**In the package** `packaging/licences.py` writes all these texts into one file, `THIRD-PARTY.txt`: ArtCNN, FSR 1, Rust's own library,
and every library with its own text. The letters bring `OFL.txt`. `packaging/licences.py windows` does the same for the download for Windows.

### Libraries from crates.io

All of them fit GPL-3.0. The exact versions stand in `Cargo.lock`. The whole list with licences comes from `cargo metadata`
(checked on 25 December 2026, only what goes into the program for Linux):

| Licence | Libraries |
|---|---|
| MIT | smithay-client-toolkit, wayland-client, wayland-server, wayland-egl, wayland-sys, wayland-protocols (and their parts), calloop, drm, gbm, xkbcommon, tracing, slab, zmij, appendlist, quick-xml, dlib, xcursor, generic-array, memoffset |
| MIT or Apache-2.0 | anyhow, serde, serde_json, x11rb, memmap2, ttf-parser, rustix, libc, bitflags, tempfile, rand, sha2, smallvec, thiserror, encoding_rs (a part of it BSD-3-Clause) and other small ones |
| MIT, Apache-2.0 or Zlib | glow, xkeysym, cursor-icon, bytemuck |
| Apache-2.0 | ab_glyph, ab_glyph_rasterizer, owned_ttf_parser, cgmath, approx, gethostname |
| ISC / Zlib / Unlicense or MIT | libloading / slotmap / memchr |
| MIT or Apache-2.0, and Unicode-3.0 | unicode-ident |

### Only in the version for Windows

Added on 28 December 2026. The app itself brings `windows` too, because GPUI needs it there.

| Library | Version | Licence | What for |
|---|---|---|---|
| uds_windows (github.com/haraldh/rust_uds_windows), with tempfile, memoffset, fastrand, windows-sys | 1.2.1 | MIT; the others MIT or Apache-2.0 | the app talks to the engine with it. Rust's own part for this is not finished |
| windows (github.com/microsoft/windows-rs) | 0.62.2 | MIT or Apache-2.0 | everything that is asked from Windows: windows, mouse, graphics card. GPUI brings 0.57 and 0.61 of it along |
| raw-window-handle (github.com/rust-windowing/raw-window-handle) | 0.6.2 | MIT, Apache-2.0 or Zlib | the app asks its own window for its number |
| embed-resource (github.com/nabijaczleweli/rust-embed-resource) | 3.0.12 | MIT | only while building: puts icon, name and version into both programs |

Added on 30 December 2026, for the updates that Shiomi fetches: flate2 1.1 with miniz_oxide 0.9.1 (MIT or Apache-2.0; miniz_oxide also Zlib). The check of the signature and the way to the website are parts of Windows itself.

**Shaders that are compiled before**, because Microsoft's compiler needs very long for them. Both are only another form of texts that stand in this list already:

| File | Made from | Licence |
|---|---|---|
| `crates/filters/finished/windows.bin`, in the engine | our own shaders and the models of CuNNy, ArtCNN and FSR 1 | as those |
| `packaging/windows/gpui-shaders/*.cso`, put into the app while it is built | the shaders of GPUI 0.3.0 | Apache-2.0 |

**What goes into the app for Windows** was counted on 28 December 2026 with `cargo metadata`: 316 packages. All of them have licences that fit GPL-3.0: MIT, Apache-2.0, BSD, Zlib, Unlicense, Unicode-3.0, CC0.
`packaging/licences.py windows` collects their texts for the download.

**Linked into both programs for Windows by Rust itself:** the small start of a program from MinGW-w64 (several free licences, all of them fit GPL-3.0; the text is `packaging/windows/MinGW-w64-runtime.txt`, from
github.com/mingw-w64/mingw-w64 13.0.0, SHA-256 e9b2dc02451ea29092a1f25fa0f3c07207ed421f1807dffb0c4e6dce69dee7bd, the same in 12.0.0), and small parts of GCC's `libgcc` (GPL-3.0-or-later with the exception that lets every program use it).

### Used from the system, not shipped

Xwayland or another X server, EGL and OpenGL ES of the graphics driver, libwayland, libxcb and libX11, libxkbcommon (see above), fontconfig's `fc-match` and the
Japanese letters it finds (for the title bars of small boxes), fcitx5 and `gnome-session-inhibit` if they are there.

## Only in the tests, not in the program and not in the package

| What | Where from | Version | Licence |
|---|---|---|---|
| The library that pretends a card (`src/drm-shim`, `src/amd/drm-shim`, `src/intel/tools`) | Mesa, archive.mesa3d.org, the same archive that Arch's package uses (sha256 36d5dd6f96244ceb3ab27e93cd20da63c8c57800151d032955d4d7adc81df025) | 26.3.3, with one small change: the pretend card says at once that it is done | MIT |
| meson, mako, markupsafe, packaging, only to build it | pypi.org | 1.13.1, 1.4.3, 3.0.4, 26.4 | Apache-2.0, MIT, BSD-3-Clause, Apache-2.0 or BSD-2-Clause |

All of it lies with the test tools, which are not in this repository.

Only inside of the test Windows, never given to anybody: Windows 11 IoT Enterprise LTSC 2024 (Microsoft's free version for testing), Microsoft's DirectX runtime of June 2010, its part for typing Japanese, and the driver `viogpudo` of the
Fedora project (virtio-win 0.1.302-1, BSD-3-Clause, SHA-256 4f4388468a7ac5286bd1f1924ef02e7281a60a600390a7cfcfd55809efc0889f).

## Read only, nothing taken

- Wine (`winex11.drv/event.c`, `window.c`, `xim.c`, `mouse.c`, `win32u/input.c`, `win32u/window.c`, `ddraw/ddraw.c`),
  LGPL-2.1-or-later: read to understand how it follows the active window and the mouse, and how it stretches small screens.
- Xwayland and the X server (`hw/xwayland`, `Xi`, `dix`, `mi`, `xfixes`, `Xext/security.c`), MIT: read to understand how the mouse gets
  into a program.
- Mesa (`src/egl`, `src/loader`), MIT, NVIDIA's `egl-wayland` (MIT) and `egl-wayland2` (Apache-2.0): read to understand which graphics card a
  program gets when it names one.
- gamescope (BSD-2-Clause), Magpie (GPL-3.0), KWin (GPL-2.0-or-later).

## Not allowed

Ani4Kv2 (no commercial use), Mirai models (no licence), lsfg-vk (no changed versions), anything without a licence file.
