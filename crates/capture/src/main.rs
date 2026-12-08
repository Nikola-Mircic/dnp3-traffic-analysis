use crate::domain::models::dnp3_packet::Dnp3Frame;
use crate::error::CaptureError;
use crate::sniffing::console_processor::ConsoleProcessor;
use crate::sniffing::live_packet_source::LivePacketSource;
use crate::sniffing::packet_adapter::PcapPacketAdapter;
use domain::traits::packet_adapter::PacketAdapter;
use domain::traits::packet_processor::PacketProcessor;
use domain::traits::packet_source::PacketSource;
use etherparse::{LinkSlice, NetSlice, SlicedPacket, TransportSlice};
use pcap::{Device, Linktype};
use std::{env, thread};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use crate::cli::ctx::Ctx;
use crate::state_monitoring::device_manager::DeviceManager;
use crate::state_monitoring::state_builder::StateBuilder;

mod domain;
mod sniffing;
pub mod error;
mod util;
mod state_monitoring;
mod cli;

fn fmt_mac(m: &[u8]) -> String {
    format!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        m[0], m[1], m[2], m[3], m[4], m[5]
    )
}

fn select_device() -> Device {
    let devices = Device::list().unwrap();

    println!("Please select a device");

    for index in 0..devices.len() {
        let device = devices.get(index).unwrap();
        println!("{:?}: {:?}",index, device.desc.as_ref().unwrap());
    }

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    let mut selected = input.trim().parse::<usize>().unwrap_or(0);

    if selected >= devices.len() {
        selected = 0;
    }

    devices.get(selected).unwrap().clone()
}

fn process_packets(source: &mut dyn PacketSource, state_builder: &mut StateBuilder, running: &Arc<AtomicBool>) {
    let adapter = PcapPacketAdapter{};
    let linktype = source.get_link_type();

    for packet_data in source {
        let Some(packet) = packet_data else {
            if !running.load(Ordering::SeqCst) {
                break;
            }
            continue;
        };

        let data = packet.as_slice();

        let parsed = match linktype {
            Linktype::ETHERNET => SlicedPacket::from_ethernet(data),
            // Loopback: 4-byte address family, then the IP packet.
            Linktype::NULL | Linktype::LOOP => match data.get(4..) {
                Some(ip) => SlicedPacket::from_ip(ip),
                None => return,
            },
            Linktype::RAW => SlicedPacket::from_ip(data),
            other => {
                eprintln!("unsupported link type: {other:?}");
                continue;
            }
        };

        let headers = parsed.unwrap();

        let mut src_mac = String::new();
        let mut dst_mac = String::new();

        // Try to parse MAC addresses
        match headers.link {
            Some(LinkSlice::Ethernet2(eth)) => {
                src_mac = fmt_mac(&eth.source());
                dst_mac = fmt_mac(&eth.destination());
            }
            Some(LinkSlice::LinuxSll(lsll)) => {
                src_mac = fmt_mac(&lsll.sender_address()[..5])
            }
            None => {},
            _ => println!("Unsupported link type!"),
        }


        // Try to parse IP addresses
        let mut src_ip = String::new();
        let mut dst_ip = String::new();
        match headers.net {
            Some(NetSlice::Ipv4(ip)) => {
                src_ip = ip.header().source_addr().to_string();
                dst_ip = ip.header().destination_addr().to_string();
            },
            Some(NetSlice::Ipv6(ip)) => {
                src_ip = ip.header().source_addr().to_string();
                dst_ip = ip.header().destination_addr().to_string();
            },
            _ => println!("Unsupported net layer [ARP]"),
        }

        // Try to parse ports and payload from transport layer
        let mut src_port = String::new();
        let mut dst_port = String::new();
        let mut payload:&[u8] = &[];

        match &headers.transport {
            Some(TransportSlice::Tcp(tcp)) => {
                src_port = tcp.source_port().to_string();
                dst_port = tcp.destination_port().to_string();
                payload = tcp.payload();
            }
            Some(TransportSlice::Udp(udp)) => {
                src_port = udp.source_port().to_string();
                dst_port = udp.destination_port().to_string();
                payload = udp.payload();
            }
            _ => {}
        }

        // Parse DNP3 frame from payload
        let mut dnp3_frame = Dnp3Frame::default();

        if !payload.is_empty() {
            let addapted = adapter.adapt(payload);
            match addapted {
                Ok(frame) => {
                    // for processor in processors.iter_mut() {
                    //     processor.process_packet(&frame);
                    // }
                    state_builder.select_sender(src_mac, src_ip, src_port, frame.data_link.source.to_string());
                    state_builder.select_receiver(dst_mac, dst_ip, dst_port, frame.data_link.destination.to_string());

                    state_builder.process_packet(&frame);
                }
                Err(CaptureError::NotDNP3Packet) => continue,
                Err(e) => {println!("Error: {:?}", e);},
            }
        }
    }
}

fn main() {
    unsafe { env::set_var("RUST_BACKTRACE", "1"); }

    let running = Arc::new(AtomicBool::new(true));
    {
        let running = running.clone();
        ctrlc::set_handler(move || {
            running.store(false, Ordering::SeqCst);
        })
            .expect("failed to set Ctrl+C handler");
    }

    let device = select_device();
    let name = device.desc.clone().unwrap();

    println!("Using device: {:?}", name);

    let mut source = LivePacketSource::from_dev(&device);

    source.use_savefile("dump.pcap");
    // let mut source = FilePacketSource::new("dump.pcap");

    let manager = Arc::new(Mutex::new(DeviceManager::new()));

    let capture = {
        let manager = manager.clone();
        let running = running.clone();
        thread::spawn(move || {
            let mut state_builder = StateBuilder::new(manager);
            process_packets(&mut source, &mut state_builder, &running);
        })
    };

    Ctx::new(manager).repl();
    running.store(false, Ordering::SeqCst);
    let _ = capture.join();
}
