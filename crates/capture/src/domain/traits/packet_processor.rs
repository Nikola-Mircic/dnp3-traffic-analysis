use crate::domain::models::dnp3_packet::Dnp3Frame;

pub trait PacketProcessor {
    fn process_packet(&mut self, pkt: &Dnp3Frame) -> ();
}