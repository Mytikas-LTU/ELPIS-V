#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, \
    especially those holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_println as _; // Crucial: links the global defmt logger!

use defmt::info;
use embedded_hal_compat::ReverseCompat;
use esp_hal::clock::CpuClock;
use esp_hal::i2c::master::I2c;
use esp_hal::main;
use lps22hb::LPS22HB;
use lps22hb::interface::I2cInterface;
use lps22hb::interface::i2c::I2cAddress;

const I2C_ADDRESS: I2cAddress = I2cAddress::SA0_VCC;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // perhaps this should be `peripherals.IC21`?
    let i2c = I2c::new(peripherals.I2C0, esp_hal::i2c::master::Config::default())
        .unwrap()
        .with_sda(peripherals.GPIO2)
        .with_scl(peripherals.GPIO3)
        .reverse();

    let i2c_interface = I2cInterface::init(i2c, I2C_ADDRESS);

    let mut lps22 = LPS22HB::new(i2c_interface);

    loop {
        info!("try to acquire");
        lps22.one_shot().unwrap();
        info!("finished acquiring");
        let temperature = lps22.read_temperature().unwrap();
        info!("temperature: {}", temperature);
    }
}
