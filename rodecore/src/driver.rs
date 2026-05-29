use std::{sync::mpsc, thread, time::Duration};

use crate::{commands::DriverCommands, config::DriverConfig, device::RodeCasterProII, error::DriverError::{self, HidInitError}, events::DriverEvents};
use hidapi::{DeviceInfo, HidApi};

pub struct RodeDriver {
   pub driver_config: DriverConfig,
   pub hid_api: HidApi,
   pub event_tx: mpsc::SyncSender<DriverEvents>,
   pub cmd_rx: mpsc::Receiver<DriverCommands>
}

pub struct EventReceiver(pub mpsc::Receiver<DriverEvents>);
pub struct CommandSender(pub mpsc::SyncSender<DriverCommands>);

impl RodeDriver {
   pub fn new(config: DriverConfig) -> Result<(CommandSender, EventReceiver), Box<DriverError>> {
      
      let (cmd_tx, cmd_rx) = mpsc::sync_channel(100);
      let (event_tx, event_rx) = mpsc::sync_channel(100);

      let driver = RodeDriver {
         driver_config: config,
         hid_api: HidApi::new().map_err( |e | HidInitError(e))?,
         event_tx: event_tx,
         cmd_rx: cmd_rx
      };

      thread::spawn(move || {
         println!("Start Driver Thread");
         driver.run();
      });


      Ok( (CommandSender(cmd_tx), EventReceiver(event_rx)))

   }

   fn run(mut self) -> Result<(), DriverError> {

      let device = self.discover_device()?;

      
      
      let device_con = self.hid_api.open(device.vendor_id(), device.product_id()).map_err(|_|  DriverError::DeviceNotFoundError { vendor_id: device.vendor_id(), product_id: device.product_id() })?;

      let (dev_cmd_tx, dev_cmd_rx) = mpsc::sync_channel(100);
      let handle = RodeCasterProII::open(device_con, self.event_tx.clone(), dev_cmd_rx);

      loop {
         match self.cmd_rx.try_recv() {
            Ok(DriverCommands::SHUTDOWN) => {
               let _ = dev_cmd_tx.send(DriverCommands::SHUTDOWN);
               let _ = handle.join();
               break
            },
            _ => {}
         }

         thread::sleep(Duration::from_millis(50));
      }

      Ok(())
   }

   fn discover_device(&self) -> Result<DeviceInfo, DriverError> {
      for device in self.hid_api.device_list().into_iter() {
         if device.vendor_id() == self.driver_config.vendor_id {

            return Ok(device.clone());
         }
      }
      Err(DriverError::DeviceNotFoundError { vendor_id: self.driver_config.vendor_id, product_id: self.driver_config.product_id.or(Some(0)).unwrap() })

   }
}