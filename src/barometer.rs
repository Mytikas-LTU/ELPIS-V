use embedded_hal_bus::i2c::RefCellDevice;
use embedded_hal_compat::{Reverse, ReverseCompat};
use esp_hal::{Blocking, i2c::master::I2c};
use lps22hb::{
    LPS22HB,
    interface::{I2cInterface, i2c::I2cAddress},
};

const LPS22_I2C_ADDRESS: I2cAddress = I2cAddress::SA0_VCC;

pub fn init_barometer<'a>(
    i2c: RefCellDevice<'a, I2c<'a, Blocking>>,
) -> LPS22HB<I2cInterface<Reverse<RefCellDevice<'a, I2c<'a, Blocking>>>>> {
    let lps22_i2c_interface = I2cInterface::init(i2c.reverse(), LPS22_I2C_ADDRESS);
    LPS22HB::new(lps22_i2c_interface)
}
