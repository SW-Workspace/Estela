/// Dynamic uniform offsets must respect the largest common alignment.
pub const UNIFORM_STRIDE: u64 = 256;
pub const MAX_QUADS: u64 = 8;
pub const QUAD_UNIFORM_BYTES: u64 = 80;
pub const BACKGROUND_UNIFORM_BYTES: u64 = 64;
/// Texture copies require rows aligned to this many bytes.
pub const COPY_ROW_ALIGNMENT: u32 = 256;
pub const CHANNELS: u32 = 4;
pub const MAX_CANVAS_EDGE: u32 = 8192;
