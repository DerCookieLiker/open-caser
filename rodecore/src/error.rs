use hidapi::HidError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DriverError {
   #[error("HID API initialization failed {0}")]
   HidInitError(#[from] HidError),

   #[error("No matching device found for Vendor ID: {vendor_id:04x}, Product ID: {product_id:04x}")]
   DeviceNotFoundError {vendor_id: u16, product_id: u16},
}