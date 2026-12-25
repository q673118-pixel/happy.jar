//! Runtime reader for the compacted 25-clip GeckoLib animation bank.
//! The binary is generated from the preserved source JSON; no runtime JSON dependency.

use mod_api::ModelPart;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
enum Channel {
    Rotation,
    Position,
    Scale,
}

#[derive(Clone, Copy, Debug)]
struct Keyframe {
    time: f32,
    value: [f32; 3],
}

#[derive(Debug)]
struct Track {
    bone: String,
    channel: Channel,
    keys: Vec<Keyframe>,
}

#[derive(Debug)]
struct Clip {
    name: String,
    length: f32,
    looping: bool,
    tracks: Vec<Track>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.offset.checked_add(count)?;
        let slice = self.bytes.get(self.offset..end)?;
        self.offset = end;
        Some(slice)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(*self.take(1)?.first()?)
    }

    fn u16(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }

    fn f32(&mut self) -> Option<f32> {
        let b = self.take(4)?;
        Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn string(&mut self) -> Option<String> {
        let len = self.u8()? as usize;
        let bytes = self.take(len)?;
        Some(std::str::from_utf8(bytes).ok()?.to_owned())
    }
}

fn parse_bank(bytes: &[u8]) -> Option<Vec<Clip>> {
    let mut reader = Reader { bytes, offset: 0 };
    if reader.take(4)? != b"HPA1" {
        return None;
    }

    let clip_count = reader.u16()? as usize;
    let mut clips = Vec::with_capacity(clip_count);
    for _ in 0..clip_count {
        let name = reader.string()?;
        let length = reader.f32()?;
        let looping = reader.u8()? != 0;
        let track_count = reader.u16()? as usize;
        let mut tracks = Vec::with_capacity(track_count);

        for _ in 0..track_count {
            let bone = reader.string()?;
            let channel = match reader.u8()? {
                0 => Channel::Rotation,
                1 => Channel::Position,
                2 => Channel::Scale,
                _ => return None,
            };
            let key_count = reader.u16()? as usize;
            let mut keys = Vec::with_capacity(key_count);
            for _ in 0..key_count {
                keys.push(Keyframe {
                    time: reader.f32()?,
                    value: [reader.f32()?, reader.f32()?, reader.f32()?],
                });
            }
            tracks.push(Track { bone, channel, keys });
        }

        clips.push(Clip { name, length, looping, tracks });
    }

    (reader.offset == bytes.len()).then_some(clips)
}

static CLIPS: OnceLock<Vec<Clip>> = OnceLock::new();

fn clips() -> &'static [Clip] {
    CLIPS
        .get_or_init(|| {
            parse_bank(include_bytes!("animation_data.bin"))
                .unwrap_or_default()
        })
        .as_slice()
}

fn sample(keys: &[Keyframe], time: f32) -> [f32; 3] {
    let Some(first) = keys.first() else {
        return [0.0; 3];
    };
    if time <= first.time {
        return first.value;
    }
    let index = keys.partition_point(|key| key.time < time);
    if index >= keys.len() {
        return keys[keys.len() - 1].value;
    }

    let before = keys[index - 1];
    let after = keys[index];
    let span = after.time - before.time;
    if span <= f32::EPSILON {
        return after.value;
    }
    let amount = ((time - before.time) / span).clamp(0.0, 1.0);
    [
        before.value[0] + (after.value[0] - before.value[0]) * amount,
        before.value[1] + (after.value[1] - before.value[1]) * amount,
        before.value[2] + (after.value[2] - before.value[2]) * amount,
    ]
}

/// Apply a clip at its local time in seconds. Model parts must be fresh copies
/// of the geometry's base pose before this is called.
pub(crate) fn apply(model: &mut ModelPart, name: &str, time_seconds: f32) -> bool {
    let Some(clip) = clips().iter().find(|clip| clip.name == name) else {
        return false;
    };
    let time = if clip.length <= 0.0 {
        0.0
    } else if clip.looping {
        time_seconds.rem_euclid(clip.length)
    } else {
        time_seconds.clamp(0.0, clip.length)
    };

    for track in &clip.tracks {
        let value = sample(&track.keys, time);
        let Some(part) = crate::model::find_part_mut(model, &track.bone) else {
            continue;
        };
        match track.channel {
            Channel::Rotation => {
                // GeckoLib's Bedrock axes are opposite Horizon ModelPart's axes.
                part.x_rot -= value[0].to_radians();
                part.y_rot -= value[1].to_radians();
                part.z_rot -= value[2].to_radians();
            }
            Channel::Position => {
                part.x += value[0];
                part.y -= value[1];
                part.z -= value[2];
            }
            Channel::Scale => {
                part.x_scale = value[0];
                part.y_scale = value[1];
                part.z_scale = value[2];
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_contains_all_source_clips() {
        assert_eq!(clips().len(), 25);
        assert!(clips().iter().any(|clip| clip.name == "transform_2"));
        assert!(clips().iter().any(|clip| clip.name == "run_crawler_2"));
    }

    #[test]
    fn linear_sampling_uses_neighbouring_keyframes() {
        let keys = [
            Keyframe { time: 0.0, value: [0.0, 2.0, 4.0] },
            Keyframe { time: 2.0, value: [2.0, 4.0, 8.0] },
        ];
        assert_eq!(sample(&keys, 1.0), [1.0, 3.0, 6.0]);
    }
}
