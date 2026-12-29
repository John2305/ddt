//! Small deterministic acoustic instruments, rendered locally into PCM.
use std::{f32::consts::TAU, io::Write, path::Path};
pub const SR: usize = 24000;
pub fn hz(key: i32) -> f32 {
    440. * 2f32.powf((key - 69) as f32 / 12.)
}
pub fn samples(t: f32) -> usize {
    (t * SR as f32).round() as usize
}
pub fn pan(x: f32) -> [f32; 2] {
    let x = x.clamp(-1., 1.);
    [((1. - x) * 0.5).sqrt(), ((1. + x) * 0.5).sqrt()]
}
pub struct Dice(pub u32);
impl Dice {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.next() * (hi - lo)
    }
}
pub fn wave(path: &Path, channels: u16, data: &[f32]) {
    let bytes = data.len() as u32 * 2;
    let mut buf = Vec::with_capacity(44 + bytes as usize);
    buf.extend(b"RIFF");
    buf.extend((36 + bytes).to_le_bytes());
    buf.extend(b"WAVEfmt ");
    buf.extend(16u32.to_le_bytes());
    buf.extend(1u16.to_le_bytes());
    buf.extend(channels.to_le_bytes());
    buf.extend((SR as u32).to_le_bytes());
    buf.extend((SR as u32 * channels as u32 * 2).to_le_bytes());
    buf.extend((channels * 2).to_le_bytes());
    buf.extend(16u16.to_le_bytes());
    buf.extend(b"data");
    buf.extend(bytes.to_le_bytes());
    for &x in data {
        assert!(x.is_finite());
        buf.extend(((x.clamp(-1., 1.) * 32767.).round() as i16).to_le_bytes());
    }
    std::fs::File::create(path)
        .unwrap()
        .write_all(&buf)
        .unwrap();
}
pub fn peak(data: &[f32]) -> f32 {
    data.iter().fold(1e-7f32, |a, b| a.max(b.abs()))
}
pub fn unit(t: f32) -> f32 {
    t.clamp(0., 1.)
}

pub struct Sound {
    pub data: Vec<f32>,
    pub rng: Dice,
}
impl Sound {
    pub fn new(seconds: f32, seed: u32) -> Self {
        Self {
            data: vec![0.; samples(seconds)],
            rng: Dice(seed),
        }
    }
    pub fn add(&mut self, at: f32, len: f32, mut value: impl FnMut(f32, &mut Dice) -> f32) {
        for (i, x) in self
            .data
            .iter_mut()
            .skip(samples(at))
            .take(samples(len))
            .enumerate()
        {
            let t = i as f32 / SR as f32;
            *x += value(t, &mut self.rng) * unit((len - t) * 250.);
        }
    }
    pub fn tone(&mut self, at: f32, len: f32, f: f32, to: f32, attack: f32, decay: f32, gain: f32) {
        // A falling pitch that settles quickly as the membrane relaxes.
        let mut phase = 0.;
        let vel = (to - f) * TAU / SR as f32;
        self.add(at, len, |t, _| {
            let x = gain * unit(t / attack.max(0.0001)) * (-t / decay).exp() * f32::sin(phase);
            phase += TAU * f / SR as f32 + vel * (1. - (-5. * t / len).exp());
            x
        });
    }
    /// Noise between two moving one-pole filters.
    pub fn air(&mut self, at: f32, len: f32, lo: f32, hi: f32, attack: f32, decay: f32, gain: f32) {
        let (mut a, mut b, mut c) = (0., 0., 0.);
        let k = 1. - (-TAU * hi / SR as f32).exp();
        let h = 1. - (-TAU * lo / SR as f32).exp();
        let norm = gain * (0.6 / k).sqrt();
        self.add(at, len, |t, rng| {
            let w = rng.range(-1., 1.);
            a += k * (w - a);
            b += k * (a - b);
            c += h * (b - c);
            norm * (b - c) * unit(t / attack.max(0.0001)) * (-t / decay).exp()
        });
    }
    pub fn wood(&mut self, at: f32, f: f32, len: f32, gain: f32) {
        self.air(at, 0.042, 950., 5100., 0.001, 0.008, 0.18 * gain);
        for (k, amp, d) in [
            (1., 1., 0.23),
            (2.01, 0.27, 0.15),
            (3.92, 0.19, 0.087),
            (6.45, 0.08, 0.045),
        ] {
            self.tone(at, len, f * k * 1.008, f * k, 0.0017, len * d, gain * amp);
        }
    }
    pub fn shell(&mut self, at: f32, f: f32, len: f32, gain: f32) {
        for (k, amp, d) in [
            (1., 1., 0.18),
            (1.49, 0.62, 0.16),
            (2.61, 0.4, 0.1),
            (4.78, 0.14, 0.08),
        ] {
            self.tone(at, len, k * f * 1.08, k * f, 0.0009, len * d, gain * amp);
        }
        self.air(at, len * 0.5, 350., 2300., 0.001, len * 0.052, gain * 0.66);
    }
    pub fn bell(&mut self, at: f32, f: f32, len: f32, gain: f32) {
        for (k, amp, d) in [
            (1., 0.78, 0.28),
            (1.004, 0.24, 0.33),
            (2.7, 0.16, 0.13),
            (4.09, 0.09, 0.08),
            (5.4, 0.04, 0.04),
        ] {
            if k * f < 9300. {
                self.tone(at, len, f * k, f * k, 0.003, len * d, amp * gain)
            }
        }
    }
    pub fn string(&mut self, at: f32, f: f32, len: f32, gain: f32) {
        // A plucked delay line with frequency-dependent losses.
        let n = (SR as f32 / f - 0.5).round().max(2.) as usize;
        let mut ring: Vec<_> = (0..n)
            .map(|i| self.rng.range(-0.26, 0.26) + (TAU * i as f32 / n as f32).sin())
            .collect();
        let mut i = 0;
        self.add(at, len, |t, _| {
            let v = ring[i];
            let j = (i + 1) % n;
            ring[i] = 0.498 * (v + ring[j]);
            i = j;
            v * gain * unit(t * 450.) * (-2.3 * t / len).exp()
        });
    }
    pub fn drum(&mut self, at: f32, f: f32, gain: f32) {
        self.tone(at, 0.44, f * 2.6, f, 0.001, 0.088, gain);
        self.tone(at, 0.24, f * 3., f * 1.57, 0.001, 0.045, gain * 0.42);
        self.air(at, 0.10, 220., 2000., 0.001, 0.017, gain * 0.58);
    }
    pub fn grains(&mut self, at: f32, len: f32, f: f32, n: usize, gain: f32) {
        for _ in 0..n {
            let a = self.rng.next();
            let start = at + a * a * len;
            let pitch = f * self.rng.range(0.65, 1.45);
            let strength = gain * self.rng.range(0.4, 1.) * (1. - 0.73 * a);
            self.air(start, 0.09, pitch * 0.35, pitch * 2., 0.001, 0.01, strength);
            self.tone(
                start,
                0.06,
                pitch * 0.97,
                pitch,
                0.0006,
                0.006,
                strength * 0.41,
            )
        }
    }
    pub fn chord(&mut self, at: f32, notes: &[i32], step: f32, len: f32, gain: f32) {
        for (i, &key) in notes.iter().enumerate() {
            let t = at + i as f32 * step;
            self.wood(t, hz(key), len * 0.72, gain);
            self.bell(t + 0.006, hz(key) * 2., len, gain * 0.27);
        }
    }
    pub fn finish(&mut self, level: f32) {
        // Short, quiet early reflections and fades on the ends.
        for (dt, amp) in [(0.028, 0.108), (0.047, 0.069), (0.072, 0.042)] {
            let d = samples(dt);
            for i in (d..self.data.len()).rev() {
                self.data[i] += self.data[i - d] * amp
            }
        }
        let n = self.data.len();
        for (i, x) in self.data.iter_mut().enumerate() {
            *x *= unit((n - 1 - i) as f32 / 285.) * unit(i as f32 / 13.)
        }
        let scale = level / peak(&self.data);
        for x in &mut self.data {
            *x *= scale
        }
    }
}

/// A circular stereo bus. Let notes and room tails spill past the downbeat.
pub struct Loop {
    pub data: Vec<f32>,
    pub beat: f32,
}
impl Loop {
    pub fn new(bpm: f32, bars: usize) -> Self {
        let beat = 60. / bpm;
        Self {
            data: vec![0.; samples(beat * bars as f32 * 4.) * 2],
            beat,
        }
    }
    pub fn place(&mut self, beat: f32, pan_at: f32, gain: f32, sound: &Sound) {
        let n = self.data.len() / 2;
        let start = samples(beat * self.beat);
        let lr = pan(pan_at);
        for (i, &sample) in sound.data.iter().enumerate() {
            let index = (i + start) % n * 2;
            for c in 0..2 {
                self.data[index + c] += sample * lr[c] * gain
            }
        }
    }
    pub fn room(&mut self, amount: f32) {
        let n = self.data.len();
        for (d, k) in [
            (0.047, 0.18),
            (0.078, 0.12),
            (0.117, 0.097),
            (0.181, 0.074),
            (0.293, 0.052),
        ] {
            let shift = samples(d) * 2;
            let old = self.data.clone();
            for i in 0..n {
                self.data[i] += amount * k * old[((i ^ 1) + n - shift) % n];
            }
        }
    }
    pub fn master(&mut self, level: f32) {
        let rms = (self.data.iter().map(|x| (*x as f64).powi(2)).sum::<f64>()
            / self.data.len() as f64)
            .sqrt() as f32;
        let gain = (level / rms.max(0.0001)).min(0.93 / peak(&self.data));
        for x in &mut self.data {
            *x *= gain
        }
    }
}
