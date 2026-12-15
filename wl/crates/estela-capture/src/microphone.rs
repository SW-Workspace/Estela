use std::time::Instant;

pub const SAMPLE_RATE: u32 = 48_000;
pub const SAMPLE_BYTES: usize = 2;
pub const MICROPHONE_CHANNELS: u16 = 1;
pub const SYSTEM_CHANNELS: u16 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Input {
    #[default]
    Muted,
    Default,
    Device(String),
}

/// Interleaved signed 16-bit PCM captured at [`SAMPLE_RATE`].
pub struct Packet {
    pub start: Instant,
    pub pcm: Vec<u8>,
}
