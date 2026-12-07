use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(multicall = true)]
pub struct Line {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// List all known devices, without their points
    Devices,
    /// Select a device by its index (see `devices`), replacing any current selection
    Select { idx: usize },
    /// Clear the device selection
    Unselect,
    /// Show collected state
    #[command(subcommand)]
    Show(ShowCmd),
    Exit,
}

#[derive(Subcommand, Debug)]
pub enum ShowCmd {
    /// Latest value of every point, for the selected device or all devices
    State,
    /// Every recorded value of one point of the selected device
    History { kind: PointKind, index: u32 },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum PointKind {
    BinaryInput,
    AnalogInput,
    Counter,
    FrozenCounter,
    BinaryOutput,
    AnalogOutput,
}