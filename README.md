# Cantor RMK firmware

[RMK](https://github.com/rmk-rs/rmk) firmware for the [Cantor](https://github.com/diepala/cantor)
split keyboard: two STM32F401CC Blackpills, German QWERTZ layout with a Mac mode.
The left half is the USB side (`central`), the right half the `peripheral`.

**Documentation: <https://volker-kempert.github.io/cantor-rmk/>**
([keymap](https://volker-kempert.github.io/cantor-rmk/keymap/),
[build and flash](https://volker-kempert.github.io/cantor-rmk/build-and-flash/),
[firmware internals](https://volker-kempert.github.io/cantor-rmk/internals/))

![Cantor keymap](keymap_img/cantor.svg)

Printable A4 pages: [PC layers](https://volker-kempert.github.io/cantor-rmk/assets/cantor-pc.svg),
[Mac layers](https://volker-kempert.github.io/cantor-rmk/assets/cantor-mac.svg).

## Quick start

Build (needs `rustup target add thumbv7em-none-eabihf`, `rustup component add
llvm-tools` and `cargo install flip-link cargo-binutils`):

```shell
for half in central peripheral; do
  cargo objcopy --release --bin $half -- -O binary $half.bin
  head -c 404 $half.bin > $half-vt.bin
  tail -c +$((0xC000 + 1)) $half.bin > $half-app.bin
done
```

Flash one half at a time, TRRS cable unplugged. Hold BOOT, tap RESET, release BOOT,
then:

```shell
half=central   # left half; use "peripheral" for the right half
dfu-util -a 0 --dfuse-address 0x08000000 -D $half-vt.bin
dfu-util -a 0 --dfuse-address 0x0800C000:leave -D $half-app.bin
```

Don't flash the full `$half.bin`: it would wipe the saved settings. See the
[documentation](https://volker-kempert.github.io/cantor-rmk/build-and-flash/) for
details and troubleshooting.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
