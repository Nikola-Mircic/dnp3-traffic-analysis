use chrono::{DateTime, Utc};
use crate::domain::enums::FunctionCode;
use crate::domain::models::device::{Device, DeviceType};
use crate::domain::models::dnp3_packet::{Dnp3Frame, Dnp3Object, Dnp3Point, OpType, PointValue};
use crate::domain::models::snapshot::Snapshot;
use crate::domain::traits::packet_processor::PacketProcessor;
use crate::state_monitoring::device_manager::DeviceManager;

pub struct StateBuilder<'a> {
    manager: &'a mut DeviceManager,
    sender: i32,
    receiver: i32
}

impl<'a> StateBuilder<'a> {
    pub fn new(manager: &'a mut DeviceManager) -> StateBuilder<'a> {
        StateBuilder { manager, sender: -1, receiver: -1 }
    }

    pub fn select_sender(&mut self, sender: i32) {
        self.sender = sender;
    }

    pub fn select_receiver(&mut self, receiver: i32) {
        self.receiver = receiver;
    }
}

impl PacketProcessor for StateBuilder<'_> {
    fn process_packet(&mut self, frame: &Dnp3Frame) -> () {

        match frame.data_link.control.primary {
            true => {
                self.manager.set_type(self.sender as u32, DeviceType::Master);
                self.manager.set_type(self.receiver as u32, DeviceType::Outstation);
            }
            false => {
                self.manager.set_type(self.sender as u32, DeviceType::Outstation);
                self.manager.set_type(self.receiver as u32, DeviceType::Master);
            }
        }

        let timestamp = frame.captured_at;

        if frame.application.is_none() {
            return;
        }

        match frame.application.as_ref().unwrap().function_code {
            // Outstation -> master: the sender's point values.
            FunctionCode::Response | FunctionCode::UnsolicitedResponse => {
                let device = self.manager.get_device_mut(self.sender);
                for object in frame.objects.as_ref().unwrap() {
                    record_object(device, object, timestamp);
                }
            }

            // Master -> outstation: remember the last commanded value.
            // Select is skipped: it only arms the point, Operate executes it.
            FunctionCode::Operate | FunctionCode::DirectOperate | FunctionCode::DirectOperateNr => {
                let device = self.manager.get_device_mut(self.receiver);
                for object in frame.objects.as_ref().unwrap() {
                    record_command(device, object, timestamp);
                }
            }

            FunctionCode::ColdRestart => {
                self.manager.get_device_mut(self.receiver).set_attribute("last_restart".into(), "cold".into());
            }
            FunctionCode::WarmRestart => {
                self.manager.get_device_mut(self.receiver).set_attribute("last_restart".into(), "warm".into());
            }
            FunctionCode::EnableUnsolicited => {
                self.manager.get_device_mut(self.receiver).set_attribute("unsolicited".into(), "enabled".into());
            }
            FunctionCode::DisableUnsolicited => {
                self.manager.get_device_mut(self.receiver).set_attribute("unsolicited".into(), "disabled".into());
            }

            // Nothing to learn about device state from these
            FunctionCode::Confirm
            | FunctionCode::Read
            | FunctionCode::Write
            | FunctionCode::Select
            | FunctionCode::Freeze
            | FunctionCode::FreezeNr
            | FunctionCode::FreezeClear
            | FunctionCode::FreezeClearNr
            | FunctionCode::AssignClass
            | FunctionCode::Undefined(_) => {}
        }
    }
}

// Store the points of a response object on the device that sent it.
fn record_object(device: &mut Device, object: &Dnp3Object, seen: DateTime<Utc>) {
    // Group 0: device attributes.
    if object.group == 0 {
        // 254 = "all attributes" request, 255 = list of attribute variations
        if matches!(object.variation, 254 | 255) {
            return;
        }
        for point in object.points.iter().filter(|p| p.value != PointValue::None) {
            device.set_attribute(attribute_name(object.variation), point.value.to_string());
        }
        return;
    }

    let Some(list) = points_for_group(device, object.group) else {
        return;
    };

    // Points with PointValue::None come from header-only objects (e.g. a
    // ranged "any variation" request) and carry no data.
    for point in object.points.iter().filter(|p| p.value != PointValue::None) {
        update(list, point, seen);
    }
}

// Record commanded values from Operate / Direct Operate requests.
// These are what the master asked for, not confirmed outstation state.
fn record_command(device: &mut Device, object: &Dnp3Object, seen: DateTime<Utc>) {
    match object.group {
        // CROB: only latch on/off imply a steady state; pulses do not.
        12 => {
            for point in &object.points {
                let PointValue::Crob(crob) = &point.value else { continue };
                // Low nibble of the control code is the operation type.
                let state = match OpType::from(crob.code & 0x0F) {
                    OpType::LatchOn => true,
                    OpType::LatchOff => false,
                    _ => continue,
                };
                let commanded = Dnp3Point {
                    index: point.index,
                    value: PointValue::Bool(state),
                    ..Dnp3Point::default()
                };
                update(&mut device.binary_output_points, &commanded, seen);
            }
        }
        // Analog output setpoint.
        41 => {
            for point in object.points.iter().filter(|p| p.value != PointValue::None) {
                update(&mut device.analog_output_points, point, seen);
            }
        }
        _ => {}
    }
}

fn points_for_group(device: &mut Device, group: u8) -> Option<&mut Vec<Snapshot<Dnp3Point>>> {
    match group {
        1..=4 => Some(&mut device.binary_input_points),   // binary / double-bit, static + events
        10 | 11 => Some(&mut device.binary_output_points), // binary output status + events
        20 | 22 => Some(&mut device.counter_points),       // counter static + events
        21 | 23 => Some(&mut device.frozen_counter_points), // frozen counter static + events
        30 | 32 => Some(&mut device.analog_input_points),  // analog input static + events
        40 => Some(&mut device.analog_output_points),      // analog output status
        // 12/13/41 are command echoes/events, 34 is deadband config, 50-52 are time objects.
        _ => None,
    }
}

// Replace the point or insert it.
fn update(points: &mut Vec<Snapshot<Dnp3Point>>, point: &Dnp3Point, seen: DateTime<Utc>) {
    let snapshot = Snapshot { value: point.clone(), timestamp: seen };
    match points.binary_search_by_key(&point.index, |s| s.value.index) {
        Ok(i) => points[i] = snapshot,
        Err(i) => points.insert(i, snapshot),
    }
}

fn attribute_name(variation: u8) -> String {
    match variation {
        247 => "user_device_name".to_string(),
        248 => "serial_number".to_string(),
        250 => "software_version".to_string(),
        252 => "manufacturer".to_string(),
        _ => format!("g0v{variation}"),
    }
}