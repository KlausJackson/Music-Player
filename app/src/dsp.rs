//! Audio processing. Everything works on stereo frames of `f32`.

use std::f32::consts::PI;

pub type Frame = [f32; 2];

pub const BANDS: usize = 10;
pub const BAND_FREQS: [f32; BANDS] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

// ---------------------------------------------------------------- equalizer

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Biquad {
    /// RBJ peaking filter, one octave wide. Keeps its state so gains can move while playing.
    fn set_peaking(&mut self, freq: f32, gain_db: f32, rate: f32) {
        let a = 10f32.powf(gain_db / 40.0);
        let w = 2.0 * PI * freq / rate;
        let alpha = w.sin() / (2.0 * std::f32::consts::SQRT_2);
        let a0 = 1.0 + alpha / a;
        self.b = [
            (1.0 + alpha * a) / a0,
            -2.0 * w.cos() / a0,
            (1.0 - alpha * a) / a0,
        ];
        self.a = [-2.0 * w.cos() / a0, (1.0 - alpha / a) / a0];
    }

    fn run(&mut self, x: f32, ch: usize) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

pub struct Equalizer {
    rate: f32,
    gains: [f32; BANDS],
    filters: [Biquad; BANDS],
}

impl Equalizer {
    pub fn new(rate: u32) -> Self {
        Self {
            rate: rate as f32,
            gains: [0.0; BANDS],
            filters: Default::default(),
        }
    }

    pub fn set_gains(&mut self, gains: [f32; BANDS]) {
        self.gains = gains.map(|g| g.clamp(-12.0, 12.0));
        for i in 0..BANDS {
            self.filters[i].set_peaking(BAND_FREQS[i], self.gains[i], self.rate);
        }
    }

    pub fn process(&mut self, frames: &mut [Frame]) {
        for i in 0..BANDS {
            // Skip flat bands, and bands the device cannot reproduce.
            if self.gains[i] == 0.0 || BAND_FREQS[i] >= self.rate * 0.45 {
                continue;
            }
            for f in frames.iter_mut() {
                f[0] = self.filters[i].run(f[0], 0);
                f[1] = self.filters[i].run(f[1], 1);
            }
        }
    }
}

/// Transparent below 0.8, then bends smoothly towards 1.0 so boosted bands don't crackle.
pub fn soft_limit(x: f32) -> f32 {
    const T: f32 = 0.8;
    let m = x.abs();
    if m <= T {
        x
    } else {
        x.signum() * (T + (1.0 - T) * ((m - T) / (1.0 - T)).tanh())
    }
}

// ---------------------------------------------------------------- resampler

/// Exact-ratio polyphase windowed-sinc resampler.
pub struct Resampler {
    l: usize,
    m: usize,
    half: usize,
    table: Vec<f32>,
    buf: Vec<Frame>,
    idx: usize,
    phase: usize,
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        let g = gcd(from as usize, to as usize);
        let (l, m) = (to as usize / g, from as usize / g);
        let cutoff = (to as f64 / from as f64).min(1.0) * 0.96;
        let half = (24.0 / cutoff).ceil() as usize;
        let taps = half * 2;
        let mut table = Vec::new();
        if l != m {
            table.reserve(l * taps);
            for p in 0..l {
                let start = table.len();
                let mut sum = 0.0;
                for k in 0..taps {
                    let t = k as f64 - (half as f64 - 1.0) - p as f64 / l as f64;
                    let x = std::f64::consts::PI * cutoff * t;
                    let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
                    let u = (t / half as f64).clamp(-1.0, 1.0) * std::f64::consts::PI;
                    let win = 0.42 + 0.5 * u.cos() + 0.08 * (2.0 * u).cos();
                    sum += sinc * win;
                    table.push((sinc * win) as f32);
                }
                for c in &mut table[start..] {
                    *c /= sum as f32;
                }
            }
        }
        let mut r = Self { l, m, half, table, buf: Vec::new(), idx: 0, phase: 0 };
        r.reset();
        r
    }

    pub fn reset(&mut self) {
        self.buf.clear();
        self.buf.resize(self.half - 1, [0.0; 2]);
        self.idx = self.half - 1;
        self.phase = 0;
    }

    pub fn process(&mut self, input: &[Frame], out: &mut Vec<Frame>) {
        if self.l == self.m {
            out.extend_from_slice(input);
            return;
        }
        self.buf.extend_from_slice(input);
        let taps = self.half * 2;
        while self.idx + self.half < self.buf.len() {
            let row = &self.table[self.phase * taps..(self.phase + 1) * taps];
            let src = &self.buf[self.idx + 1 - self.half..self.idx + 1 + self.half];
            let mut acc = [0.0f32; 2];
            for (c, f) in row.iter().zip(src) {
                acc[0] += c * f[0];
                acc[1] += c * f[1];
            }
            out.push(acc);
            self.phase += self.m;
            self.idx += self.phase / self.l;
            self.phase %= self.l;
        }
        let drop = (self.idx + 1 - self.half).min(self.buf.len());
        self.buf.drain(..drop);
        self.idx -= drop;
    }

    pub fn flush(&mut self, out: &mut Vec<Frame>) {
        let pad = vec![[0.0; 2]; self.half];
        if self.l != self.m {
            self.process(&pad, out);
        }
    }
}

// ---------------------------------------------------------------- time stretch

/// WSOLA: changes speed without changing pitch. Bit-exact passthrough at 1.0x, and
/// moving to or from 1.0x is seamless.
pub struct Stretcher {
    hop: usize,
    search: usize,
    window: Vec<f32>,
    buf: Vec<Frame>,
    /// Where the last emitted audio would naturally continue.
    natural: usize,
    pos: f64,
}

impl Stretcher {
    pub fn new(rate: u32) -> Self {
        let hop = rate as usize / 50;
        Self {
            hop,
            search: rate as usize / 100,
            window: (0..hop)
                .map(|i| 0.5 - 0.5 * (PI * (i as f32 + 0.5) / hop as f32).cos())
                .collect(),
            buf: Vec::new(),
            natural: 0,
            pos: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.buf.clear();
        self.natural = 0;
        self.pos = 0.0;
    }

    /// Input frames held back, i.e. decoded but not yet audible.
    pub fn pending(&self) -> usize {
        self.buf.len().saturating_sub(self.natural)
    }

    pub fn process(&mut self, input: &[Frame], speed: f32, out: &mut Vec<Frame>) {
        if (speed - 1.0).abs() < 1e-3 {
            self.flush(out);
            out.extend_from_slice(input);
            return;
        }
        self.buf.extend_from_slice(input);
        loop {
            let target = self.pos as usize;
            let need = (self.natural + self.hop).max(target + self.search + 2 * self.hop);
            if need > self.buf.len() {
                break;
            }
            let start = self.best_match(target);
            for i in 0..self.hop {
                let w = self.window[i];
                let (a, b) = (self.buf[self.natural + i], self.buf[start + i]);
                out.push([a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w]);
            }
            self.natural = start + self.hop;
            self.pos += self.hop as f64 * speed as f64;

            let drop = self.natural.min((self.pos as usize).saturating_sub(self.search));
            self.buf.drain(..drop);
            self.natural -= drop;
            self.pos -= drop as f64;
        }
    }

    pub fn flush(&mut self, out: &mut Vec<Frame>) {
        if self.natural < self.buf.len() {
            out.extend_from_slice(&self.buf[self.natural..]);
        }
        self.reset();
    }

    fn best_match(&self, target: usize) -> usize {
        let lo = target.saturating_sub(self.search);
        let hi = target + self.search;
        let coarse = self.scan((lo..=hi).step_by(4), 4);
        self.scan(coarse.saturating_sub(3).max(lo)..=(coarse + 3).min(hi), 2)
    }

    fn scan(&self, range: impl Iterator<Item = usize>, stride: usize) -> usize {
        let mut best = (f32::MIN, 0);
        for s in range {
            let (mut dot, mut energy) = (0.0f32, 1e-6f32);
            for i in (0..self.hop).step_by(stride) {
                let a = self.buf[self.natural + i];
                let b = self.buf[s + i];
                let (a, b) = (a[0] + a[1], b[0] + b[1]);
                dot += a * b;
                energy += b * b;
            }
            let score = dot / energy.sqrt();
            if score > best.0 {
                best = (score, s);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, rate: u32, n: usize) -> Vec<Frame> {
        (0..n)
            .map(|i| [(2.0 * PI * freq * i as f32 / rate as f32).sin() * 0.5; 2])
            .collect()
    }

    fn rms(f: &[Frame]) -> f32 {
        (f.iter().map(|x| x[0] * x[0]).sum::<f32>() / f.len() as f32).sqrt()
    }

    /// Frequency from upward zero crossings.
    fn pitch(f: &[Frame], rate: u32) -> f32 {
        let n = f.windows(2).filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0).count();
        n as f32 * rate as f32 / f.len() as f32
    }

    #[test]
    fn eq_boosts_only_its_band() {
        for (freq, want_db) in [(1000.0, 6.0), (62.0, 0.0), (16000.0, 0.0)] {
            let mut eq = Equalizer::new(48000);
            let mut gains = [0.0; BANDS];
            gains[5] = 6.0;
            eq.set_gains(gains);
            let mut x = sine(freq, 48000, 48000);
            let before = rms(&x[24000..]);
            eq.process(&mut x);
            let db = 20.0 * (rms(&x[24000..]) / before).log10();
            assert!((db - want_db).abs() < 0.3, "{freq} Hz moved {db} dB");
        }
    }

    #[test]
    fn resampler_keeps_pitch_level_and_length() {
        for (from, to) in [(44100, 48000), (48000, 44100), (96000, 48000), (22050, 48000)] {
            let mut r = Resampler::new(from, to);
            let mut out = Vec::new();
            for chunk in sine(1000.0, from, from as usize).chunks(1152) {
                r.process(chunk, &mut out);
            }
            r.flush(&mut out);
            assert!((out.len() as i64 - to as i64).abs() < 64, "{from}->{to}: {}", out.len());
            let mid = &out[2000..out.len() - 2000];
            assert!((pitch(mid, to) - 1000.0).abs() < 3.0);
            assert!((rms(mid) - 0.3535).abs() < 0.002, "{from}->{to}: rms {}", rms(mid));
        }
    }

    #[test]
    fn downsampling_does_not_alias() {
        let mut r = Resampler::new(96000, 44100);
        let mut out = Vec::new();
        r.process(&sine(30000.0, 96000, 96000), &mut out);
        assert!(rms(&out[2000..]) < 0.001);
    }

    #[test]
    fn stretch_changes_length_not_pitch() {
        for speed in [0.5, 0.75, 1.25, 2.0] {
            let mut s = Stretcher::new(44100);
            let mut out = Vec::new();
            for chunk in sine(440.0, 44100, 44100 * 3).chunks(1152) {
                s.process(chunk, speed, &mut out);
            }
            let want = 44100.0 * 3.0 / speed;
            assert!((out.len() as f32 / want - 1.0).abs() < 0.05, "{speed}x: {}", out.len());
            assert!((pitch(&out, 44100) - 440.0).abs() < 4.0, "{speed}x: {}", pitch(&out, 44100));
            assert!((rms(&out) - 0.3535).abs() < 0.02, "{speed}x: rms {}", rms(&out));
        }
    }

    #[test]
    fn stretch_is_exact_at_normal_speed_and_seamless_when_toggled() {
        let x = sine(440.0, 44100, 44100);
        let mut s = Stretcher::new(44100);
        let mut out = Vec::new();
        s.process(&x, 1.0, &mut out);
        assert_eq!(out, x);

        out.clear();
        for (i, chunk) in x.chunks(1000).enumerate() {
            s.process(chunk, if (i / 8) % 2 == 0 { 1.0 } else { 1.5 }, &mut out);
        }
        let jump = out.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.05, "click of {jump}");
    }

    #[test]
    fn limiter_never_clips() {
        assert_eq!(soft_limit(0.5), 0.5);
        assert!(soft_limit(4.0) <= 1.0 && soft_limit(-4.0) >= -1.0);
    }
}
