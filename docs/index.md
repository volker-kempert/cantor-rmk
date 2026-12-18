# Cantor RMK firmware

[RMK](https://github.com/rmk-rs/rmk) firmware for the
[Cantor](https://github.com/diepala/cantor) split keyboard, with a German QWERTZ
layout and a Mac mode.

![Cantor keymap](assets/cantor.svg){ .keymap }

## The keyboard

- Two STM32F401CC "Blackpill" boards, one per half.
- One GPIO pin per key (no matrix). Each half has 21 keys (3 rows of 6, plus 3 thumb
  keys); the outer pinky column is not used by this layout.
- The halves are linked by a TRRS cable carrying a UART (USART1, PB6/PB7).
- The **left half** is plugged into the computer (USB, firmware `central`).
  The **right half** sends its keys to the left half (firmware `peripheral`).

## Where to go next

- [Keymap](keymap.md): all layers, PC and Mac mode, and the macOS settings it needs.
- [Build and flash](build-and-flash.md): build the firmware and flash it over USB (DFU).
- [Firmware internals](internals.md): flash layout, source files and how the keymap
  image is drawn.

## History

This is a port of the layout from `cantor-firmware-keyberon` (branch `mac-mode`) to RMK.
The Mac mode is built from separate layers, and the chosen mode is saved in flash.

## License

MIT or Apache-2.0, at your option.
