# Firmware internals

## Source files

| File | Content |
|---|---|
| `src/central.rs` | Left half: USB, keymap, storage, receives the right half's keys |
| `src/peripheral.rs` | Right half: scans its keys and sends them over the UART |
| `src/board.rs` | Shared by both halves: clocks, key pins and the UART link |
| `src/keymap.rs` | All layers, hold-tap timing and macros |
| `memory.x` | Memory layout for the linker |

## Flash layout

The STM32F401CC has 256 KB of flash in sectors of different sizes: 4 × 16 KB,
1 × 64 KB and 3 × 128 KB. RMK's storage (for example the PC/Mac mode) needs two equal
sectors, so the flash is used like this:

| Address | Sector | Content |
|---|---|---|
| `0x08000000` | 0 | Vector table only |
| `0x08004000`–`0x0800BFFF` | 1–2 | RMK storage (`STORAGE_*` in `src/central.rs`) |
| `0x0800C000` | 3 and up | Code (`_stext` in `memory.x`) |

When you change this, keep `memory.x` and `STORAGE_*` in sync.

## Keymap image

The keymap images are drawn by [keymap-drawer](https://github.com/caksoylar/keymap-drawer),
which can't read RMK's Rust keymap. A small Rust tool in `keymap_img/` (standard
library only, runs on the build machine) reads `src/keymap.rs` and writes the
keymap-drawer input files. It turns the US key codes into the characters a German
QWERTZ host types, for PC and for Mac.

| File | Content |
|---|---|
| `cantor.yaml` / `.svg` | All layers, two columns (README and this site) |
| `cantor-pc.yaml` / `.svg` | PC layers 0–3, one A4 page |
| `cantor-mac.yaml` / `.svg` | Mac layers 4–7 and the shared Fn layer 3 with Mac labels, one A4 page |
| `cantor_5col.json` | Physical layout: the QMK Cantor without the unused outer pinky columns |

Redraw after each keymap change, and commit the `.yaml` and `.svg` files:

```shell
cd keymap_img
cargo run -- draw
```

- `cargo run` alone only writes the `.yaml` files. `-- draw` also runs keymap-drawer
  (through `uvx`, version pinned in the tool) and sets the print pages to A4 size.
- Run cargo from inside `keymap_img/`: its `.cargo/config.toml` builds for the host
  instead of the keyboard.
- `cargo test` there checks that the whole keymap can be read.
- The tool reads `keymap.rs` as text. A new kind of key macro or constant there may need
  support in `keymap_img/src/main.rs`; labels of keyboard macros are in `MACRO_LABELS`.

On every push to `main`, the documentation workflow checks that the `.yaml` files
match `src/keymap.rs`, redraws the images and publishes this site.

## This site

The site is built with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/)
from `docs/` and `mkdocs.yml`. To preview it locally:

```shell
uvx --with mkdocs-material mkdocs serve
```
