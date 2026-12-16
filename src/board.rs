//! Hardware shared by both halves: clocks, key pins and the UART link.

use embassy_stm32::Config;
use embassy_stm32::rcc::{self, mux};
use embassy_stm32::time::Hertz;

/// Rows and columns of one half.
pub const ROW: usize = 4;
pub const COL: usize = 6;
pub const SIZE: usize = ROW * COL;

/// 25 MHz HSE -> 84 MHz system clock, 48 MHz USB clock.
pub fn config() -> Config {
    let mut config = Config::default();
    config.rcc.hse = Some(rcc::Hse {
        freq: Hertz(25_000_000),
        mode: rcc::HseMode::Oscillator,
    });
    config.rcc.pll_src = rcc::PllSource::HSE;
    config.rcc.pll = Some(rcc::Pll {
        prediv: rcc::PllPreDiv::DIV25,  // 1 MHz
        mul: rcc::PllMul::MUL336,       // 336 MHz
        divp: Some(rcc::PllPDiv::DIV4), // 84 MHz
        divq: Some(rcc::PllQDiv::DIV7), // 48 MHz
        divr: None,
    });
    config.rcc.sys = rcc::Sysclk::PLL1_P;
    config.rcc.ahb_pre = rcc::AHBPrescaler::DIV1;
    config.rcc.apb1_pre = rcc::APBPrescaler::DIV2;
    config.rcc.apb2_pre = rcc::APBPrescaler::DIV1;
    config.rcc.mux.clk48sel = mux::Clk48sel::PLL1_Q;
    config
}

/// Key pins of one half (one GPIO per key, active low). `_` marks a position
/// without a key. Both halves are wired identically; the right half passes
/// `mirrored` so that its columns count from the inside out like in the keymap.
macro_rules! direct_pins {
    ($p:ident) => {
        $crate::board::direct_pins!(@build $p, [
            [PB1, PB10, PA8, PB15, PB14, PB13],
            [PB9, PB8,  PB5, PB4,  PB3,  PA15],
            [PA3, PA4,  PA5, PA6,  PA7,  PB0 ],
            [_,   _,    _,   PA2,  PA1,  PA0 ],
        ])
    };
    ($p:ident, mirrored) => {
        $crate::board::direct_pins!(@build $p, [
            [PB13, PB14, PB15, PA8, PB10, PB1],
            [PA15, PB3,  PB4,  PB5, PB8,  PB9],
            [PB0,  PA7,  PA6,  PA5, PA4,  PA3],
            [PA0,  PA1,  PA2,  _,   _,    _  ],
        ])
    };
    (@build $p:ident, [$([$($pin:tt),+ $(,)?]),+ $(,)?]) => {
        [$([$($crate::board::direct_pins!(@pin $p, $pin)),+]),+]
    };
    (@pin $p:ident, _) => {
        None
    };
    (@pin $p:ident, $pin:ident) => {
        Some(embassy_stm32::gpio::Input::new($p.$pin, embassy_stm32::gpio::Pull::Up))
    };
}
pub(crate) use direct_pins;
