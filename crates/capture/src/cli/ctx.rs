use std::io::{self, BufRead};
use std::sync::{Arc, Mutex};

use clap::Parser;

use crate::cli::cmd::{Cmd, Line, PointKind, ShowCmd};
use crate::domain::models::device::{Device, PointHistory};
use crate::state_monitoring::device_manager::DeviceManager;

pub struct Ctx {
    manager: Arc<Mutex<DeviceManager>>,
    selected: Option<usize>,
}

impl Ctx {
    pub fn new(manager: Arc<Mutex<DeviceManager>>) -> Self {
        Self { manager, selected: None }
    }

    /// Read commands from stdin until `exit` or EOF.
    pub fn repl(&mut self) {
        let stdin = io::stdin();
        loop {
            let mut line = String::new();
            if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 || !self.exec_line(&line) {
                break;
            }
        }
    }

    /// Returns false when the REPL should exit.
    pub fn exec_line(&mut self, line: &str) -> bool {
        let args: Vec<&str> = line.split_whitespace().collect();
        if args.is_empty() {
            return true;
        }
        let cmd = match Line::try_parse_from(args) {
            Ok(l) => l.cmd,
            Err(e) => {
                let _ = e.print(); // clap prints usage / help
                return true;
            }
        };

        match cmd {
            Cmd::Exit => return false,
            Cmd::Devices => self.devices(),
            Cmd::Select { idx } => self.select(idx),
            Cmd::Unselect => {
                self.selected = None;
                println!("no device selected");
            }
            Cmd::Show(ShowCmd::State) => self.show_state(),
            Cmd::Show(ShowCmd::History { kind, index }) => self.show_history(kind, index),
        }
        true
    }

    fn devices(&self) {
        let manager = self.manager.lock().unwrap();
        if manager.devices().is_empty() {
            println!("no devices captured yet");
        }
        for (idx, device) in manager.devices().iter().enumerate() {
            let marker = if self.selected == Some(idx) { " (selected)" } else { "" };
            println!("[{idx}]{marker}\n{}", device.info());
        }
    }

    fn select(&mut self, idx: usize) {
        let count = self.manager.lock().unwrap().devices().len();
        if idx < count {
            self.selected = Some(idx);
            println!("selected device {idx}");
        } else {
            println!("no device with index {idx} ({count} known)");
        }
    }

    fn show_state(&self) {
        let manager = self.manager.lock().unwrap();
        match self.selected {
            Some(idx) => println!("{}", manager.devices()[idx]),
            None => {
                for (idx, device) in manager.devices().iter().enumerate() {
                    println!("[{idx}]\n{device}");
                }
            }
        }
    }

    fn show_history(&self, kind: PointKind, index: u32) {
        let Some(idx) = self.selected else {
            println!("no device selected, pick one with `select <idx>`:");
            self.devices();
            return;
        };

        let manager = self.manager.lock().unwrap();
        match history_of(&manager.devices()[idx], kind).get(&index) {
            Some(samples) => {
                for s in samples {
                    print!(
                        "{}  {}",
                        s.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"),
                        s.value.value,
                    );
                    if s.value.flags.is_some() {
                        println!(
                            " {:?}",
                            s.value.flags.as_ref().unwrap().active()
                        )
                    } else {
                        println!()
                    }
                }
            }
            None => println!("no {kind:?} entries for index {index}"),
        }
    }
}

fn history_of(device: &Device, kind: PointKind) -> &PointHistory {
    match kind {
        PointKind::BinaryInput => &device.binary_input_points,
        PointKind::AnalogInput => &device.analog_input_points,
        PointKind::Counter => &device.counter_points,
        PointKind::FrozenCounter => &device.frozen_counter_points,
        PointKind::BinaryOutput => &device.binary_output_points,
        PointKind::AnalogOutput => &device.analog_output_points,
    }
}
