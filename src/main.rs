
mod connect;

use crate::connect::*;


#[tokio::main]
async fn main() -> Result<(), ()>{

    let m = Meshtastic::new("fiho".to_string())
        .await
        .map_err(|err|
                 println!("ERROR: Could not connect device: {err}"))?;
    m.start_service()
        .await
        .map_err(|err|
                 println!("ERROR: Could not start service: {err}"))?;
    m.stop_service()
     .await
     .map_err(|err|
              println!("ERROR: Could not stop service: {err}"))?;

    Ok(())
}
