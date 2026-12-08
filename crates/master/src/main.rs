mod master;
mod soe_handler;
mod cli;

use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use channel::client::ClientChannel;
use channel::dnp3::app::attr::{AllAttributes, AttrSet};
use channel::dnp3::app::control::{CommandStatus, ControlCode, Group12Var1, OpType};
use channel::dnp3::link::EndpointAddress;
use channel::dnp3::master::{Classes, CommandBuilder, CommandMode, CommandSupport, EventClasses, MasterChannelConfig, ReadRequest};

use master::{association_config, NoopAssociationHandler, NoopAssociationInformation};
use soe_handler::SoeHandler;
use crate::cli::ctx::Ctx;
use crate::cli::logger::Logger;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    println!("Please select master addres:");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    let address = input.trim().parse::<u16>().unwrap_or(2);

    let host = std::env::var("OUTSTATION_HOST").unwrap_or_else(|_| "192.168.1.11".into());
    let port: u16 = std::env::var("OUTSTATION_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(20000);

    let mut client = ClientChannel::new(
        &host,
        port,
        MasterChannelConfig::new(EndpointAddress::try_new(address)?),
    );

    let association = client
        .add_master(
            EndpointAddress::try_new(1)?,
            association_config(),
            SoeHandler::boxed(),
            Box::new(NoopAssociationHandler),
            Box::new(NoopAssociationInformation),
        )
        .await?;

    client.enable().await?;
    println!("Initialization complete");

    let log_path = std::env::var("LOG_FILE").unwrap_or_else(|_| "master.log".into());
    let mut ctx = Ctx::new(association, Logger::open(&log_path)?);
    println!("Initialization complete. Polling data.");

    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Some(line) = lines.next_line().await? {
        if !ctx.exec_line(&line).await {
            break;
        }
    }
    println!("Exiting...");
    Ok(())
}