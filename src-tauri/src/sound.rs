#[cfg(desktop)]
use std::fs::File;
#[cfg(desktop)]
use std::io::{BufReader, Cursor};

#[cfg(desktop)]
use rodio::{Decoder, OutputStream, Sink};
#[cfg(desktop)]
use seven_db_core::SoundEffect;

#[cfg(desktop)]
const ALERT_WAV: &[u8] = include_bytes!("../sounds/alert.wav");
#[cfg(desktop)]
const CLASSIC_WAV: &[u8] = include_bytes!("../sounds/success.wav");

#[cfg(desktop)]
pub fn play_upload_sound(effect: SoundEffect) {
    if matches!(effect, SoundEffect::Off) {
        return;
    }

    std::thread::spawn(move || {
        let Ok((_stream, handle)) = OutputStream::try_default() else {
            return;
        };
        let Ok(sink) = Sink::try_new(&handle) else {
            return;
        };

        // Match legacy client behavior: prefer sidecar alert.wav / alert.mp3 next to the exe.
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                for name in ["alert.wav", "alert.mp3"] {
                    let candidate = dir.join(name);
                    if candidate.is_file() {
                        if let Ok(file) = File::open(&candidate) {
                            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                                sink.append(source);
                                sink.sleep_until_end();
                                return;
                            }
                        }
                    }
                }
            }
        }

        let bytes: &'static [u8] = match effect {
            SoundEffect::Alert => ALERT_WAV,
            SoundEffect::Classic => CLASSIC_WAV,
            SoundEffect::Off => return,
        };

        if let Ok(source) = Decoder::new(Cursor::new(bytes)) {
            sink.append(source);
            sink.sleep_until_end();
        }
    });
}
