//! Right half: scans its keys and sends them to the left half over UART.

#![no_main]
#![no_std]

mod board;

use board::{COL, ROW, SIZE};
use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::bind_interrupts;
use embassy_stm32::peripherals::USART1;
use embassy_stm32::usart::{self, BufferedUart};
use panic_probe as _;
use rmk::debounce::default_debouncer::DefaultDebouncer;
use rmk::futures::future::join;
use rmk::matrix::direct_pin::DirectPinMatrix;
use rmk::run_all;
use rmk::split::SPLIT_MESSAGE_MAX_SIZE;
use rmk::split::peripheral::run_rmk_split_peripheral;
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    USART1 => usart::BufferedInterruptHandler<USART1>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Cantor peripheral start");
    let p = embassy_stm32::init(board::config());

    static TX_BUF: StaticCell<[u8; SPLIT_MESSAGE_MAX_SIZE]> = StaticCell::new();
    static RX_BUF: StaticCell<[u8; SPLIT_MESSAGE_MAX_SIZE]> = StaticCell::new();
    let uart = BufferedUart::new(
        p.USART1,
        p.PB7,
        p.PB6,
        &mut TX_BUF.init([0; SPLIT_MESSAGE_MAX_SIZE])[..],
        &mut RX_BUF.init([0; SPLIT_MESSAGE_MAX_SIZE])[..],
        Irqs,
        usart::Config::default(),
    )
    .unwrap();

    let pins = board::direct_pins!(p, mirrored);
    let mut matrix =
        DirectPinMatrix::<_, _, ROW, COL, SIZE>::new(pins, DefaultDebouncer::new(), true);

    join(run_all!(matrix), run_rmk_split_peripheral(uart)).await;
}
