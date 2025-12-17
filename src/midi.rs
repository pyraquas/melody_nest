mod event;
mod header;

use std::{
    fs::{self, File},
    io::Read,
    ops::Index,
};

use event::Event;
use header::Header;

pub struct Midi {
    header: Header,
    tracks: Vec<Track>,
}

struct Track {
    length: u32,
    events: Vec<Event>,
}

impl Track {
    fn extract(bytes: &[u8]) -> Self {
        // Check for "MTrk" header (Byte 0 to 3)
        if &bytes[0..4] != b"MTrk" {
            panic!("Invalid MIDI track chunk ID");
        }

        //Length of track chunk (Byte 4 to 7)
        let length = ((bytes[4] as u32) << 24)
            | ((bytes[5] as u32) << 16)
            | ((bytes[6] as u32) << 8)
            | bytes[7] as u32;

        for _ in 0..length {}
        let events: Vec<Event> = Vec::new();

        Track {
            length: length,
            events: events,
        }
    }
}

pub fn open(path: &str) -> std::io::Result<()> {
    let data = fs::read(path)?;

    let header = Header::extract(&data);
    let _track = Track::extract(&data[(8 + header.length as usize)..]);

    Ok(())
}
