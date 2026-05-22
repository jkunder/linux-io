// CLI args, logging uising tracing, async runtime, top-level loop
mod afpacket;
mod config;
mod packet;
mod stats;

use afpacket::AfPacketInterface;
use clap::Parser;
use config::Cli;
use packet::parse_packet;
use stats::ProtocolStats;

#[tokio::main]
async fn main() -> Result<(), String>{
    // read cli args for interface name : example linux-io --interface app-veth using clap crate
    let cli = Cli::parse();
    let interface_name = cli.interface;
    let verbosity = cli.verbosity;
    let stats = ProtocolStats::new();
    let _ = tracing_subscriber::fmt()
        .with_max_level(verbosity.into())
        .try_init()
        .map_err(|e| format!("Failed to initialize logging: {}", e))?;
    let interface = AfPacketInterface::new(interface_name)?;
    interface.bind()?;
    loop {
        let packet = interface.receive()?;
        // tracing log the packet in DEBUG level
        tracing::debug!("Received packet: {:?}", packet);

        let parsed_packet = parse_packet(&packet)?;
        tracing::debug!("Parsed packet: {:?}", parsed_packet);
    }
    Ok(())
}
