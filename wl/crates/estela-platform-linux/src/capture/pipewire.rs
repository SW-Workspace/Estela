use std::{
    os::fd::{OwnedFd, RawFd},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::SyncSender,
        Arc,
    },
    time::{Duration, Instant},
};

use pipewire::{
    self as pw,
    properties::properties,
    spa::{
        self,
        param::{
            format::{FormatProperties, MediaSubtype, MediaType},
            video::{VideoFormat, VideoInfoRaw},
            ParamType,
        },
        pod::{ChoiceValue, Pod, Property, Value},
        utils::{Choice, ChoiceEnum, ChoiceFlags, Direction, SpaTypes},
    },
};

use estela_capture::{
    session::{Frame, Pointer},
    Error, Result,
};

const DEFAULT_CURSOR_EDGE: i32 = 64;
const MIN_CURSOR_EDGE: i32 = 1;
const MAX_CURSOR_EDGE: i32 = 1024;
const CURSOR_BYTES_PER_PIXEL: i32 = 4;
const LINEAR_MODIFIER: u64 = 0;
const DMA_BUF_IOCTL_SYNC: libc::c_ulong = 0x4008_6200;
const DMA_BUF_SYNC_READ: u64 = 1;
const DMA_BUF_SYNC_END: u64 = 4;
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(10);

#[repr(C)]
struct DmaBufSync {
    flags: u64,
}

struct StreamData {
    format: VideoInfoRaw,
    sender: SyncSender<Result<Update>>,
    pointer: Pointer,
    received_frame: Arc<AtomicBool>,
}

pub(super) struct Update {
    pub frame: Option<Frame>,
    pub pointer: Pointer,
}

fn backend(error: impl std::fmt::Display) -> Error {
    Error::Backend(error.to_string())
}

pub(super) fn capture(
    remote: OwnedFd,
    node: u32,
    fps: u32,
    sender: SyncSender<Result<Update>>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    pw::init();
    let main_loop = pw::main_loop::MainLoopRc::new(None).map_err(backend)?;
    let context = pw::context::ContextRc::new(&main_loop, None).map_err(backend)?;
    let core = context.connect_fd_rc(remote, None).map_err(backend)?;
    let stream = pw::stream::StreamBox::new(&core, "Estela", properties! { *pw::keys::MEDIA_TYPE => "Video", *pw::keys::MEDIA_CATEGORY => "Capture", *pw::keys::MEDIA_ROLE => "Screen" }).map_err(backend)?;
    let received_frame = Arc::new(AtomicBool::new(false));
    let data = StreamData {
        format: Default::default(),
        sender,
        pointer: Pointer::default(),
        received_frame: received_frame.clone(),
    };
    let cursor_metadata = cursor_metadata()?;
    let _listener = stream
        .add_local_listener_with_user_data(data)
        .param_changed(move |stream, data, id, parameter| {
            if id != ParamType::Format.as_raw() {
                return;
            }
            let Some(parameter) = parameter else {
                return;
            };
            if let Err(error) = data.format.parse(parameter) {
                let _ = data.sender.try_send(Err(backend(error)));
                return;
            }
            let Some(cursor) = Pod::from_bytes(&cursor_metadata) else {
                let _ = data
                    .sender
                    .try_send(Err(backend("Invalid cursor metadata")));
                return;
            };
            // PipeWire negotiates buffer metadata after fixing the video format.
            if let Err(error) = stream.update_params(&mut [cursor]) {
                let _ = data.sender.try_send(Err(backend(error)));
            }
        })
        .state_changed(|_, data, old, state| {
            if matches!(state, pw::stream::StreamState::Unconnected)
                && matches!(
                    old,
                    pw::stream::StreamState::Paused | pw::stream::StreamState::Streaming
                )
            {
                let _ = data
                    .sender
                    .try_send(Err(backend("Screen capture stream closed")));
            }
            if let pw::stream::StreamState::Error(error) = state {
                let _ = data.sender.try_send(Err(backend(error)));
            }
        })
        .process(process)
        .register()
        .map_err(backend)?;
    let format = spa::pod::object!(
        SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        spa::pod::property!(FormatProperties::MediaType, Id, MediaType::Video),
        spa::pod::property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        spa::pod::property!(
            FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRA,
            VideoFormat::BGRA,
            VideoFormat::BGRx,
            VideoFormat::RGBA,
            VideoFormat::RGBx
        ),
        spa::pod::property!(
            FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            spa::utils::Rectangle {
                width: 1920,
                height: 1080
            },
            spa::utils::Rectangle {
                width: 1,
                height: 1
            },
            spa::utils::Rectangle {
                width: 16384,
                height: 16384
            }
        ),
        spa::pod::property!(
            FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            spa::utils::Fraction { num: fps, denom: 1 },
            spa::utils::Fraction { num: 0, denom: 1 },
            spa::utils::Fraction { num: fps, denom: 1 }
        ),
    );
    let mut linear_format = format.clone();
    linear_format.properties.push(Property::new(
        FormatProperties::VideoModifier.as_raw(),
        Value::Long(LINEAR_MODIFIER as i64),
    ));
    let linear_bytes = serialize(Value::Object(linear_format))?;
    let linear = Pod::from_bytes(&linear_bytes).ok_or_else(|| backend("Invalid linear format"))?;
    let format_bytes = serialize(Value::Object(format))?;
    let format = Pod::from_bytes(&format_bytes).ok_or_else(|| backend("Invalid stream format"))?;
    stream
        .connect(
            Direction::Input,
            Some(node),
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
            &mut [format, linear],
        )
        .map_err(backend)?;
    let started = Instant::now();
    while !stop.load(Ordering::Acquire) {
        if !received_frame.load(Ordering::Acquire) && started.elapsed() >= FIRST_FRAME_TIMEOUT {
            return Err(backend(
                "No compatible screen capture frames arrived from PipeWire",
            ));
        }
        main_loop
            .loop_()
            .iterate(pw::loop_::Timeout::Finite(Duration::from_millis(20)));
    }
    Ok(())
}

fn cursor_metadata() -> Result<Vec<u8>> {
    let cursor = spa::pod::object!(
        SpaTypes::ObjectParamMeta,
        ParamType::Meta,
        spa::pod::Property::new(
            spa::sys::SPA_PARAM_META_type,
            Value::Id(spa::utils::Id(spa::sys::SPA_META_Cursor))
        ),
        // Compositors can advertise different fixed cursor bitmap capacities.
        Property::new(
            spa::sys::SPA_PARAM_META_size,
            Value::Choice(ChoiceValue::Int(Choice(
                ChoiceFlags::empty(),
                ChoiceEnum::Range {
                    default: cursor_metadata_size(DEFAULT_CURSOR_EDGE),
                    min: cursor_metadata_size(MIN_CURSOR_EDGE),
                    max: cursor_metadata_size(MAX_CURSOR_EDGE),
                },
            )))
        ),
    );
    serialize(Value::Object(cursor))
}

fn cursor_metadata_size(edge: i32) -> i32 {
    let headers = size_of::<spa::sys::spa_meta_cursor>() + size_of::<spa::sys::spa_meta_bitmap>();
    headers as i32 + edge * edge * CURSOR_BYTES_PER_PIXEL
}

fn serialize(value: Value) -> Result<Vec<u8>> {
    Ok(
        spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &value)
            .map_err(backend)?
            .0
            .into_inner(),
    )
}

fn process(stream: &pw::stream::Stream, data: &mut StreamData) {
    let Some(mut buffer) = stream.dequeue_buffer() else {
        return;
    };
    let cursor = buffer
        .find_meta::<spa::buffer::meta::MetaCursor>()
        .filter(|cursor| cursor.is_valid())
        .map(|cursor| Pointer {
            x: cursor.position().x,
            y: cursor.position().y,
            available: true,
            ..Default::default()
        });
    if let Some(cursor) = cursor {
        data.pointer = cursor;
    }
    let frame = match decode_frame(&mut buffer, data) {
        Ok(frame) => frame,
        Err(error) => {
            let _ = data.sender.try_send(Err(error));
            return;
        }
    };
    if frame.is_some() {
        data.received_frame.store(true, Ordering::Release);
    }
    if frame.is_some() || cursor.is_some() {
        let _ = data.sender.try_send(Ok(Update {
            frame,
            pointer: data.pointer,
        }));
    }
}

fn decode_frame(buffer: &mut pw::buffer::Buffer<'_>, data: &StreamData) -> Result<Option<Frame>> {
    let Some(plane) = buffer.datas_mut().first_mut() else {
        return Err(backend("Screen capture buffer has no video plane"));
    };
    let size = data.format.size();
    let (width, height) = (size.width, size.height);
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(backend("Screen capture dimensions are invalid"));
    }
    if plane.chunk().size() == 0 {
        return Ok(None);
    }
    let offset = plane.chunk().offset() as usize;
    let stride = plane.chunk().stride();
    if stride < (width * 4) as i32 {
        return Err(backend("Screen capture stride is invalid"));
    }
    let length = (stride as usize)
        .checked_mul(height as usize - 1)
        .and_then(|bytes| bytes.checked_add(width as usize * 4))
        .ok_or_else(|| backend("Screen capture frame is too large"))?;
    if length > plane.chunk().size() as usize {
        return Err(backend(format!(
            "Screen capture frame is incomplete: format {:?}, {}x{}, \
             chunk offset {}, chunk size {}, stride {}, required {}, \
             plane capacity {}, map offset {}, modifier {}",
            plane.type_(),
            width,
            height,
            offset,
            plane.chunk().size(),
            stride,
            length,
            plane.as_raw().maxsize,
            plane.as_raw().mapoffset,
            data.format.modifier(),
        )));
    }
    let rgba = if plane.type_() == spa::buffer::DataType::DmaBuf {
        read_linear_dma_buf(plane, data.format, offset, length, stride as usize)?
    } else {
        let bytes = plane
            .data()
            .ok_or_else(|| backend("Screen capture buffer is not mapped"))?;
        copy_rgba(
            bytes,
            offset,
            stride as usize,
            width,
            height,
            data.format.format(),
        )?
    };
    Ok(Some(Frame {
        width,
        height,
        rgba,
    }))
}

fn read_linear_dma_buf(
    plane: &spa::buffer::Data,
    format: VideoInfoRaw,
    offset: usize,
    length: usize,
    stride: usize,
) -> Result<Vec<u8>> {
    if format.modifier() != LINEAR_MODIFIER {
        return Err(backend(
            "Screen capture requires a supported linear DMA-BUF",
        ));
    }
    let end = offset
        .checked_add(length)
        .ok_or_else(|| backend("Screen capture offset is invalid"))?;
    if end > plane.as_raw().maxsize as usize {
        return Err(backend("Screen capture plane bounds are invalid"));
    }
    let map_offset = plane.as_raw().mapoffset as usize;
    let mapped_end = map_offset
        .checked_add(end)
        .ok_or_else(|| backend("Screen capture mapping is too large"))?;
    let fd = plane.fd();
    if fd < 0 {
        return Err(backend("Screen capture DMA-BUF descriptor is invalid"));
    }
    sync_dma_buf(fd, DMA_BUF_SYNC_READ)?;
    let result = map_dma_buf(fd, mapped_end).and_then(|bytes| {
        copy_rgba(
            &bytes[map_offset..mapped_end],
            offset,
            stride,
            format.size().width,
            format.size().height,
            format.format(),
        )
    });
    let sync_result = sync_dma_buf(fd, DMA_BUF_SYNC_READ | DMA_BUF_SYNC_END);
    let rgba = result?;
    sync_result?;
    Ok(rgba)
}

fn copy_rgba(
    bytes: &[u8],
    offset: usize,
    stride: usize,
    width: u32,
    height: u32,
    format: VideoFormat,
) -> Result<Vec<u8>> {
    if height == 0 {
        return Err(backend("Screen capture dimensions are invalid"));
    }
    let row_bytes = (width as usize)
        .checked_mul(4)
        .ok_or_else(|| backend("Screen capture frame is too large"))?;
    if stride < row_bytes {
        return Err(backend("Screen capture stride is invalid"));
    }
    let length = stride
        .checked_mul(height as usize - 1)
        .and_then(|bytes| bytes.checked_add(row_bytes))
        .ok_or_else(|| backend("Screen capture frame is too large"))?;
    let end = offset
        .checked_add(length)
        .ok_or_else(|| backend("Screen capture offset is invalid"))?;
    if end > bytes.len() {
        return Err(backend("Screen capture frame bounds are invalid"));
    }
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for row in 0..height as usize {
        let start = offset + row * stride;
        rgba.extend_from_slice(&bytes[start..start + row_bytes]);
    }
    let blue_first = matches!(format, VideoFormat::BGRA | VideoFormat::BGRx);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if blue_first {
            pixel.swap(0, 2);
        }
        pixel[3] = 255;
    }
    Ok(rgba)
}

fn map_dma_buf(fd: RawFd, length: usize) -> Result<memmap2::Mmap> {
    // SAFETY: The descriptor remains owned by PipeWire during this callback.
    let size = unsafe { libc::lseek(fd, 0, libc::SEEK_END) };
    if size < 0 || (size as u64) < length as u64 {
        return Err(backend(
            "Screen capture DMA-BUF is smaller than its video plane",
        ));
    }
    let mut options = memmap2::MmapOptions::new();
    options.len(length);
    // SAFETY: PipeWire owns the descriptor for the duration of this callback.
    unsafe { options.map(fd) }.map_err(backend)
}

fn sync_dma_buf(fd: RawFd, flags: u64) -> Result<()> {
    let sync = DmaBufSync { flags };
    // SAFETY: The DMA-BUF ioctl reads this valid sync structure synchronously.
    let result = unsafe { libc::ioctl(fd, DMA_BUF_IOCTL_SYNC, &sync) };
    if result < 0 {
        return Err(backend(std::io::Error::last_os_error()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_padded_bgra_rows() {
        let bytes = [
            1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 9, 10, 11, 12, 13, 14, 15, 16, 0, 0,
        ];
        let rgba = copy_rgba(&bytes, 0, 10, 2, 2, VideoFormat::BGRA).unwrap();
        assert_eq!(
            rgba,
            [3, 2, 1, 255, 7, 6, 5, 255, 11, 10, 9, 255, 15, 14, 13, 255]
        );
    }

    #[test]
    fn rejects_out_of_bounds_rows() {
        let bytes = [0; 12];
        assert!(copy_rgba(&bytes, 0, 8, 2, 2, VideoFormat::RGBA).is_err());
    }
}
