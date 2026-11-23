use bno080::{interface::I2cInterface, wrapper::BNO080};
use embedded_hal_bus::i2c::RefCellDevice;
use esp_hal::{Blocking, delay::Delay, i2c::master::I2c};

const IMU_REPORTING_RATE_HZ: u16 = 200;
const IMU_REPORTING_INTERVAL_MS: u16 = 1000 / IMU_REPORTING_RATE_HZ;

pub fn init_accelerometer<'a>(
    i2c: RefCellDevice<'a, I2c<'a, Blocking>>,
    delay: &mut Delay,
) -> BNO080<I2cInterface<RefCellDevice<'a, I2c<'a, Blocking>>>> {
    let iface = bno080::interface::I2cInterface::default(i2c);
    let mut bno080 = BNO080::new_with_interface(iface);
    bno080.init(delay).unwrap();

    bno080
        .enable_rotation_vector(IMU_REPORTING_INTERVAL_MS)
        .unwrap();
    bno080
        .enable_linear_accel(IMU_REPORTING_INTERVAL_MS)
        .unwrap();
    bno080.enable_gyro(IMU_REPORTING_INTERVAL_MS).unwrap();
    bno080
}
