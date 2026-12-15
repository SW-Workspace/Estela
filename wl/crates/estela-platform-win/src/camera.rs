use windows::{
    core::PWSTR,
    Win32::{
        Media::MediaFoundation::{
            IMFActivate, MFCreateAttributes, MFEnumDeviceSources,
            MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        },
        System::Com::CoTaskMemFree,
    },
};

use estela_capture::camera::{Backend, Device, Input};

use crate::{encoding::runtime::Runtime, Error, Result};

/// DirectShow addresses video devices by their friendly name.
const DIRECTSHOW_VIDEO_PREFIX: &str = "video=";

pub fn devices() -> Result<Vec<Device>> {
    let _runtime = Runtime::start()?;
    let mut attributes = None;
    // SAFETY: The output slot is writable and receives an owned interface.
    unsafe { MFCreateAttributes(&mut attributes, 1)? };
    let attributes = attributes.ok_or_else(|| Error::Backend("Missing MF attributes".into()))?;
    // SAFETY: Both GUIDs are documented device enumeration attributes.
    unsafe {
        attributes.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?;
    }
    let mut sources = std::ptr::null_mut();
    let mut count = 0;
    // SAFETY: Both output pointers are writable for the enumeration result.
    unsafe { MFEnumDeviceSources(&attributes, &mut sources, &mut count)? };
    if sources.is_null() {
        return Ok(Vec::new());
    }
    // SAFETY: Windows returns `count` initialized interface slots at `sources`.
    let activations = unsafe { std::slice::from_raw_parts_mut(sources, count as usize) };
    let devices = activations
        .iter_mut()
        .filter_map(|activation| activation.take())
        .filter_map(|activation| friendly_name(&activation).ok())
        .map(|name| Device {
            id: name.clone(),
            name,
        })
        .collect();
    // SAFETY: Every interface was taken above, so only the array remains owned.
    unsafe { CoTaskMemFree(Some(sources.cast())) };
    Ok(devices)
}

fn friendly_name(activation: &IMFActivate) -> Result<String> {
    let mut value = PWSTR::null();
    let mut length = 0;
    // SAFETY: Both output pointers are writable for the allocated string.
    unsafe {
        activation.GetAllocatedString(
            &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME,
            &mut value,
            &mut length,
        )?
    };
    // SAFETY: Media Foundation returned a terminated, COM-allocated string.
    let name = unsafe { value.to_string() };
    // SAFETY: The string belongs to the COM task allocator.
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    name.map_err(|error| Error::Backend(error.to_string()))
}

pub fn input(id: &str) -> Input {
    Input {
        backend: Backend::DirectShow,
        device: format!("{DIRECTSHOW_VIDEO_PREFIX}{id}"),
    }
}
