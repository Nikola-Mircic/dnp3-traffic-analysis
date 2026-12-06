use std::collections::HashMap;
use std::fmt;
use crate::domain::models::dnp3_packet::Dnp3Point;
use crate::domain::models::snapshot::Snapshot;

#[derive(Default, PartialEq)]
pub enum DeviceType {
    #[default]
    Unknown,
    Master,
    Outstation
}

#[derive(Default)]
pub struct Device {
    pub dnp3_address: String,
    pub port: String,
    pub ip_address: String,
    pub mac_address: String,
    pub dev_type: DeviceType,
    pub attributes: HashMap<String, String>,
    pub binary_input_points: Vec<Snapshot<Dnp3Point>>,
    pub analog_input_points: Vec<Snapshot<Dnp3Point>>,
    pub counter_points: Vec<Snapshot<Dnp3Point>>,
    pub frozen_counter_points: Vec<Snapshot<Dnp3Point>>,
    pub binary_output_points: Vec<Snapshot<Dnp3Point>>,
    pub analog_output_points: Vec<Snapshot<Dnp3Point>>,
}

impl Device {
    pub fn new(mac_address:String, ip_address: String, port: String, dnp3_address: String) -> Self{
        Device{
            mac_address,
            ip_address,
            port,
            dnp3_address,
            ..Default::default()
        }
    }

    pub fn set_device_type(&mut self, device_type: DeviceType) {
        self.dev_type = device_type;
    }

    pub fn set_attribute(&mut self, key: String, value: String) {
        self.attributes.insert(key, value);
    }

    pub fn add_binary_input_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.binary_input_points.push(point);
    }

    pub fn add_analog_input_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.analog_input_points.push(point);
    }

    pub fn add_counter_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.counter_points.push(point);
    }

    pub fn add_frozen_counter_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.frozen_counter_points.push(point);
    }

    pub fn add_binary_output_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.binary_output_points.push(point);
    }

    pub fn add_analog_output_point(&mut self, point: Snapshot<Dnp3Point>) {
        self.analog_output_points.push(point);
    }
}

impl fmt::Display for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut address = self.mac_address.clone();

        if address.is_empty() && !self.ip_address.is_empty() && !self.port.is_empty() {
            address = format!("{}:{}", self.ip_address, self.port);
        }

        if address.is_empty() {
            address = self.dnp3_address.clone();
        } else {
            address = format!("{}/{}", address, self.dnp3_address);
        }

        writeln!(f, "Device: {}", address)?;

        if !self.attributes.is_empty() {
            writeln!(f)?;
            let mut attrs: Vec<_> = self.attributes.iter().collect();
            attrs.sort_by_key(|(k, _)| k.as_str());
            for (key, val) in attrs {
                writeln!(f, "- {key}: {val}")?;
            }
        }

        let groups: [(&str, &Vec<Snapshot<Dnp3Point>>); 6] = [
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
                writeln!(f, "- {}: {}", point.value.index, point.value.value)?;
            }
        }

        Ok(())
    }
}