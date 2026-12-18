# Keymap

![Cantor keymap](assets/cantor.svg){ .keymap }

The image is drawn from `src/keymap.rs` on every change, so it always shows the
current firmware. The labels show what a computer set to the **German (QWERTZ)**
keyboard layout types. How to read it:

- Small text at the bottom of a key: what the key does when **held**.
- `▽`: transparent, the key does what it does on the layer below.
- Red key: the key you hold to reach this layer.
- Empty key: does nothing. The unused outer pinky columns are not drawn.

## Print

One A4 page per mode, without the unused outer pinky columns:

- [PC layers](assets/cantor-pc.svg) (layers 0–3)
- [Mac layers](assets/cantor-mac.svg) (layers 4–7, and the Fn layer with Mac labels)

Open the page and print it from the browser. The page size is already A4 portrait;
choose "fit to page" if your browser offers it.

## Layers

| Layer | PC | Mac | How to reach it |
|---|---|---|---|
| Base (QWERTZ) | 0 | 4 | default |
| Symbols | 1 | 5 | hold the right inner thumb key |
| Numbers and navigation | 2 | 6 | hold the left inner thumb key |
| Function and media | 3 | 3 | hold both inner thumb keys |
| Window tiling | – | 7 | on the Mac num layer, hold a pinky bottom key |

## Modifiers

- Pinky keys on the base, symbol and num layers: **middle row** held is Shift,
  **bottom row** held is Gui (Windows key / Cmd).
- Thumb keys: Esc and Tab held are **Ctrl**, Enter and Space held are **Alt** (Option).
- Hold keys decide by time only: a key held longer than 200 ms is the modifier.

## PC and Mac mode

The **Mac/PC toggle** is on the num layer: left middle finger, bottom row (`→Mac` /
`→PC` in the image). The mode is saved in flash and is kept when you unplug the
keyboard. It goes back to PC mode after flashing a new firmware.

Differences in Mac mode:

- The symbols that need AltGr on a PC are sent as the macOS German Option
  combinations: `[ ] { } | \ @ €`.
- `~` is sent as Option+N followed by Space (Option+N alone is a dead key on macOS).
- Pos1 and End send Cmd+Left and Cmd+Right.
- The pinky bottom keys on the num layer open the **window tiling** layer when held.
  Its arrow keys send Ctrl+Option+Cmd+arrow.

## macOS setup (once)

- **Window tiling:** System Settings → Keyboard → Keyboard Shortcuts → App Shortcuts →
  All Applications: bind `Window->Move & Resize->Left` / `Right` / `Fill` / … to
  Ctrl+Option+Cmd+Left / Right / Up / Down.
- **Swapped `^` and `<`:** System Settings → Keyboard → Change Keyboard Type → ISO.
