use rodecore::{config::DriverConfigBuilder, driver::RodeDriver, events::DriverEvents};


fn main() {

    let (cmd_tx, event_rx) = match RodeDriver::new(DriverConfigBuilder::new().build()) {
        Ok(r) => r,
        Err(e) => {
            println!("Error: {}", e.to_string());
            return
        }
    };

    loop {
        match event_rx.0.recv() {
            Ok(DriverEvents::DriverStateChange { state }) => println!("State Change from driver: {state}"),
            Ok(DriverEvents::RawPacket { data }) => {
                let hex: Vec<String> = data.iter().map(|f | format!("{f:02x}")).collect();
                let ascii: String = data.iter().map(|&b| if b.is_ascii_graphic() { b as char } else { '.' }).collect();

                println!("[{:2}b]   {}  |{}|", data.len(), hex.join(" "), ascii)
            }
            Err(e) => {println!("Error {}", e.to_string()); break}
            _ => {}
        };
    }
}