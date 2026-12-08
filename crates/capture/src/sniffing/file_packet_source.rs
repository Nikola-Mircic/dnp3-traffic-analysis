use crate::domain::traits::packet_source::PacketSource;
use crate::error::CaptureError;
use pcap::{Capture, Linktype, Offline};
use std::path::Path;

pub struct FilePacketSource{
    capture: Capture<Offline>,
}

fn create_capture(path: &str) -> Capture<Offline> {
    let mut capture = Capture::from_file(Path::new(path)).unwrap();

    capture.filter("tcp port 20000", true).unwrap();

    capture
}

impl FilePacketSource {
    pub fn new(path: &str) -> FilePacketSource {
        let capture = create_capture(path);

        FilePacketSource {
            capture
        }
    }
}

impl Iterator for FilePacketSource {
    type Item=Option<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        let packet = self.next_packet();

        match packet {
            Ok(packet) => {Some(Option::from(packet.to_vec()))},
            Err(CaptureError::PcapError(pcap::Error::NoMorePackets)) => None,
            Err(err) => {
                println!("{:?}", err);
                None
            }
        }
    }
}

impl PacketSource for FilePacketSource {
    fn next_packet(&mut self) -> Result<&[u8], CaptureError> {
        let packet = self.capture.next_packet();

        match packet {
            Ok(packet) => Ok(packet.data),
            Err(e) => Err(CaptureError::PcapError(e))
        }
    }

    fn get_link_type(&self) -> Linktype {
        self.capture.get_datalink()
    }
}