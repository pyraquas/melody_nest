use core::panic;

pub struct Event {
    delta_time: u32,
    event_type: EventType,
    data: Vec<u8>,
}

impl Event {
    fn extract(bytes: &[u8]) -> Self {
        //First bytes to extract will always be delta time in variable length quantity
        let mut state = EventExtractionState::DeltaTime;
        let mut bytes_index = 0;
        let mut delta_time = 0;
        let mut event_type = EventType::Default;

        todo!("Connect find_variable_quantity function for delta time extraction");
        delta_time = (delta_time << 7) | (bytes[bytes_index] & 0x7F) as u32;
        bytes_index += 1;
        if bytes[bytes_index] & 0x80 == 0 {
            state = EventExtractionState::EventType;
        }

        // Extract event type
        event_type = match bytes[bytes_index] & 0xF0 {
            0x80 => EventType::NoteOff,
            0x90 => EventType::NoteOn,
            0xA0 => EventType::PolyphonicAfterTouch,
            0xB0 => EventType::ControlChange,
            0xC0 => EventType::ProgramChange,
            0xD0 => EventType::ChannelAfterTouch,
            0xE0 => EventType::PitchWheel,
            0xF0 => match bytes[bytes_index] & 0x0F {
                0x00 => EventType::SysEx,
                0x0F => EventType::Meta,
                _ => panic!("Unknown special MIDI event type"),
            },
            _ => panic!("Unknown MIDI event type"),
        };
        bytes_index += 1;
        state = EventExtractionState::Data;

        todo!("Extract data based on event type");

        Event {
            delta_time: delta_time,
            event_type: event_type,
            data: data,
        }
    }
}

enum EventExtractionState {
    DeltaTime,
    EventType,
    Data,
    Done,
}

#[derive(PartialEq, Debug)]
enum EventType {
    Default,
    NoteOn,
    NoteOff,
    PolyphonicAfterTouch,
    ControlChange,
    ProgramChange,
    ChannelAfterTouch,
    PitchWheel,
    Meta,
    SysEx,
}

impl EventType {
    /// Extracts the data for the event type from the source bytes.
    /// # Arguments
    /// * `source` - A byte slice starting with the event data.
    /// # Returns
    /// * A vector containing the extracted event data.
    /// # Sources :
    /// * https://ccrma.stanford.edu/~craig/14q/midifile/MidiFileFormat.html#track_event
    /// * https://www.songstuff.com/recording/article/midi-message-format/#elementor-toc__heading-anchor-10
    fn extract(self, source: &[u8]) -> Vec<u8> {
        let mut data = Vec::new();
        let mut source_index = 0;
        match self {
            EventType::SysEx => {
                while source[source_index] != 0xF7 {
                    data.push(source[source_index]);
                    source_index += 1;
                }
            }
            EventType::Meta => {
                data.push(source[0]); //Meta type
                let (number_of_bytes, decoded_length) = find_variable_quantity(&source[1..]);
                data.extend_from_slice(
                    &source[1..1 + (number_of_bytes - 1) + decoded_length as usize],
                );
            }
            EventType::Default => panic!("Cannot extract data for Default event type"),
            _ => {
                data.extend_from_slice(&source[0..1]); //Most events have 2 data bytes
            }
        }
        data
    }
}

/// Finds the length of a variable quantity in bytes and its value.
/// # Arguments
/// * `source` - A byte slice starting with the variable quantity.
/// # Returns
/// * A tuple containing the number of bytes containing the variable quantity and the value of the variable quantity.
fn find_variable_quantity(source: &[u8]) -> (usize, u32) {
    let mut index = 0;
    let mut value = 0;
    loop {
        value = (value << 7) | (source[index] & 0x7F) as u32;
        index += 1;
        if source[index] & 0x80 == 0 {
            break;
        }
    }
    (index, value)
}

#[cfg(test)]
mod tests {
    use std::vec;

    //Event extraction tests would go here
    fn extract_event() {
        let mut event_data: Vec<u8> = vec![0x82, 0x00, 0x00]; // Delta time: 0x80 = 128
        event_data.push(0x90); // Note On, Channel 0
        event_data.push(0x3C); // Key: 60 (Middle C)
        event_data.push(0x40); // Velocity: 64

        let event = super::Event::extract(&event_data);

        assert_eq!(event.delta_time, 128);
        assert_eq!(event.event_type, super::EventType::NoteOn);
        assert_eq!(event.data, vec![0x3C, 0x40]);
    }
}
