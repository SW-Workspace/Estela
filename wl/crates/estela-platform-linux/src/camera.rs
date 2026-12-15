use std::{fs, path::Path};

use estela_capture::camera::{Backend, Device, Input};

use crate::Result;

const VIDEO_CLASS: &str = "/sys/class/video4linux";
/// Each webcam exposes metadata nodes after its primary capture node.
const PRIMARY_INDEX: &str = "0";

pub fn devices() -> Result<Vec<Device>> {
    let Ok(entries) = fs::read_dir(VIDEO_CLASS) else {
        return Ok(Vec::new());
    };
    let mut devices: Vec<_> = entries
        .flatten()
        .filter_map(|entry| device(&entry.path()))
        .collect();
    devices.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(devices)
}

fn device(class: &Path) -> Option<Device> {
    let index = fs::read_to_string(class.join("index")).ok()?;
    if index.trim() != PRIMARY_INDEX {
        return None;
    }
    let node = class.file_name()?.to_str()?;
    let name = fs::read_to_string(class.join("name")).ok()?;
    Some(Device {
        id: format!("/dev/{node}"),
        name: readable_name(name.trim()),
    })
}

/// Drivers prefix the node name with the card name as "Card: Node".
fn readable_name(name: &str) -> String {
    name.split_once(": ")
        .map_or(name, |(_, node)| node)
        .to_owned()
}

pub fn input(id: &str) -> Input {
    Input {
        backend: Backend::Video4Linux,
        device: id.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_card_names_are_shortened() {
        assert_eq!(readable_name("HP HD Camera: HP IR Camera"), "HP IR Camera");
        assert_eq!(readable_name("HP HD Camera: HP HD Camera"), "HP HD Camera");
        assert_eq!(readable_name("Webcam C920"), "Webcam C920");
    }
}
