use pcap::Linktype;
use crate::error::CaptureError;

pub trait PacketSource: Iterator<Item = Option<Vec<u8>>> {
    fn next_packet(&mut self) -> Result<&[u8], CaptureError>;

    fn get_link_type(&self) -> Linktype;
}
