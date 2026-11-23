#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, \
    especially those holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::cell::RefCell;

use elpis_v::accelerometer::init_accelerometer;
use embedded_hal_bus::i2c::RefCellDevice;
use esp_backtrace as _; // link esp_backtrace's panic handler
use esp_hal::delay::Delay;
use esp_println as _; // Crucial: links the global defmt logger!

use defmt::info;
use embedded_hal_compat::ReverseCompat;
use esp_hal::i2c::master::I2c;
use esp_hal::main;
use lps22hb::LPS22HB;
use lps22hb::interface::I2cInterface;
use lps22hb::interface::i2c::I2cAddress;

const LPS22_I2C_ADDRESS: I2cAddress = I2cAddress::SA0_VCC;

// https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default();
    let peripherals = esp_hal::init(config);

    let sda = peripherals.GPIO5;
    let scl = peripherals.GPIO6;

    let i2c = I2c::new(peripherals.I2C0, esp_hal::i2c::master::Config::default())
        .unwrap()
        .with_sda(sda)
        .with_scl(scl);

    let i2c_bus = RefCell::new(i2c);
    let dev1_i2c = RefCellDevice::new(&i2c_bus);

    let mut delay = Delay::new();
    let lps22_i2c_interface = I2cInterface::init(dev1_i2c.reverse(), LPS22_I2C_ADDRESS);
    let mut lps22 = LPS22HB::new(lps22_i2c_interface);

    let mut bno080 = init_accelerometer(RefCellDevice::new(&i2c_bus), &mut delay);

    loop {
        let message_count = bno080.handle_one_message(&mut delay, 1u8);
        info!("message count: {}", message_count);
        let rotation = bno080.rotation_quaternion().unwrap();
        let linear_accel = bno080.linear_accel().unwrap();
        let gyro = bno080.gyro().unwrap();
        info!("rotation: {}", rotation);
        info!("acceleration: {}", linear_accel);
        info!("gyro: {}", gyro);
        lps22.one_shot().unwrap();
        let temperature = lps22.read_temperature().unwrap();
        info!("temperature: {}", temperature);
        delay.delay_millis(1000);
    }
}
