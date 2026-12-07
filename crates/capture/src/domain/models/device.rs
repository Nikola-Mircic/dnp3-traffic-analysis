use std::collections::HashMap;
use std::fmt;
use crate::domain::models::dnp3_packet::Dnp3Point;
use crate::domain::models::snapshot::Snapshot;

/// Snapshots of every point of one type, keyed by point index, oldest first.
pub type PointHistory = HashMap<u32, Vec<Snapshot<Dnp3Point>>>;

/// Add a snapshot to its point's history, keeping the history sorted by time.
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
    Outstation,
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
    pub fn new(mac_address: String, ip_address: String, port: String, dnp3_address: String) -> Self {
        Device { mac_address, ip_address, port, dnp3_address, ..Default::default() }
    }

    pub fn set_attribute(&mut self, key: String, value: String) {
        self.attributes.insert(key, value);
    }

    /// Display adapter for address, type and attributes (no points).
    pub fn info(&self) -> DeviceInfo<'_> {
        DeviceInfo(self)
    }

    fn write_info(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
        writeln!(f, "Type: {:?}", self.dev_type)?;

        if !self.attributes.is_empty() {
            writeln!(f)?;
            let mut attrs: Vec<_> = self.attributes.iter().collect();
            attrs.sort_by_key(|(k, _)| k.as_str());
            for (key, val) in attrs {
                writeln!(f, "- {key}: {val}")?;
            }
        }

        Ok(())
    }

    /// Latest value of every point, ordered by index.
    fn write_points(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
            writeln!(f, "\n{name}\n")?;
            let mut points: Vec<_> = history.iter().collect();
            points.sort_by_key(|(index, _)| **index);
            for (index, samples) in points {
                if let Some(latest) = samples.last() {
                    if latest.value.flags.is_some() {
                        writeln!(f, "- {}: {} {:?}", index, latest.value.value, latest.value.flags.as_ref().unwrap().active())?;
                    } else {
                        writeln!(f, "- {}: {}", index, latest.value.value)?;
                    }

                }
            }
        }

        Ok(())
    }
}

/// Display adapter for a device without its points.
pub struct DeviceInfo<'a>(&'a Device);

impl fmt::Display for DeviceInfo<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_info(f)
    }
}

impl fmt::Display for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_info(f)?;
        self.write_points(f)
    }
}