# Build and flash

## Tools (once)

```shell
rustup target add thumbv7em-none-eabihf
rustup component add llvm-tools
cargo install flip-link cargo-binutils
brew install dfu-util          # macOS; on Linux use the distribution package
```

## Build

```shell
for half in central peripheral; do
  cargo objcopy --release --bin $half -- -O binary $half.bin
  # Split at the storage gap: vector table, and code from 0x0800C000
  head -c 404 $half.bin > $half-vt.bin
  tail -c +$((0xC000 + 1)) $half.bin > $half-app.bin
done
```

This makes two files per half. They are flashed separately so that the settings
stored in flash between them are kept (see [Firmware internals](internals.md#flash-layout)).

!!! warning "Check the size"
    The full `.bin` must be well below 256 KB (about 170 KB for `central`). A file of
    several MB is stale or broken: rebuild it.

## Flash over USB (DFU)

Flash one half at a time, with the **TRRS cable unplugged**. Connect the half
directly to the computer by USB.

1. Put the board into DFU mode: hold **BOOT**, tap **RESET**, release **BOOT**.
2. Check that it is found: `dfu-util -l` must list a device `[0483:df11]`.
3. Flash:

```shell
half=central   # left half; use "peripheral" for the right half
dfu-util -a 0 --dfuse-address 0x08000000 -D $half-vt.bin
dfu-util -a 0 --dfuse-address 0x0800C000:leave -D $half-app.bin
```

`:leave` starts the new firmware right away. The left half then shows up on USB as
"Cantor RMK" (`1209:0001`).

!!! danger "Don't flash the full `.bin`"
    The full `$half.bin` has a zero-filled gap where the settings are stored. Flashing
    it overwrites them.

With an SWD debug probe you can also flash and see the log with `cargo run --release
--bin central` (it uses `probe-rs`, see `.cargo/config.toml`).

## Troubleshooting

### `dfu-util -l` finds no device

Check whether the computer sees the board at all. On macOS:

```shell
system_profiler SPUSBDataType | grep -B3 -A6 0x0483
```

If nothing is found:

- **Not in DFU mode.** Try again: hold BOOT, tap RESET, release BOOT about half a
  second later. Or hold BOOT while you plug in the cable.
- **Charge-only cable.** Many USB-C cables have no data lines. Use one that is known
  to carry data.
- **Hub or dock.** Plug the board directly into the computer.
- **Bootloader quirk.** The STM32F401/F411 ROM bootloader sometimes fails to start
  USB. Retry a few times.

### dfu-util reports "last page not written"

The file is larger than the flash. The `.bin` is stale or broken: build it again
(see [Build](#build)).
