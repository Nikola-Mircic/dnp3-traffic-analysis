use std::collections::HashMap;
use std::fmt;
use std::fmt::Formatter;
use crate::domain::models::dnp3_packet::Dnp3Point;

#[derive(Default)]
pub struct Device {
    address: String,
    attributes: HashMap<String, String>,
    binary_input_points: Vec<Dnp3Point>,
    analog_input_points: Vec<Dnp3Point>,
    counter_points: Vec<Dnp3Point>,
    frozen_counter_points: Vec<Dnp3Point>,
    binary_output_points: Vec<Dnp3Point>,
    analog_output_points: Vec<Dnp3Point>,
}

impl Device {
    pub fn new(address: String) -> Self{
        Device{
            address,
            ..Default::default()
        }
    }

    pub fn set_address(&mut self, address: String) {
        self.address = address;
    }

    pub fn set_attribute(&mut self, key: String, value: String) {
        self.attributes.insert(key, value);
    }

    pub fn add_binary_input_point(&mut self, point: Dnp3Point) {
        self.binary_input_points.push(point);
    }

    pub fn add_analog_input_point(&mut self, point: Dnp3Point) {
        self.analog_input_points.push(point);
    }

    pub fn add_counter_point(&mut self, point: Dnp3Point) {
        self.counter_points.push(point);
    }

    pub fn add_frozen_counter_point(&mut self, point: Dnp3Point) {
        self.frozen_counter_points.push(point);
    }

    pub fn add_binary_output_point(&mut self, point: Dnp3Point) {
        self.binary_output_points.push(point);
    }

    pub fn add_analog_output_point(&mut self, point: Dnp3Point) {
        self.analog_output_points.push(point);
    }
}

impl fmt::Display for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Device: {}", self.address)?;

        if !self.attributes.is_empty() {
            writeln!(f)?;
            let mut attrs: Vec<_> = self.attributes.iter().collect();
            attrs.sort_by_key(|(k, _)| k.as_str());
            for (key, val) in attrs {
                writeln!(f, "- {key}: {val}")?;
            }
        }

        let groups: [(&str, &Vec<Dnp3Point>); 6] = [
            ("Binary Inputs", &self.binary_input_points),
            ("Analog Inputs", &self.analog_input_points),
            ("Counters", &self.counter_points),
            ("Frozen Counters", &self.frozen_counter_points),
            ("Binary Outputs", &self.binary_output_points),
            ("Analog Outputs", &self.analog_output_points),
        ];

        for (name, points) in groups {
            if points.is_empty() {
                continue;
            }
            writeln!(f)?;
            writeln!(f, "{name}")?;
            writeln!(f)?;
            for point in points {
                writeln!(f, "- {}: {}", point.index, point.value)?;
            }
        }

        Ok(())
    }
}