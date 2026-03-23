use std::error::Error;

mod connect;

use crate::connect::*;


#[tokio::main]
async fn main() -> Result<(),Box<dyn Error>>{

    let m = Meshtastic::new("fiho".to_string()).await?;
    println!("{:?}", m);
    Ok(())
}
