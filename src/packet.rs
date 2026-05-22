// parse Ethernet/Ipv4/ICMP packets using pnet

use pnet::packet::{
    ethernet::EthernetPacket,
    ipv4::Ipv4Packet,
    icmp::IcmpPacket,
    udp::UdpPacket,
    tcp::TcpPacket,
    arp::ArpPacket,
};

pub fn parse_packet(packet: &[u8]) -> Result<Packet, String> {
    let ethernet_packet = EthernetPacket::new(packet)?;
    if ethernet_packet.get_ethertype() == EtherType::Ipv4 {
        let ipv4_packet = Ipv4Packet::new(packet)?;
        match ipv4_packet.get_protocol() {
            Protocol::Icmp => { 
                let icmp_packet = IcmpPacket::new(packet)?;
                tracing::debug!("ICMP packet: {:?}", icmp_packet);
                return Ok(format("ICMP Packet"));
            }
            Protocol::Udp => { 
                let udp_packet = UdpPacket::new(packet)?;
                tracing::debug!("UDP packet: {:?}", udp_packet);
                return Ok(format("UDP Packet"));
            }
            Protocol::Tcp => { 
                let tcp_packet = TcpPacket::new(packet)?;
                tracing::debug!("TCP packet: {:?}", tcp_packet);
                return Ok(format("TCP Packet"));
            }
            Protocol::Arp => { 
                let arp_packet = ArpPacket::new(packet)?;
                tracing::debug!("ARP packet: {:?}", arp_packet);
                return Ok(format("ARP Packet"));
            }
            _ => {
                tracing::debug!("Unknown protocol: {:?}", ipv4_packet.get_protocol());
                return Ok(format("Unknown Protocol"));
            }
        }
    }
    Err(format!("Unknown packet type: {:?}", ethernet_packet.get_ethertype()))
}