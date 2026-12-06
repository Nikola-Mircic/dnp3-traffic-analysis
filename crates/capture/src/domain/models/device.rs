use std::collections::HashMap;
use std::fmt;
use crate::domain::models::dnp3_packet::Dnp3Point;
use crate::domain::models::snapshot::Snapshot;

pub type PointHistory = HashMap<u32, Vec<Snapshot<Dnp3Point>>>;

/// Add a snapshot to the history of the point it belongs to
pub fn push_snapshot(history: &mut PointHistory, snapshot: Snapshot<Dnp3Point>) {
    let samples = history.entry(snapshot.value.index).or_default();

    let pos = samples.partition_point(|s| s.timestamp <= snapshot.timestamp);
    samples.insert(pos, snapshot);
}

#[derive(Default, PartialEq, Debug)]
pub enum DeviceType {
    #[default]
    Unknown,
    Master,
    Outstation
}

#[derive(Default, Debug)]
pub struct Device {
    pub dnp3_address: String,
    pub port: String,
    pub ip_address: String,
    pub mac_address: String,
    pub dev_type: DeviceType,
    pub attributes: HashMap<String, String>,
    pub binary_input_points: PointHistory,
    pub analog_input_points: PointHistory,
    pub counter_points: PointHistory,
    pub frozen_counter_points: PointHistory,
    pub binary_output_points: PointHistory,
    pub analog_output_points: PointHistory,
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
        push_snapshot(&mut self.binary_input_points, point);
    }

    pub fn add_analog_input_point(&mut self, point: Snapshot<Dnp3Point>) {
        push_snapshot(&mut self.analog_input_points, point);
    }

    pub fn add_counter_point(&mut self, point: Snapshot<Dnp3Point>) {
        push_snapshot(&mut self.counter_points, point);
    }

    pub fn add_frozen_counter_point(&mut self, point: Snapshot<Dnp3Point>) {
        push_snapshot(&mut self.frozen_counter_points, point);
    }

    pub fn add_binary_output_point(&mut self, point: Snapshot<Dnp3Point>) {
        push_snapshot(&mut self.binary_output_points, point);
    }

    pub fn add_analog_output_point(&mut self, point: Snapshot<Dnp3Point>) {
        push_snapshot(&mut self.analog_output_points, point);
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

        let groups: [(&str, &PointHistory); 6] = [
            ("Binary Inputs", &self.binary_input_points),
            ("Analog Inputs", &self.analog_input_points),
            ("Counters", &self.counter_points),
            ("Frozen Counters", &self.frozen_counter_points),
            ("Binary Outputs", &self.binary_output_points),
            ("Analog Outputs", &self.analog_output_points),
        ];

        for (name, history) in groups {
            if history.is_empty() {
                continue;
            }
            writeln!(f)?;
            writeln!(f, "{name}")?;
            writeln!(f)?;
            // HashMap order is arbitrary, so sort by point index for display.
            let mut indices: Vec<u32> = history.keys().copied().collect();
            indices.sort_unstable();
            // Show the latest value of every point that has been seen.
            for index in indices {
                if let Some(latest) = history[&index].last() {
                    writeln!(f, "- {}: {}", index, latest.value.value)?;
                }
            }
        }

        Ok(())
    }
}
