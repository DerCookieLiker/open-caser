# Open Caster

An open-source userspace HID driver for the Rode Caster Pro II, written in Rust.

## Overview

This project provides a reverse-engineered driver for communicating with the Rode Caster Pro II audio mixer over USB HID. It captures and parses raw HID reports from the device, enabling third-party integrations and automation without relying on the proprietary Rode Central app.

## Architecture

```
┌────────────┐         ┌──────────────┐         ┌────────────┐
│  Device    │ events  │   Driver     │ events  │   App      │
│  (thread)  │────────►│  (manager)   │────────►│            │
│            │         │              │         │            │
│ read loop  │         │  discovery   │         │ consume    │
│ parse HID  │         │  lifecycle   │         │ events     │
│            │◄────────│              │◄────────│            │
└────────────┘ commands└──────────────┘ commands└────────────┘
```

- **rodecore** — The driver library. Handles device discovery, HID communication, and packet parsing.
- **rode-test-app** — A CLI tool for sniffing and dumping raw HID packets from the device.

## Project Structure

```
open-caster/
├── rodecore/              # Driver library
│   └── src/
│       ├── lib.rs         # Module declarations
│       ├── driver.rs      # Device manager thread (discovery, lifecycle)
│       ├── device.rs      # RodeCasterProII read loop + I/O
│       ├── config.rs      # Driver configuration (VID, PID, timeouts)
│       ├── commands.rs    # Commands sent to the driver/device
│       ├── events.rs      # Events emitted from the device
│       └── error.rs       # Error types
├── rode-test-app/         # CLI packet sniffer
│   └── src/
│       └── main.rs
└── Cargo.toml             # Workspace definition
```

## Prerequisites

- Rust (edition 2024)
- Linux with `libudev-dev` installed (for HID access)
- Rode Caster Pro II connected via USB
- User must have permission to access HID devices (add a udev rule or run as root)

### udev Rule (recommended)

Create `/etc/udev/rules.d/99-rode.rules`:

```
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="19f7", MODE="0666"
```

Then reload:

```bash
sudo udevadm control --reload-rules && sudo udevadm trigger
```

## Building

```bash
cargo build
```

## Running the Packet Sniffer

```bash
cargo run -p rode-test-app
```

This connects to the first Rode device found and dumps raw HID reports in hex + ASCII:

```
[64b]   03 04 00 00 00 ad 10 a7 b0 ...  |............|
```

## Usage as a Library

```rust
use rodecore::{config::DriverConfigBuilder, driver::RodeDriver, events::DriverEvents};

let (cmd_tx, event_rx) = RodeDriver::new(DriverConfigBuilder::new().build()).unwrap();

loop {
    match event_rx.0.recv() {
        Ok(DriverEvents::RawPacket { data }) => {
            println!("Got {} bytes", data.len());
        }
        Ok(DriverEvents::DriverStateChange { state }) => {
            println!("Driver state: {state}");
        }
        _ => {}
    }
}
```

## Goal

The end goal is a full open-source replacement for the Rode Central app — a **Tauri desktop application** with a UI that provides similar functionality:

- Fader level monitoring and control
- Channel configuration (mic gain, EQ, compression, effects)
- Sound pad management and assignment
- Mixer routing and submix control
- Device settings (headphone output, Bluetooth, USB audio routing)
- Firmware information and device status
- Preset management (save/load/export)

The Tauri app will consume `rodecore` as a library, bridging driver events to the frontend via Tauri's event system and exposing commands through Tauri's IPC.

## Status

Early stage — currently focused on packet sniffing and protocol reverse engineering. Parsing of specific report types (faders, buttons, encoders) is planned.

## References

- [https://github.com/parzival-space/rodecaster-utility](https://github.com/parzival-space/rodecaster-utility)
- [https://github.com/openrazer/openrazer/wiki/Reverse-Engineering-USB-Protocol](https://github.com/openrazer/openrazer/wiki/Reverse-Engineering-USB-Protocol)
- [https://santeri.pikarinen.com/pages/usb_hid_reverse_engineering/](https://santeri.pikarinen.com/pages/usb_hid_reverse_engineering/)
- [https://github.com/Jordan-Milner/rodecaster-control](https://github.com/Jordan-Milner/rodecaster-control)
- [https://github.com/GoXLR-on-Linux/goxlr-utility](https://github.com/GoXLR-on-Linux/goxlr-utility)

## License

MIT
