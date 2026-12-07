use crate::domain::enums::FunctionCode;
use crate::domain::models::device::{Device, DeviceType};
use crate::domain::models::dnp3_packet::Dnp3Frame;

#[derive(Debug)]
pub struct DeviceManager {
    devices: Vec<Device>
}

impl DeviceManager {
    pub fn new() -> DeviceManager {
        DeviceManager { devices: Vec::new() }
    }

    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    fn find_by_address(&self, mac: &String, ip: &String, port: &String, dnp3_address: &String) -> i32 {
        for device in self.devices.iter().enumerate() {
            if device.1.mac_address != *mac {
                continue;
            }
            if device.1.ip_address != *ip {
                continue;
            }
            if device.1.port != *port {
                continue;
            }
            if device.1.dnp3_address != *dnp3_address {
                continue;
            }

            return device.0 as i32;
        }

        return -1;
    }

    pub fn get_device_mut(&mut self, idx: i32) -> &mut Device {
        &mut self.devices[idx as usize]
    }

    pub fn get_device(&mut self, mac: String, ip: String, port: String, dnp3_address: String) -> u32 {
        let idx = self.find_by_address(&mac, &ip, &port, &dnp3_address);
        if idx < 0 {
            self.devices.push(Device::new(mac, ip, port, dnp3_address));
            return (self.devices.len() - 1) as u32; // was len(): off by one
        }
        idx as u32
    }

    pub fn get_device_by_idx(&self, idx: u32) -> &Device {
        self.devices.get(idx as usize).unwrap()
    }

    pub fn set_type(&mut self, idx: u32, device_type: DeviceType) {
        self.devices[idx as usize].dev_type = device_type;
    }
}