#[derive(Debug, Clone)]
pub enum DriverEvents {
   DriverStateChange {state: String},

   RawPacket {data: Vec<u8>},

   FaderMoved {channel: u16, value: u32}
}