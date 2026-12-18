//! Draws the Cantor keymap from the RMK keymap in `src/keymap.rs` with keymap-drawer
//! (<https://github.com/caksoylar/keymap-drawer>).
//!
//! `cargo run` writes the keymap-drawer input files: `cantor.yaml` (all layers) and
//! the A4 print pages `cantor-pc.yaml` and `cantor-mac.yaml`. `cargo run -- draw`
//! also runs keymap-drawer (through `uvx`) and sizes the print pages to A4.
//!
//! The keymap is read as text, so only the macros and constants used in
//! `keymap.rs` are known. Key codes there are US HID positions; the labels show
//! what a host with a German (QWERTZ) layout types.

use std::collections::BTreeSet;
use std::{fs, process};

const ROWS: usize = 4;
const COLS: usize = 12;
/// Columns drawn in rows 0-2: the outer pinky columns 0 and 11 are not used.
const DRAWN_COLS: std::ops::Range<usize> = 1..11;
/// Row 3 holds only the six thumb keys; its other grid positions don't exist.
const THUMB_COLS: std::ops::Range<usize> = 3..9;
/// Labels of the keyboard macros, in the order of `macro_sequences()`.
const MACRO_LABELS: &[&str] = &["~"];
/// Physical layout matching `DRAWN_COLS`: the QMK Cantor without the outer columns.
const LAYOUT_FILE: &str = "cantor_5col.json";
const KEYMAP_DRAWER: &str = "keymap-drawer==0.23.0";

/// Output files: name, layers of which OS (`None`: all), and whether it is an A4 page.
const PAGES: &[(&str, Option<Os>, bool)] = &[
    ("cantor", None, false),
    ("cantor-pc", Some(Os::Pc), true),
    ("cantor-mac", Some(Os::Mac), true),
];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mods {
    ctrl: bool,
    shift: bool,
    alt: bool,
    altgr: bool,
    gui: bool,
}

const NONE: Mods = Mods {
    ctrl: false,
    shift: false,
    alt: false,
    altgr: false,
    gui: false,
};
const SHIFT: Mods = Mods {
    shift: true,
    ..NONE
};
const ALT: Mods = Mods { alt: true, ..NONE };
const ALTGR: Mods = Mods {
    altgr: true,
    ..NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Os {
    Pc,
    Mac,
}

#[derive(Clone, Debug, PartialEq)]
enum Act {
    No,
    Trans,
    Key(String, Mods),
    Mods(Mods),
    Layer(usize),
    DefaultLayer(usize),
    Macro(usize),
}

#[derive(Clone, Debug, PartialEq)]
enum Binding {
    Single(Act),
    TapHold(Act, Act),
}

struct Layer {
    /// From the layer's comment, e.g. "symbols (Mac)".
    name: String,
    /// `None` for a layer shared by PC and Mac.
    os: Option<Os>,
    keys: Vec<Vec<Binding>>,
}

type Result<T> = std::result::Result<T, String>;

fn main() {
    let draw = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("draw") => true,
        Some(other) => {
            eprintln!("keymap-img: unknown argument {other}; usage: cargo run [-- draw]");
            process::exit(2);
        }
    };
    if let Err(e) = run(draw) {
        eprintln!("keymap-img: {e}");
        process::exit(1);
    }
}

fn run(draw: bool) -> Result<()> {
    let dir = env!("CARGO_MANIFEST_DIR");
    let src = fs::read_to_string(format!("{dir}/../src/keymap.rs")).map_err(|e| e.to_string())?;
    let layers = parse_layers(&src)?;
    for &(name, os, a4) in PAGES {
        let yaml = format!("{dir}/{name}.yaml");
        fs::write(&yaml, to_yaml(&layers, os, a4)?).map_err(|e| e.to_string())?;
        println!("wrote keymap_img/{name}.yaml");
        if !draw {
            continue;
        }
        let out = process::Command::new("uvx")
            .current_dir(dir)
            .args([
                "--from",
                KEYMAP_DRAWER,
                "keymap",
                "-c",
                "keymap_drawer.config.yaml",
            ])
            .args(["draw", &yaml])
            .stderr(process::Stdio::inherit())
            .output()
            .map_err(|e| format!("can't run uvx (is uv installed?): {e}"))?;
        if !out.status.success() {
            return Err(format!("keymap-drawer failed for {name}.yaml"));
        }
        let svg = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
        let svg = if a4 { fit_a4(&svg)? } else { svg };
        fs::write(format!("{dir}/{name}.svg"), svg).map_err(|e| e.to_string())?;
        println!("wrote keymap_img/{name}.svg");
    }
    Ok(())
}

/// keymap-drawer input for the layers of `page_os` (all layers if `None`). Shared
/// layers come last on a PC or Mac page and get that OS's labels.
fn to_yaml(layers: &[Layer], page_os: Option<Os>, a4: bool) -> Result<String> {
    let held = held_positions(layers);
    let mut order: Vec<usize> = (0..layers.len())
        .filter(|&i| page_os.is_none() || layers[i].os.is_none() || layers[i].os == page_os)
        .collect();
    if page_os.is_some() {
        order.sort_by_key(|&i| layers[i].os.is_none());
    }
    let mut out = format!(
        "# Generated from src/keymap.rs by keymap_img (cargo run); do not edit.\n\
         layout:\n  qmk_info_json: {LAYOUT_FILE}\n"
    );
    if a4 {
        out += "draw_config:\n  n_columns: 1\n";
    }
    out += "layers:\n";
    for i in order {
        let layer = &layers[i];
        let os = layer.os.or(page_os).unwrap_or(Os::Pc);
        out += &format!("  {}:\n", quote(&format!("{i} {}", layer.name)));
        let base = layers.iter().position(|l| l.os == Some(os)).unwrap_or(0);
        for r in 0..ROWS {
            let cols = if r == ROWS - 1 {
                THUMB_COLS
            } else {
                DRAWN_COLS
            };
            let mut cells = Vec::new();
            for c in cols {
                let falls_to_no = layers[base].keys[r][c] == Binding::Single(Act::No);
                let held = held[i].contains(&(r, c));
                cells.push(cell(&layer.keys[r][c], os, layers, held, falls_to_no)?);
            }
            out += &format!("  - [{}]\n", cells.join(", "));
        }
    }
    Ok(out)
}

/// Sets the SVG page size to A4 portrait and centers the drawing on it with a margin,
/// so that printing from a browser fills one page.
fn fit_a4(svg: &str) -> Result<String> {
    let end = svg.find('>').ok_or("not an SVG")?;
    let (tag, rest) = svg.split_at(end);
    let attr = |name: &str| -> Result<f64> {
        let start = tag
            .find(&format!(" {name}=\""))
            .ok_or(format!("SVG has no {name}"))?;
        let value = &tag[start + name.len() + 3..];
        value[..value.find('"').unwrap_or(0)]
            .parse()
            .map_err(|_| format!("SVG {name} is not a number"))
    };
    let (w, h) = (attr("width")?, attr("height")?);
    let margin = 0.04 * w.max(h);
    let (mut vw, mut vh) = (w + 2.0 * margin, h + 2.0 * margin);
    let a4 = 297.0 / 210.0;
    if vh / vw < a4 {
        vh = vw * a4;
    } else {
        vw = vh / a4;
    }
    let (x, y) = ((w - vw) / 2.0, (h - vh) / 2.0);
    let rest_of_tag = &tag[tag.find(" class=").ok_or("SVG has no class")?..];
    Ok(format!(
        "<svg width=\"210mm\" height=\"297mm\" viewBox=\"{x:.1} {y:.1} {vw:.1} {vh:.1}\"{rest_of_tag}{rest}"
    ))
}

/// One key as a keymap-drawer YAML flow value.
fn cell(b: &Binding, os: Os, layers: &[Layer], held: bool, falls_to_no: bool) -> Result<String> {
    let (t, h) = match b {
        Binding::Single(Act::Trans) if held || falls_to_no => (String::new(), None),
        Binding::Single(Act::Trans) => return Ok("{t: '▽', type: trans}".into()),
        Binding::Single(a) => (act_label(a, os, layers)?, None),
        Binding::TapHold(t, h) => (act_label(t, os, layers)?, Some(act_label(h, os, layers)?)),
    };
    let plain = h.is_none() && !held;
    let mut fields = Vec::new();
    if !t.is_empty() {
        fields.push(format!("t: {}", quote(&t)));
    }
    if let Some(h) = h {
        fields.push(format!("h: {}", quote(&h)));
    }
    if held {
        fields.push("type: held".into());
    }
    Ok(if plain {
        quote(&t)
    } else {
        format!("{{{}}}", fields.join(", "))
    })
}

fn act_label(a: &Act, os: Os, layers: &[Layer]) -> Result<String> {
    Ok(match a {
        Act::No | Act::Trans => String::new(),
        Act::Key(code, mods) => key_label(code, *mods, os)?,
        Act::Mods(m) => mod_label(*m, os),
        Act::Layer(n) => short_name(&layer(layers, *n)?.name),
        Act::DefaultLayer(n) => match layer(layers, *n)?.os {
            Some(Os::Mac) => "→Mac".into(),
            _ => "→PC".into(),
        },
        Act::Macro(i) => MACRO_LABELS
            .get(*i)
            .ok_or(format!("no label for macro {i}"))?
            .to_string(),
    })
}

fn layer(layers: &[Layer], n: usize) -> Result<&Layer> {
    layers.get(n).ok_or(format!("layer {n} does not exist"))
}

/// Label for a layer key: the first word of the layer name, shortened if long.
fn short_name(name: &str) -> String {
    let word = name.split_whitespace().next().unwrap_or(name);
    let len = if word.chars().count() <= 6 { 6 } else { 3 };
    let mut s: String = word.chars().take(len).collect();
    s[..1].make_ascii_uppercase();
    s
}

/// Grid positions to mark as held on each layer: the keys that activate it,
/// and the keys that activate those layers in turn.
fn held_positions(layers: &[Layer]) -> Vec<BTreeSet<(usize, usize)>> {
    fn visit(layers: &[Layer], target: usize, depth: usize) -> BTreeSet<(usize, usize)> {
        let mut set = BTreeSet::new();
        if depth > layers.len() {
            return set;
        }
        for (p, layer) in layers.iter().enumerate() {
            for (r, row) in layer.keys.iter().enumerate() {
                for (c, b) in row.iter().enumerate() {
                    let hold = match b {
                        Binding::Single(a) | Binding::TapHold(_, a) => a,
                    };
                    if *hold == Act::Layer(target) {
                        set.insert((r, c));
                        set.extend(visit(layers, p, depth + 1));
                    }
                }
            }
        }
        set
    }
    (0..layers.len()).map(|i| visit(layers, i, 0)).collect()
}

// ---------------------------------------------------------------- labels

/// German QWERTZ characters for a US HID key code: (plain, Shift, AltGr on PC).
fn german(code: &str) -> Option<(String, &'static str, &'static str)> {
    if code.len() == 1 && code.as_bytes()[0].is_ascii_uppercase() {
        let letter = match code {
            "Y" => "Z",
            "Z" => "Y",
            l => l,
        };
        let altgr = match code {
            "Q" => "@",
            "E" => "€",
            "M" => "µ",
            _ => "",
        };
        return Some((letter.into(), "", altgr));
    }
    let (plain, shift, altgr) = match code {
        "Kc1" => ("1", "!", ""),
        "Kc2" => ("2", "\"", "²"),
        "Kc3" => ("3", "§", "³"),
        "Kc4" => ("4", "$", ""),
        "Kc5" => ("5", "%", ""),
        "Kc6" => ("6", "&", ""),
        "Kc7" => ("7", "/", "{"),
        "Kc8" => ("8", "(", "["),
        "Kc9" => ("9", ")", "]"),
        "Kc0" => ("0", "=", "}"),
        "Minus" => ("ß", "?", "\\"),
        "Equal" => ("´", "`", ""),
        "LeftBracket" => ("Ü", "", ""),
        "RightBracket" => ("+", "*", "~"),
        "NonusHash" => ("#", "'", ""),
        "Semicolon" => ("Ö", "", ""),
        "Quote" => ("Ä", "", ""),
        "Grave" => ("^", "°", ""),
        "Comma" => (",", ";", ""),
        "Dot" => (".", ":", ""),
        "Slash" => ("-", "_", ""),
        "NonusBackslash" => ("<", ">", "|"),
        _ => return None,
    };
    Some((plain.into(), shift, altgr))
}

/// Option (+ Shift) characters of the macOS German layout.
fn mac_option(code: &str, shift: bool) -> Option<&'static str> {
    Some(match (code, shift) {
        ("Kc5", false) => "[",
        ("Kc6", false) => "]",
        ("Kc7", false) => "|",
        ("Kc7", true) => "\\",
        ("Kc8", false) => "{",
        ("Kc9", false) => "}",
        ("L", false) => "@",
        ("E", false) => "€",
        ("N", false) => "~",
        _ => return None,
    })
}

/// Labels of the keys that don't type a character.
fn named(code: &str) -> Option<String> {
    if let Some(n) = code.strip_prefix('F').filter(|n| n.parse::<u8>().is_ok()) {
        return Some(format!("F{n}"));
    }
    Some(
        match code {
            "Escape" => "Esc",
            "Enter" => "⏎",
            "Space" => "␣",
            "Tab" => "↹",
            "Backspace" => "⌫",
            "Delete" => "⌦",
            "Up" => "↑",
            "Down" => "↓",
            "Left" => "←",
            "Right" => "→",
            "Home" => "Home",
            "End" => "End",
            "PageUp" => "PgUp",
            "PageDown" => "PgDn",
            "CapsLock" => "⇪",
            "PrintScreen" => "PrtSc",
            "ScrollLock" => "ScrLk",
            "Pause" => "Pause",
            "MediaPlayPause" => "⏯",
            "MediaNextTrack" => "⏭",
            "MediaPrevTrack" => "⏮",
            "AudioVolUp" => "Vol+",
            "AudioVolDown" => "Vol-",
            "AudioMute" => "Mute",
            _ => return None,
        }
        .into(),
    )
}

fn modifier_key(code: &str) -> Option<Mods> {
    Some(match code {
        "LCtrl" | "RCtrl" => Mods { ctrl: true, ..NONE },
        "LShift" | "RShift" => SHIFT,
        "LAlt" => ALT,
        "RAlt" => ALTGR,
        "LGui" | "RGui" => Mods { gui: true, ..NONE },
        _ => return None,
    })
}

fn key_label(code: &str, mods: Mods, os: Os) -> Result<String> {
    let chars = german(code);
    if mods == NONE {
        return named(code)
            .or(chars.map(|c| c.0))
            .ok_or(format!("no label for key code {code}"));
    }
    let special = match (os, chars) {
        (_, Some((_, s, _))) if mods == SHIFT && !s.is_empty() => Some(s),
        (Os::Pc, Some((_, _, a))) if mods == ALTGR && !a.is_empty() => Some(a),
        (Os::Mac, _) if mods == ALT || mods == Mods { shift: true, ..ALT } => {
            mac_option(code, mods.shift)
        }
        _ => None,
    };
    match special {
        Some(s) => Ok(s.into()),
        None => Ok(format!(
            "{}{}",
            mod_prefix(mods, os),
            key_label(code, NONE, os)?
        )),
    }
}

fn mod_names(m: Mods, os: Os) -> Vec<&'static str> {
    let (ctrl, shift, alt, altgr, gui) = match os {
        Os::Pc => ("Ctrl", "Shift", "Alt", "AltGr", "Win"),
        Os::Mac => ("⌃", "⇧", "⌥", "⌥", "⌘"),
    };
    [
        (m.ctrl, ctrl),
        (m.alt, alt),
        (m.altgr, altgr),
        (m.shift, shift),
        (m.gui, gui),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect()
}

/// Hold label of a modifier key.
fn mod_label(m: Mods, os: Os) -> String {
    mod_names(m, os).join(if os == Os::Pc { "+" } else { "" })
}

/// Prefix for a key sent with modifiers, e.g. "⌃⌥⌘" or "Ctrl+".
fn mod_prefix(m: Mods, os: Os) -> String {
    match os {
        Os::Pc => mod_names(m, os).iter().map(|n| format!("{n}+")).collect(),
        Os::Mac => mod_label(m, os),
    }
}

// ---------------------------------------------------------------- parsing

fn parse_layers(src: &str) -> Result<Vec<Layer>> {
    let body = src
        .split_once("fn get_default_keymap")
        .ok_or("get_default_keymap() not found")?
        .1;
    let mut layers = Vec::new();
    let mut name: Option<String> = None;
    let mut rows: Option<Vec<Vec<Binding>>> = None;
    for line in body.lines().map(str::trim) {
        if rows.is_none() {
            if let Some(n) = line.strip_prefix("//").and_then(layer_comment) {
                if n.0 != layers.len() {
                    return Err(format!(
                        "layer comment {} found, expected {}",
                        n.0,
                        layers.len()
                    ));
                }
                name = Some(n.1);
            } else if line.starts_with("layer!(") {
                rows = Some(Vec::new());
            }
        } else if line.starts_with("])") {
            let keys = rows.take().unwrap_or_default();
            let name = name.take().ok_or(format!(
                "layer {} has no `// N: name` comment",
                layers.len()
            ))?;
            if keys.len() != ROWS || keys.iter().any(|r| r.len() != COLS) {
                return Err(format!("layer {} is not {ROWS} x {COLS}", layers.len()));
            }
            let os = if name.contains("(Mac)") {
                Some(Os::Mac)
            } else if name.contains("(PC)") {
                Some(Os::Pc)
            } else {
                None
            };
            layers.push(Layer { name, os, keys });
        } else if let Some(r) = rows.as_mut().filter(|_| line.starts_with('[')) {
            let code = line
                .split("//")
                .next()
                .unwrap_or("")
                .trim()
                .trim_end_matches(',');
            let inner = code.strip_prefix('[').and_then(|c| c.strip_suffix(']'));
            let inner = inner.ok_or(format!("can't read row: {line}"))?;
            r.push(
                split_args(inner)
                    .iter()
                    .map(|t| parse_binding(src, t))
                    .collect::<Result<_>>()?,
            );
        }
    }
    if layers.is_empty() {
        return Err("no layers found".into());
    }
    Ok(layers)
}

/// `0: QWERTZ base (PC). Pinky: ...` -> (0, "QWERTZ base (PC)")
fn layer_comment(c: &str) -> Option<(usize, String)> {
    let (num, rest) = c.split_once(':')?;
    let num = num.trim().parse().ok()?;
    let rest = rest.trim();
    let end = [". ", ", ", ": "]
        .iter()
        .filter_map(|s| rest.find(s))
        .min()
        .unwrap_or(rest.len());
    Some((num, rest[..end].trim_end_matches('.').into()))
}

fn parse_binding(src: &str, tok: &str) -> Result<Binding> {
    use Binding::{Single, TapHold};
    if is_ident(tok) {
        return parse_key_action(src, const_expr(src, tok)?);
    }
    let (name, args) = split_call(tok)?;
    let arg = |i: usize| {
        args.get(i)
            .copied()
            .ok_or(format!("missing argument in {tok}"))
    };
    Ok(match name {
        "a" => match arg(0)? {
            "No" => Single(Act::No),
            "Transparent" => Single(Act::Trans),
            other => return Err(format!("unknown a!({other})")),
        },
        "k" => Single(key(arg(0)?, NONE)),
        "shifted" => Single(key(arg(0)?, SHIFT)),
        "altgr" => Single(key(arg(0)?, ALTGR)),
        "opt" => Single(key(arg(0)?, ALT)),
        "wm" => Single(key(arg(0)?, parse_mods(src, arg(1)?)?)),
        "mt" => TapHold(key(arg(0)?, NONE), Act::Mods(parse_mods(src, arg(1)?)?)),
        "mtw" => TapHold(
            key(arg(0)?, parse_mods(src, arg(1)?)?),
            Act::Mods(parse_mods(src, arg(2)?)?),
        ),
        "th" => TapHold(key(arg(0)?, NONE), key(arg(1)?, NONE)),
        "mo" => Single(Act::Layer(parse_num(src, arg(0)?)?)),
        "pdf" => Single(Act::DefaultLayer(parse_num(src, arg(0)?)?)),
        "macros" => Single(Act::Macro(parse_num(src, arg(0)?)?)),
        other => return Err(format!("unknown key macro {other}!")),
    })
}

/// A `KeyAction::...` expression, as used in the keymap's constants.
fn parse_key_action(src: &str, expr: &str) -> Result<Binding> {
    let (name, args) = split_call(expr)?;
    match (name, args.as_slice()) {
        ("KeyAction::Single", [a]) => Ok(Binding::Single(parse_action(src, a)?)),
        ("KeyAction::TapHold", [t, h, ..]) => Ok(Binding::TapHold(
            parse_action(src, t)?,
            parse_action(src, h)?,
        )),
        _ => Err(format!("unknown key action: {expr}")),
    }
}

fn parse_action(src: &str, expr: &str) -> Result<Act> {
    let (name, args) = split_call(expr)?;
    let hid = |s: &str| -> String {
        let s = s.trim_start_matches("KeyCode::Hid(").trim_end_matches(')');
        s.trim_start_matches("HidKeyCode::").into()
    };
    Ok(match (name, args.as_slice()) {
        ("Action::Key", [k]) => key(&hid(k), NONE),
        ("Action::KeyWithModifier", [k, m]) => key(&hid(k), parse_mods(src, m)?),
        ("Action::Modifier", [m]) => Act::Mods(parse_mods(src, m)?),
        ("Action::LayerOn", [n]) => Act::Layer(parse_num(src, n)?),
        _ => return Err(format!("unknown action: {expr}")),
    })
}

fn key(code: &str, mods: Mods) -> Act {
    match modifier_key(code) {
        Some(m) if mods == NONE => Act::Mods(m),
        _ => Act::Key(code.into(), mods),
    }
}

/// `Mods::LALT.with_left_shift(true)`, or the name of a constant holding one.
fn parse_mods(src: &str, expr: &str) -> Result<Mods> {
    if is_ident(expr) {
        return parse_mods(src, const_expr(src, expr)?);
    }
    let mut m = NONE;
    for part in expr
        .split('.')
        .map(|p| p.trim().trim_start_matches("Mods::"))
    {
        let p = part.trim_end_matches("(true)").trim_start_matches("with_");
        match p {
            "LCTRL" | "RCTRL" | "left_ctrl" | "right_ctrl" => m.ctrl = true,
            "LSHIFT" | "RSHIFT" | "left_shift" | "right_shift" => m.shift = true,
            "LALT" | "left_alt" => m.alt = true,
            "RALT" | "right_alt" => m.altgr = true,
            "LGUI" | "RGUI" | "left_gui" | "right_gui" => m.gui = true,
            _ => return Err(format!("unknown modifier {part} in {expr}")),
        }
    }
    Ok(m)
}

fn parse_num(src: &str, s: &str) -> Result<usize> {
    if is_ident(s) {
        return parse_num(src, const_expr(src, s)?);
    }
    s.parse().map_err(|_| format!("not a number: {s}"))
}

/// The value of `const NAME: Type = value;` in the keymap.
fn const_expr<'a>(src: &'a str, name: &str) -> Result<&'a str> {
    let start = src
        .find(&format!("const {name}:"))
        .ok_or(format!("constant {name} not found"))?;
    let rest = &src[start..];
    let value = &rest[rest
        .find('=')
        .ok_or(format!("constant {name} has no value"))?
        + 1..];
    Ok(value[..value.find(';').unwrap_or(value.len())].trim())
}

fn is_ident(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_uppercase())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `name!(a, b)` or `path::name(a, b)` -> (name, [a, b])
fn split_call(s: &str) -> Result<(&str, Vec<&str>)> {
    let s = s.trim();
    let open = s.find('(').ok_or(format!("not a call: {s}"))?;
    let inner = s[open + 1..]
        .strip_suffix(')')
        .ok_or(format!("unbalanced: {s}"))?;
    Ok((s[..open].trim_end_matches('!'), split_args(inner)))
}

/// Splits at commas outside of brackets; drops empty parts (trailing commas).
fn split_args(s: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts.retain(|p| !p.is_empty());
    parts
}

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYMAP: &str = include_str!("../../src/keymap.rs");

    #[test]
    fn german_labels() {
        assert_eq!(key_label("Y", NONE, Os::Pc).unwrap(), "Z");
        assert_eq!(key_label("Kc7", SHIFT, Os::Pc).unwrap(), "/");
        assert_eq!(key_label("Q", ALTGR, Os::Pc).unwrap(), "@");
        assert_eq!(key_label("L", ALT, Os::Mac).unwrap(), "@");
        assert_eq!(
            key_label("Kc7", Mods { shift: true, ..ALT }, Os::Mac).unwrap(),
            "\\"
        );
        assert_eq!(
            key_label("Right", Mods { gui: true, ..NONE }, Os::Mac).unwrap(),
            "⌘→"
        );
    }

    #[test]
    fn layer_comments() {
        assert_eq!(
            layer_comment(" 0: QWERTZ base (PC). Pinky: x").unwrap(),
            (0, "QWERTZ base (PC)".into())
        );
        assert_eq!(
            layer_comment(" 5: symbols (Mac): AltGr").unwrap(),
            (5, "symbols (Mac)".into())
        );
        assert!(layer_comment("    pinky bottom row opens").is_none());
    }

    #[test]
    fn constants() {
        let b = parse_binding(KEYMAP, "LT_TILE_QUOTE").unwrap();
        assert_eq!(
            b,
            Binding::TapHold(Act::Key("Quote".into(), NONE), Act::Layer(7))
        );
        let m = parse_mods(KEYMAP, "CTRL_OPT_CMD").unwrap();
        assert_eq!(
            m,
            Mods {
                ctrl: true,
                alt: true,
                gui: true,
                ..NONE
            }
        );
    }

    #[test]
    fn whole_keymap() {
        let layers = parse_layers(KEYMAP).unwrap();
        assert_eq!(layers.len(), 8);
        assert_eq!(layers.iter().filter(|l| l.os == Some(Os::Mac)).count(), 4);
        assert!(layers[3].os.is_none());
        let held = held_positions(&layers);
        assert_eq!(held[3], BTreeSet::from([(3, 5), (3, 6)]));
        assert_eq!(held[7], BTreeSet::from([(2, 1), (2, 10), (3, 5)]));
        for &(_, os, a4) in PAGES {
            let yaml = to_yaml(&layers, os, a4).unwrap();
            // Rows 0-2 have 5 keys per half: the outer pinky columns are left out.
            let row = yaml.lines().find(|l| l.starts_with("  - [")).unwrap();
            assert_eq!(split_args(&row[5..row.len() - 1]).len(), 10);
        }
    }

    #[test]
    fn print_pages() {
        let layers = parse_layers(KEYMAP).unwrap();
        let names = |os| -> Vec<String> {
            let yaml = to_yaml(&layers, Some(os), true).unwrap();
            let headers = yaml.lines().filter(|l| l.starts_with("  '"));
            headers.map(|l| l[3..4].to_string()).collect()
        };
        assert_eq!(names(Os::Pc), ["0", "1", "2", "3"]);
        assert_eq!(names(Os::Mac), ["4", "5", "6", "7", "3"]);
        // The shared Fn layer gets Mac labels on the Mac page.
        let mac = to_yaml(&layers, Some(Os::Mac), true).unwrap();
        let fn_layer = &mac[mac.find("'3 ").unwrap()..];
        assert!(fn_layer.contains("'⌃'") && !fn_layer.contains("'Ctrl'"));
    }

    #[test]
    fn a4_page() {
        let svg =
            r#"<svg width="800" height="400" viewBox="0 0 800 400" class="keymap" x="1">body"#;
        let a4 = fit_a4(svg).unwrap();
        assert!(a4.starts_with(r#"<svg width="210mm" height="297mm" viewBox="-32.0 "#));
        assert!(a4.ends_with(r#" class="keymap" x="1">body"#));
    }
}
