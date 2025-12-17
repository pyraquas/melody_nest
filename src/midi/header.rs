pub struct Header {
    length: u8, //In bytes
    format: FormatType,
    number_of_tracks: u16,
    time_division: i16,
}

enum FormatType {
    SingleTrack,
    MultiTrack,
    MultiSong,
}

impl Header {
    fn extract(bytes: &[u8]) -> Self {
        if bytes.len() < 14 {
            panic!("Invalid MIDI header length");
        }

        // Check for "MThd" header (Byte 0 to 3)
        if &bytes[0..4] != b"MThd" {
            panic!("Invalid MIDI header chunk ID");
        }

        //Length of header chunk (Byte 4 to 7) always 6

        //Format type (Byte 8 to 9)
        let format: FormatType = match ((bytes[8] as u16) << 8) | bytes[9] as u16 {
            0 => FormatType::SingleTrack,
            1 => FormatType::MultiTrack,
            2 => FormatType::MultiSong,
            _ => panic!("Invalid MIDI format type"),
        };

        //Number of tracks (Byte 10 to 11)
        let number_of_tracks = ((bytes[10] as u16) << 8) | bytes[11] as u16;

        //Time division (Byte 12 to 13)
        let time_division = ((bytes[12] as i16) << 8) | bytes[13] as i16;

        Header {
            length: 6,
            format: format,
            number_of_tracks: number_of_tracks,
            time_division: time_division,
        }
    }
}
