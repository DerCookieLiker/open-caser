use std::{sync::mpsc, thread::{self, JoinHandle}, time::Duration};

use hidapi::HidDevice;

use crate::{commands::DriverCommands, events::DriverEvents};

pub struct RodeCasterProII {
   device: HidDevice,
   event_tx: mpsc::SyncSender<DriverEvents>,
   cmd_rx: mpsc::Receiver<DriverCommands>
}

impl RodeCasterProII {
   pub fn open(
      device: HidDevice,
      event_tx: mpsc::SyncSender<DriverEvents>,
      cmd_rx: mpsc::Receiver<DriverCommands>
   ) -> JoinHandle<()> {
      let rode = RodeCasterProII {
         device: device,
         event_tx: event_tx,
         cmd_rx: cmd_rx
      };

      thread::spawn(move || 
         rode.start()
      )
   }

   fn start(mut self) {
      self.device.set_blocking_mode(true);
      self.device.send_output_report(&vec![0x03, 0x04, 0x00, 0x00, 0x00, 0xAD, 0x10, 0xA7, 0xB0]).expect("Could not send");
      let mut buf = [0u8; 64];

      loop {
         match self.cmd_rx.try_recv() {
            Ok(DriverCommands::SHUTDOWN) => break,
            Err(_) => {}
         }

         
         match self.device.read_timeout(&mut buf, 500) {
            Ok(len) => {
               if len > 0 {
                  self.process_input(&buf[..len]);
               }
            }
            Err(_) => {
               break;
            }
         }
      }
   }

   fn process_input(&self, input: &[u8]) {
      self.event_tx.send(DriverEvents::RawPacket { data: input.to_vec() });
   }
}