use crate::sniffing::buffer_reader::BufferReader;

pub trait LayersParser {
    fn parse_layer(data: &[u8]) -> String;
}