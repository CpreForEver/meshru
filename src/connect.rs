
use std::future::Future;
use std::time::Duration;
use btleplug;
use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use btleplug::platform::{Adapter, Peripheral};
use tokio::time;

pub enum MeshActions {
    FromRadio,
    ToRadio,
    FromNum,
    LogRecord,
    LogAsString,
}

#[derive(Debug)]
pub struct Meshtastic {
    name: String,
    peripheral: Peripheral,
}

impl Meshtastic {
    pub fn new(name: String) -> impl Future<Output = Result<Self, btleplug::Error>> {
        async {
            let manager = Manager::new().await.unwrap();
            let adapters = manager.adapters().await?;
            let central = adapters.into_iter().nth(0).unwrap();

            central.start_scan(ScanFilter::default()).await?;
            time::sleep(Duration::from_secs(2)).await;

            let p = connect_meshru(&central, &name).await.unwrap();
            p.connect().await?;
            p.discover_services().await?;

            Ok::<Meshtastic, btleplug::Error>(Meshtastic {
                name: name,
                peripheral: p,
            })
        }
    }
}

async fn connect_meshru(central: &Adapter, name: &String) -> Option<Peripheral> {
    for p in central.peripherals().await.unwrap() {
        if p.properties()
            .await
            .unwrap()
            .unwrap()
            .local_name
            .iter()
            .any(|n| n.contains(&*name))
        {
            return Some(p);
        }
   }
   None
}
