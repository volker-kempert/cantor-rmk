//! Left half: scans its keys, receives the right half's keys over UART and
//! talks USB to the host.

#![no_main]
#![no_std]

mod board;
mod keymap;

use board::{COL, ROW, SIZE};
use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::bind_interrupts;
use embassy_stm32::flash::Flash;
use embassy_stm32::peripherals::{USART1, USB_OTG_FS};
use embassy_stm32::usart::{self, BufferedUart};
use embassy_stm32::usb::{self, Driver};
use panic_probe as _;
use rmk::config::{
    BehaviorConfig, DeviceConfig, KeyboardMacrosConfig, PositionalConfig, RmkConfig, StorageConfig,
};
use rmk::debounce::default_debouncer::DefaultDebouncer;
use rmk::futures::future::join;
use rmk::keyboard::Keyboard;
use rmk::matrix::direct_pin::DirectPinMatrix;
use rmk::split::central::run_peripheral_manager;
use rmk::split::{PeripheralMatrixConfig, SPLIT_MESSAGE_MAX_SIZE};
use rmk::storage::async_flash_wrapper;
use rmk::types::morse::{MorseMode, MorseProfile};
use rmk::usb::UsbTransport;
use rmk::{KeymapData, initialize_keymap_and_storage, run_all};
use static_cell::StaticCell;

/// Storage inside flash region 1 (sectors 0..=3, 16K each): sectors 1 and 2.
/// Keep in sync with `_stext` in memory.x.
const STORAGE_START: usize = 0x4000;
const STORAGE_SECTORS: u8 = 2;

bind_interrupts!(struct Irqs {
    OTG_FS => usb::InterruptHandler<USB_OTG_FS>;
    USART1 => usart::BufferedInterruptHandler<USART1>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Cantor central start");
    let p = embassy_stm32::init(board::config());

    // USB
    static EP_OUT_BUFFER: StaticCell<[u8; 1024]> = StaticCell::new();
    let mut usb_config = usb::Config::default();
    usb_config.vbus_detection = false;
    let driver = Driver::new_fs(
        p.USB_OTG_FS,
        Irqs,
        p.PA12,
        p.PA11,
        &mut EP_OUT_BUFFER.init([0; 1024])[..],
        usb_config,
    );

    // UART link to the right half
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

    let rmk_config = RmkConfig {
        device_config: DeviceConfig {
            // pid.codes test VID/PID, as used by many hobby keyboards
            vid: 0x1209,
            pid: 0x0001,
            manufacturer: "Cantor",
            product_name: "Cantor RMK",
            ..DeviceConfig::default()
        },
        ..Default::default()
    };

    // Flash region 1 has uniform 16K sectors; see STORAGE_START.
    let flash = async_flash_wrapper(
        Flash::new_blocking(p.FLASH)
            .into_blocking_regions()
            .bank1_region1,
    );
    let storage_config = StorageConfig {
        start_addr: STORAGE_START,
        num_sectors: STORAGE_SECTORS,
        ..Default::default()
    };

    let mut behavior_config = BehaviorConfig::default();
    behavior_config.morse.default_profile = MorseProfile::new(
        Some(false),
        Some(MorseMode::Normal),
        Some(keymap::HOLD_TIMEOUT_MS),
        Some(keymap::HOLD_TIMEOUT_MS),
    );
    behavior_config.keyboard_macros = KeyboardMacrosConfig::new(keymap::macro_sequences());

    let mut keymap_data = KeymapData::new(keymap::get_default_keymap());
    let per_key_config = PositionalConfig::default();
    let (keymap, mut storage) = initialize_keymap_and_storage(
        &mut keymap_data,
        flash,
        &storage_config,
        &mut behavior_config,
        &per_key_config,
    )
    .await;

    let pins = board::direct_pins!(p);
    let mut matrix =
        DirectPinMatrix::<_, _, ROW, COL, SIZE>::new(pins, DefaultDebouncer::new(), true);
    let mut keyboard = Keyboard::new(&keymap);
    let mut usb_transport = UsbTransport::new(driver, rmk_config.device_config);

    join(
        run_all!(matrix, storage, usb_transport, keyboard),
        run_peripheral_manager(
            0,
            uart,
            PeripheralMatrixConfig {
                rows: ROW as u8,
                cols: COL as u8,
                row_offset: 0,
                col_offset: COL as u8,
            },
        ),
    )
    .await;
}
