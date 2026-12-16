# Cantor RMK firmware

[RMK](https://github.com/rmk-rs/rmk) firmware for the [Cantor](https://github.com/diepala/cantor)
split keyboard: two STM32F401CC Blackpills, one GPIO per key, halves linked by UART
(USART1, PB6/PB7). The left half is the USB side (`central`), the right half the
`peripheral`.

Port of the German QWERTZ layout from `cantor-firmware-keyberon` (branch `mac-mode`),
with a Mac mode built from separate layers.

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

## Build

```shell
rustup target add thumbv7em-none-eabihf
cargo install flip-link cargo-binutils
rustup component add llvm-tools

cargo objcopy --release --bin central -- -O binary central.bin
cargo objcopy --release --bin peripheral -- -O binary peripheral.bin
```

## Flash (DFU)

Hold BOOT, tap RESET, release BOOT, then:

```shell
dfu-util -a 0 --dfuse-address 0x08000000:leave -D central.bin     # left half
dfu-util -a 0 --dfuse-address 0x08000000:leave -D peripheral.bin  # right half
```

## Flash layout

RMK's storage needs two equal flash sectors. Flash sectors 1 and 2
(0x08004000–0x0800BFFF, 16K each) hold the storage; the code starts at 0x0800C000
(`_stext` in `memory.x`, `STORAGE_*` in `src/central.rs`).

## macOS setup (once)

- System Settings → Keyboard → Keyboard Shortcuts → App Shortcuts → All Applications:
  bind `Window->Move & Resize->Left` / `Right` / `Fill` / … to
  Ctrl+Option+Cmd+Left / Right / Up / Down.
- If `^` and `<` are swapped: System Settings → Keyboard → Change Keyboard Type → ISO.
