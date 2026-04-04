
use btleplug;
use btleplug::api::{Central, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures_util::StreamExt;
use hex;
use prost::Message;
use std::future::Future;
use std::time::Duration;
use tokio::time;
use uuid::Uuid;

use protobufs::meshtastic::{to_radio, ToRadio};

const FROM_RADIO_UUID: Uuid = uuid::uuid!("2c55e69e-4993-11ed-b878-0242ac120002");
const TO_RADIO_UUID: Uuid = uuid::uuid!("f75c76d2-129e-4dad-a1dd-7866124401e7");
const FROM_NUM_UUID: Uuid = uuid::uuid!("ed9da18c-a800-4f66-a670-aa7547e34453");
const LOG_RECORD_UUID: Uuid = uuid::uuid!("5a3d6e49-06e6-4423-9944-e9de8cdf9547");

const HEADER: [u8; 2] = [0x94, 0xC3];

#[derive(Debug)]
pub struct Meshtastic {
    name: String,
    peripheral: Peripheral,
    char_from: Characteristic,
    char_to: Characteristic,
    char_num: Characteristic,
    char_log: Characteristic,
}

impl Meshtastic {
    pub fn new(name: String) -> impl Future<Output = Result<Self, btleplug::Error>> {
        async {
            let manager = Manager::new().await.unwrap();
            let adapters = manager.adapters().await?;
            let central = adapters.into_iter().nth(0).unwrap();

            central.start_scan(ScanFilter::default()).await?;
            time::sleep(Duration::from_secs(2)).await;
            let p = connect_meshru(&central, &name).await?;

            println!("Connecting...");
            p.connect().await?;
            time::sleep(Duration::from_secs(2)).await;
            println!("Discovering...");
            p.discover_services().await?;
            time::sleep(Duration::from_secs(2)).await;

            let from = get_characteristic(&p, FROM_RADIO_UUID);
            let to = get_characteristic(&p, TO_RADIO_UUID);
            let num = get_characteristic(&p, FROM_NUM_UUID);
            let log = get_characteristic(&p, LOG_RECORD_UUID);

            println!("Device Ready");
            Ok::<Meshtastic, btleplug::Error>(Meshtastic {
                name: name,
                peripheral: p,
                char_from: from,
                char_to: to,
                char_num: num,
                char_log: log,
            })
        }
    }

    pub async fn send_message(&self, message: Vec<u8>) -> Result<(), btleplug::Error>{
        self.peripheral.write(&self.char_to, &message, WriteType::WithResponse).await?;
        Ok(())
    }

    pub async fn start_service(&self) -> Result<(), btleplug::Error>{

        println!("Starting service...");
        let request_config = ToRadio {
            payload_variant: Some(to_radio::PayloadVariant::WantConfigId(3)),
        };

        let mut buf = Vec::new();
        request_config.encode(&mut buf).unwrap();
        let message = create_message(&mut buf);

        println!("Sending Startup Message {}", hex::encode(&message));
        self.send_message(message).await?;
        time::sleep(Duration::from_millis(200)).await;

        println!("Initial download of data");
        while let Ok(message) = self.peripheral.read(&self.char_from).await {
            println!("Message received: {:?}", message);
        }

        println!("Subscribing");
        self.peripheral.subscribe(&self.char_num).await?;

        println!("Waiting for notifications from device");
        let mut notify_stream = self.peripheral.notifications().await?;
        while let Some(event) = notify_stream.next().await {
            println!("Notification from {:?}", event);
        }

        Ok(())
    }

    pub async fn stop_service(&self) -> Result<(), btleplug::Error>{
        self.peripheral.disconnect().await
    }
}

fn create_message(mut buf: &mut Vec<u8>) -> Vec<u8> {
    let mut message = Vec::from(HEADER);
    let len: u16 = buf.len() as u16;
    let mut lenv = len.to_be_bytes().to_vec();
    message.append(&mut lenv);
    message.append(&mut buf);
    message
}

async fn connect_meshru(central: &Adapter, name: &String) -> Result<Peripheral, btleplug::Error> {
    for p in central.peripherals().await.unwrap() {
        if p.properties()
            .await
            .unwrap()
            .unwrap()
            .local_name
            .iter()
            .any(|n| n.contains(&*name))
        {
            return Ok(p);
        }
   }
   Err(btleplug::Error::Other(format!("Could not find {name}").into()))
}

fn get_characteristic(peripheral: &Peripheral, id: Uuid) -> Characteristic {
    let chars = peripheral.characteristics();
    chars.iter().find(|c| c.uuid == id).unwrap().clone()
}
