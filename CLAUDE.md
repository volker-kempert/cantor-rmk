# CLAUDE.md

RMK firmware (embedded Rust, `no_std`) for the Cantor split keyboard. The full
documentation is the MkDocs site in `docs/` (published to GitHub Pages by
`.github/workflows/docs.yml`); `README.md` is a short summary that links to it.
Keep both in step when behavior, build or flash steps change.

## Hardware

- Two STM32F401CC Blackpills (256K flash, 64K RAM), target `thumbv7em-none-eabihf`.
- `src/central.rs`: left half, USB side. `src/peripheral.rs`: right half, sends keys
  over USART1 (PB6/PB7). `src/keymap.rs`: layers. `src/board.rs`: shared pin setup.

## Flash layout (important)

- Sector 0 (0x08000000): vector table only.
- Sectors 1–2 (0x08004000–0x0800BFFF): RMK storage (`STORAGE_*` in `central.rs`).
- Code starts at 0x0800C000 (`_stext` in `memory.x`).
- Keep `memory.x` and `STORAGE_*` in sync when changing this.

## Build and check

```shell
cargo build --release
cargo fmt --check
cargo clippy --release
cargo size --release --bin central -- -A   # code + rodata must fit in 256K
```

There are no host tests (`test = false` on both bins).

## Keymap image

- After changing `src/keymap.rs`, run `cargo run -- draw` in `keymap_img/` and commit
  the `.yaml` and `.svg` files there (all layers, plus the A4 print pages for PC and Mac).
  CI fails if the `.yaml` files are stale. Details in `docs/internals.md`.
- `keymap_img/` is a separate host crate (std only, no dependencies); run cargo from
  inside it so its `.cargo/config.toml` overrides the firmware target. It reads
  `keymap.rs` as text: new key macros or constants there may need support in
  `keymap_img/src/main.rs` (and `MACRO_LABELS` for new macros).

## Flashing

- Ask the user before flashing; they must put the board in DFU mode first.
- Flash the split files (`<half>-vt.bin` and `<half>-app.bin`), never the full `.bin`:
  its zero-filled gap would wipe the storage sectors. Steps are in
  `docs/build-and-flash.md`.
- `.bin` files are gitignored build outputs; rebuild them, don't trust old ones.
