# Cantor RMK firmware

[RMK](https://github.com/rmk-rs/rmk) firmware for the [Cantor](https://github.com/diepala/cantor)
split keyboard: two STM32F401CC Blackpills, one GPIO per key, halves linked by UART
(USART1, PB6/PB7). The left half is the USB side (`central`), the right half the
`peripheral`.

Port of the German QWERTZ layout from `cantor-firmware-keyberon` (branch `mac-mode`),
with a Mac mode built from separate layers.

![Cantor keymap](keymap_img/cantor.svg)

## Layers

| Layer | PC | Mac |
|---|---|---|
| Base (QWERTZ) | 0 | 4 |
| Symbols (hold right inner thumb) | 1 | 5 |
| Num/nav (hold left inner thumb) | 2 | 6 |
| Fn/media (hold both inner thumbs) | 3 | 3 |
| Window tiling | – | 7 |

- Pinky keys on base, symbol and num layers: middle row hold Shift, bottom row hold Gui.
- Thumbs: Esc/Tab hold Ctrl, Enter/Space hold Alt.
- **Mac/PC toggle**: num layer, left middle finger, bottom row. The mode is saved in
  flash and survives unplugging (it resets to PC after flashing a new build).

Mac mode differences:
- AltGr symbols are sent as the macOS German Option combinations (`[ ] { } | \ @ €`);
  `~` is sent as Option+N followed by Space.
- Pos1/End send Cmd+Left/Right.
- Num layer pinky bottom keys (hold) open the tiling layer: arrows send
  Ctrl+Option+Cmd+arrow.

## Keymap image

`keymap_img/cantor.svg` is drawn from `src/keymap.rs` with
[keymap-drawer](https://github.com/caksoylar/keymap-drawer). A small Rust tool in
`keymap_img/` (standard library only, runs on the host) writes the keymap-drawer
input `cantor.yaml`, with the labels a German QWERTZ host types. Redraw after each
keymap change:

```shell
cd keymap_img
cargo run
uvx --from keymap-drawer keymap -c keymap_drawer.config.yaml draw cantor.yaml > cantor.svg
```

`cargo test` in `keymap_img/` checks that the whole keymap can be read.

## Build

```shell
rustup target add thumbv7em-none-eabihf
cargo install flip-link cargo-binutils
rustup component add llvm-tools

for half in central peripheral; do
  cargo objcopy --release --bin $half -- -O binary $half.bin
  # Split at the storage gap (see "Flash layout"): vector table + code from 0x0800C000
  head -c 404 $half.bin > $half-vt.bin
  tail -c +$((0xC000 + 1)) $half.bin > $half-app.bin
done
```

The full `.bin` must be well below 256K (~170K for `central`). A multi-MB file is
stale or broken; dfu-util then reports "last page not written".

## Flash (DFU)

Hold BOOT, tap RESET, release BOOT (`dfu-util -l` should list `0483:df11`), then
flash one half at a time, with the TRRS cable unplugged:

```shell
half=central   # left half; use "peripheral" for the right half
dfu-util -a 0 --dfuse-address 0x08000000 -D $half-vt.bin
dfu-util -a 0 --dfuse-address 0x0800C000:leave -D $half-app.bin
```

Don't flash the full `$half.bin`: its zero-filled gap would overwrite the
storage sectors and wipe the saved settings.

## Flash layout

RMK's storage needs two equal flash sectors. Flash sectors 1 and 2
(0x08004000–0x0800BFFF, 16K each) hold the storage; the code starts at 0x0800C000
(`_stext` in `memory.x`, `STORAGE_*` in `src/central.rs`).

## macOS setup (once)

- System Settings → Keyboard → Keyboard Shortcuts → App Shortcuts → All Applications:
  bind `Window->Move & Resize->Left` / `Right` / `Fill` / … to
  Ctrl+Option+Cmd+Left / Right / Up / Down.
- If `^` and `<` are swapped: System Settings → Keyboard → Change Keyboard Type → ISO.
