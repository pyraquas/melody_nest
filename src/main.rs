use midly::{MidiMessage, Smf, TrackEventKind};
use rodio::{
    OutputStream, OutputStreamBuilder, Sink,
    source::{SineWave, Source},
};

use std::{collections::HashMap, time::Duration};

use std::thread::sleep;

fn main() {
    let note_on_events = extract_note_on_events();

    let song = note_on_events.get(0).unwrap();

    // Set up the audio output stream and mixer
    let stream_handle =
        OutputStreamBuilder::open_default_stream().expect("open default audio stream");

    // Play the notes based on the extracted MIDI events
    for (delta_time, key) in song {
        add_note(&stream_handle, *key);
        sleep(Duration::from_micros((*delta_time as u64)));
    }
}

fn extract_note_on_events() -> Vec<Vec<(u32, u8)>> {
    let midi_file = Smf::parse(include_bytes!("../partitions/verso.mid")).unwrap();

    let tick_per_beat: u32 = match midi_file.header.timing {
        midly::Timing::Metrical(tpb) => tpb.as_int() as u32,
        _ => panic!("Unsupported timing format"),
    };
    let mut tracks_note_on_event = Vec::new();
    let mut note_on_events = Vec::new();
    for (i, track) in midi_file.tracks.iter().enumerate() {
        let mut tempo = 50000; // Default tempo in microseconds per beat
        let mut delta_tick: u32 = 0; // Unit is Midi tick
        for event in track.iter() {
            match event.kind {
                TrackEventKind::Meta(midly::MetaMessage::Tempo(t)) => {
                    tempo = t.as_int();
                }
                TrackEventKind::Midi {
                    channel: _,
                    message,
                } => match message {
                    MidiMessage::NoteOn { key, vel } => {
                        if vel.as_int() != 0 {
                            note_on_events
                                .push(((delta_tick * tempo) / tick_per_beat, key.as_int()));
                            delta_tick = 0;
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
            delta_tick += event.delta.as_int();
        }
        tracks_note_on_event.push(note_on_events.clone());
        note_on_events.clear();
    }
    tracks_note_on_event
}

fn add_note(stream_handle: &OutputStream, note: u8) {
    let sink = Sink::connect_new(stream_handle.mixer());
    let frequency = 440.0 * 2f32.powf((note as f32 - 69.0) / 12.0);

    let sine = SineWave::new(frequency).take_duration(Duration::from_millis(300));
    sink.append(sine);
    sink.detach();
    println!("Playing note: {} Hz", frequency);
}

fn create_note_sources(notes: Vec<u8>, stream_handle: &OutputStream) -> HashMap<u8, Sink> {
    let mut notes_track: HashMap<u8, Sink> = HashMap::new();
    notes.iter().for_each(|note| {
        if notes_track.contains_key(note) {
            return;
        }
        let frequency = 440.0 * 2f32.powf((*note as f32 - 69.0) / 12.0);
        let sine = SineWave::new(frequency);
        let sink = Sink::connect_new(stream_handle.mixer());
        sink.append(sine);
        notes_track.insert(*note, sink);
    });
    notes_track
}
