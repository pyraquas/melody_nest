mod midi;

use rodio::{Decoder, OutputStream, OutputStreamBuilder};
use std::fs::File;
use std::io::BufReader;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    println!("Hello, world!");

    // Get an output stream handle to the default physical sound device.
    let stream_handle =
        OutputStreamBuilder::open_default_stream().expect("open default audio stream");

    //play_song(&stream_handle);

    midi::open("partitions/verso.mid");
}

enum Notes {
    A6, //La
    B6, //Si
    C6, //Do
    D6, //Re
    E6, //Mi
    F6, //Fa
    G6, //Sol
}

fn play_note(stream_handle: &OutputStream, notes: Vec<Notes>) {
    for note in notes {
        let src = match note {
            Notes::A6 => {
                Decoder::try_from(BufReader::new(File::open("notes/a6.mp3").unwrap())).unwrap()
            }
            Notes::B6 => {
                Decoder::try_from(BufReader::new(File::open("notes/b6.mp3").unwrap())).unwrap()
            }
            Notes::C6 => {
                Decoder::try_from(BufReader::new(File::open("notes/c6.mp3").unwrap())).unwrap()
            }
            Notes::D6 => {
                Decoder::try_from(BufReader::new(File::open("notes/d6.mp3").unwrap())).unwrap()
            }
            Notes::E6 => {
                Decoder::try_from(BufReader::new(File::open("notes/e6.mp3").unwrap())).unwrap()
            }
            Notes::F6 => {
                Decoder::try_from(BufReader::new(File::open("notes/f6.mp3").unwrap())).unwrap()
            }
            Notes::G6 => {
                Decoder::try_from(BufReader::new(File::open("notes/g6.mp3").unwrap())).unwrap()
            }
        };
        stream_handle.mixer().add(src);
    }
}

fn play_song(stream_handle: &OutputStream) {
    let tempo = 500;
    let partition = vec![
        vec![Notes::C6, Notes::D6, Notes::E6],
        vec![Notes::E6],
        vec![Notes::F6],
        vec![Notes::G6],
        vec![Notes::A6],
        vec![Notes::B6],
        vec![Notes::A6],
        vec![Notes::G6],
        vec![Notes::F6],
        vec![Notes::E6],
        vec![Notes::D6],
        vec![Notes::C6],
    ];

    for note in partition {
        play_note(stream_handle, note);
        sleep(Duration::from_millis(tempo));
    }
}
