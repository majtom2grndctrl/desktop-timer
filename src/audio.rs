use log::warn;
use std::io::Cursor;

pub struct AudioPlayer {
    _stream: Option<rodio::OutputStream>,
    sink: Option<rodio::Sink>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            _stream: None,
            sink: None,
        }
    }

    pub fn play(&mut self, repeats: u32) {
        // Stop existing sound if any
        self.stop();

        let stream = match rodio::OutputStreamBuilder::open_default_stream() {
            Ok(output) => output,
            Err(err) => {
                warn!("audio output init failed: {:?}", err);
                return;
            }
        };

        let sink = rodio::Sink::connect_new(stream.mixer());

        // Note: In a real app we might load this once, but for now we follow the existing pattern
        let sound_data = include_bytes!("../assets/sounds/825219__fenrir21__formula-1-radio.mp3");
        let mut appended = 0;

        for _ in 0..repeats {
            let cursor = Cursor::new(sound_data.as_ref());
            match rodio::Decoder::try_from(cursor) {
                Ok(source) => {
                    sink.append(source);
                    appended += 1;
                }
                Err(err) => {
                    warn!("audio decode failed: {:?}", err);
                }
            }
        }

        if appended > 0 {
            self.sink = Some(sink);
            self._stream = Some(stream);
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self._stream = None;
    }

    pub fn is_playing(&self) -> bool {
        self.sink.as_ref().map(|s| !s.empty()).unwrap_or(false)
    }
}
