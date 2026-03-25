use std::error::Error;

mod connect;

use crate::connect::*;


#[tokio::main]
async fn main() -> Result<(),Box<dyn Error>>{

    let m = Meshtastic::new("fiho".to_string()).await.map_err(|err|
        println!("ERROR: Could not connect to device: {err}")
    ).unwrap();
    let _ = m.start_service().await.map_err(|err|
        println!("ERROR: Could not start servie: {err}")
    );
    //println!("{:?}", m);
    Ok(())
}
