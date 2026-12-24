//! Turns an audio file into stereo frames.

use crate::dsp::Frame;
use std::{fs::File, path::Path, sync::OnceLock};
use symphonia::core::{
    codecs::{
        audio::{AudioDecoder, AudioDecoderOptions},
        registry::CodecRegistry,
    },
    errors::Error,
    formats::{probe::Hint, FormatReader, SeekMode, SeekTo, TrackType},
    io::MediaSourceStream,
    units::{Time, TimeBase, Timestamp},
};

fn codecs() -> &'static CodecRegistry {
    static REGISTRY: OnceLock<CodecRegistry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut r = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut r);
        r.register_audio_decoder::<symphonia_adapter_libopus::OpusDecoder>();
        r
    })
}

pub struct Decoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    time_base: Option<TimeBase>,
    start_ts: Timestamp,
    scratch: Vec<f32>,
    /// After a seek, drop audio before this time so seeking is sample-accurate.
    skip_to: Option<f64>,
    pub rate: u32,
    pub duration: Option<f64>,
}

impl Decoder {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                MediaSourceStream::new(Box::new(file), Default::default()),
                Default::default(),
                Default::default(),
            )
            .map_err(|e| e.to_string())?;
        let track = format.default_track(TrackType::Audio).ok_or("no audio in this file")?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or("unknown audio codec")?;
        let decoder = codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|e| e.to_string())?;
        let duration = match (track.time_base, track.duration) {
            (Some(tb), Some(d)) => tb.calc_duration(d).map(|t| t.as_secs_f64()),
            _ => None,
        };
        Ok(Self {
            track_id: track.id,
            time_base: track.time_base,
            start_ts: track.start_ts,
            rate: params.sample_rate.unwrap_or(44100),
            duration,
            decoder,
            scratch: Vec::new(),
            skip_to: None,
            format,
        })
    }

    /// Appends the next block of audio. Returns false at the end of the file.
    pub fn next(&mut self, out: &mut Vec<Frame>) -> bool {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                // A truncated file simply ends early.
                Ok(None) | Err(_) => return false,
            };
            if packet.track_id != self.track_id {
                continue;
            }
            let pts = packet.pts;
            let (channels, rate) = match self.decoder.decode(&packet) {
                Ok(buf) => {
                    buf.copy_to_vec_interleaved(&mut self.scratch);
                    (buf.spec().channels().count(), buf.spec().rate())
                }
                // Skip damaged packets.
                Err(Error::DecodeError(_)) => continue,
                Err(_) => return false,
            };
            if channels == 0 || self.scratch.is_empty() {
                continue;
            }
            self.rate = rate;
            let mut samples = &self.scratch[..];
            if let Some(target) = self.skip_to {
                let at = self.time_of(pts).unwrap_or(target);
                let skip = ((target - at).max(0.0) * rate as f64).round() as usize;
                if skip * channels >= samples.len() {
                    continue;
                }
                samples = &samples[skip * channels..];
                self.skip_to = None;
            }
            out.extend(samples.chunks_exact(channels).map(downmix));
            return true;
        }
    }

    fn time_of(&self, ts: Timestamp) -> Option<f64> {
        let rel = Timestamp::new(ts.get() - self.start_ts.get());
        self.time_base?.calc_time(rel).map(|t| t.as_secs_f64())
    }

    pub fn seek(&mut self, secs: f64) -> Result<(), String> {
        let time = Time::try_from_secs_f64(secs.max(0.0)).ok_or("bad seek time")?;
        self.format
            .seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track_id) })
            .map_err(|e| e.to_string())?;
        self.decoder.reset();
        self.skip_to = Some(secs);
        Ok(())
    }
}

/// Standard channel order: L R C LFE Ls Rs ...
fn downmix(c: &[f32]) -> Frame {
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match c.len() {
        1 => [c[0]; 2],
        2 => [c[0], c[1]],
        n => {
            let mut f = [c[0] + S * c[2], c[1] + S * c[2]];
            let surround = if n == 4 || n == 5 { n - 2 } else { 4 };
            for i in (surround..n).step_by(2) {
                f[0] += S * c[i];
                f[1] += S * c.get(i + 1).unwrap_or(&c[i]);
            }
            [f[0] * 0.5, f[1] * 0.5]
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// 16-bit stereo WAV whose sample value encodes its own time, so seeks can be checked.
    pub fn write_wav(path: &Path, rate: u32, secs: f32) {
        let n = (rate as f32 * secs) as u32;
        let mut b = Vec::new();
        b.extend(b"RIFF");
        b.extend((36 + n * 4).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * 4).to_le_bytes());
        b.extend(4u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend((n * 4).to_le_bytes());
        for i in 0..n {
            let v = (i as f32 / n as f32 * 30000.0) as i16;
            b.extend(v.to_le_bytes());
            b.extend(v.to_le_bytes());
        }
        std::fs::write(path, b).unwrap();
    }

    #[test]
    fn decodes_everything_and_seeks_exactly() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.wav");
        write_wav(&p, 44100, 4.0);
        let mut d = Decoder::open(&p).unwrap();
        assert_eq!(d.rate, 44100);
        assert!((d.duration.unwrap() - 4.0).abs() < 0.01);
        let mut all = Vec::new();
        while d.next(&mut all) {}
        assert_eq!(all.len(), 44100 * 4);

        for t in [3.0, 0.5, 0.0] {
            d.seek(t).unwrap();
            let mut out = Vec::new();
            d.next(&mut out);
            let want = all[(t * 44100.0) as usize][0];
            assert!((out[0][0] - want).abs() < 1e-3, "seek {t}");
        }
    }

    #[test]
    fn rejects_non_audio() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("fake.mp3");
        std::fs::write(&p, "not audio").unwrap();
        assert!(Decoder::open(&p).is_err());
    }
}
