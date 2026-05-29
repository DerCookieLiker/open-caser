#[derive(Debug)]
pub struct DriverConfig {
   pub vendor_id:         u16,
   pub product_id:        Option<u16>,
   pub read_timeout:      u64,
   pub header_min_length: usize,
   pub reconnect:         bool
}


pub struct DriverConfigBuilder {
   config: DriverConfig
}


impl DriverConfigBuilder {
   pub fn new() -> Self {
      Self {
         config: DriverConfig { 
            vendor_id: 0x19f7,
            product_id: None,
            read_timeout: 1000,
            header_min_length: 10,
            reconnect: true
         },
      }
   }

   pub fn with_vendor_id(mut self, vendor_id: u16) -> Self {
      self.config.vendor_id = vendor_id;
      self
   }

   pub fn with_product_id(mut self, product_id: u16) -> Self {
      self.config.product_id = Some(product_id);
      self
   }

   pub fn set_min_header_length(mut self, length: usize) -> Self {
      self.config.header_min_length = length;
      self
   }

   pub fn set_reconnect(mut self, reconnect: bool) -> Self {
      self.config.reconnect = reconnect;
      self
   }

   pub fn set_read_timeout(mut self, read_timeout: u64) -> Self {
      self.config.read_timeout = read_timeout;
      self
   }

   pub fn build(&self) -> DriverConfig {
      DriverConfig { 
            vendor_id: self.config.vendor_id,
            product_id: self.config.product_id,
            read_timeout: self.config.read_timeout,
            header_min_length: self.config.header_min_length,
            reconnect: self.config.reconnect
         }
      }
}