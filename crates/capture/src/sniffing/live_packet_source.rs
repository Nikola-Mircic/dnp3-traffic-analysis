use crate::domain::traits::packet_source::PacketSource;
use crate::error::CaptureError;
use pcap::{Active, Capture, Device, Linktype, Savefile};

pub struct LivePacketSource {
    capture: Capture<Active>,
    safefile: Option<Savefile>,
}

fn create_capture(device: Device) -> Capture<Active> {
    let mut capture = Capture::from_device(device).unwrap()
                                        .promisc(true)
                                        .immediate_mode(true)
                                        .timeout(50)
                                        .open().unwrap();

    capture.filter("tcp port 20000", true).unwrap();
    capture
}

impl LivePacketSource {
    pub fn default() -> Self{
        let device = Device::lookup().unwrap().unwrap();
        let capture = create_capture(device);

        LivePacketSource{
            capture,
            safefile: None,
        }
    }

    pub fn from_dev(device: &Device) -> Self {
        let capture = create_capture(device.clone());

        LivePacketSource{
            capture,
            safefile: None,
        }
    }

    pub fn use_savefile(&mut self, path: &str) {
        self.safefile = Some(self.capture.savefile(path).unwrap())
    }
}

impl PacketSource for LivePacketSource {
    fn next_packet(&mut self) -> Result<&[u8], CaptureError> {
        let packet = self.capture.next_packet();

        match packet {
            Ok(packet) => {
                if self.safefile.is_some() {
                    self.safefile.as_mut().unwrap().write(&packet);
                }
                Ok(packet.data)
            },
            Err(e) => Err(CaptureError::PcapError(e))
        }
    }

    fn get_link_type(&self) -> Linktype {
        self.capture.get_datalink()
    }
}

impl Iterator for LivePacketSource {
    type Item = Vec<u8>;
    
    fn next(&mut self) -> Option<Self::Item> {
        let mut packet = self.next_packet();

        while packet.is_err() {
            packet = self.next_packet();
        }

        Some(packet.unwrap().to_vec())
    }
}
