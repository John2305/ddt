//! Write a stereo mix against a 60 Hz cue sheet, without a sound device.
use crate::synth::*;
use std::{collections::BTreeMap, path::Path};

fn read(dir: &Path, key: &str) -> (usize, Vec<f32>) {
    assert!(key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let bytes = std::fs::read(dir.join(format!("{key}.wav"))).expect(key);
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(&bytes[36..40], b"data");
    assert_eq!(&bytes[24..28], &(SR as u32).to_le_bytes());
    assert_eq!(&bytes[34..36], &16u16.to_le_bytes());
    let channels = bytes[22] as usize;
    assert!(matches!(channels, 1 | 2));
    let data = bytes[44..]
        .chunks_exact(2)
        .map(|a| i16::from_le_bytes([a[0], a[1]]) as f32 / 32768.)
        .collect();
    (channels, data)
}

// A linear rate sweep consumes the source at the mean of both rates.
fn duration(length: usize, rate: f32, end: f32) -> usize {
    assert!(rate.is_finite() && end.is_finite() && rate > 0. && end > 0.);
    (2. * length as f64 / (rate as f64 + end as f64)).ceil() as usize
}
pub fn print(dir: &Path, sheet: &Path, out: &Path, frames: usize) {
    let text = std::fs::read_to_string(sheet).unwrap();
    let mut mix = vec![0.; frames * SR / 60 * 2];
    let mut bank = BTreeMap::new();
    for line in text.lines() {
        let a = line
            .split('#')
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        if a.is_empty() {
            continue;
        }
        assert!((4..=9).contains(&a.len()), "{line}");
        let num = |i: usize, d: f32| a.get(i).map(|v| v.parse::<f32>().unwrap()).unwrap_or(d);
        let start = samples(num(0, 0.) / 60.);
        let name = a[1];
        let (ch, pcm) = &*bank.entry(name).or_insert_with(|| read(dir, name));
        let length = pcm.len() / ch;
        let gain = num(2, 1.);
        let x = num(3, 0.);
        let looping = num(4, 0.) > 0.;
        let rate = num(5, 1.);
        let to = num(6, rate);
        let right = num(7, x);
        let release = samples(num(8, 0.) / 60.).max(730) as f32;
        let natural = duration(length, rate, to);
        let n = if looping {
            samples(num(4, 0.) / 60.)
        } else {
            natural
        };
        let mut cursor = 0f64;
        for i in 0..n.min(mix.len().saturating_div(2).saturating_sub(start)) {
            if !looping && cursor >= length as f64 {
                break;
            }
            let t = (i as f32 + 0.5) / n as f32;
            let loc = cursor as usize % length;
            let f = cursor.fract() as f32;
            let level = if looping {
                unit(i as f32 / 520.) * unit((n - i) as f32 / release)
            } else {
                1.
            };
            let lr = if *ch == 1 {
                pan(x + (right - x) * t)
            } else {
                [1.; 2]
            };
            for c in 0..2 {
                let l = pcm[loc * ch + c % ch];
                let h = if !looping && loc + 1 == length {
                    0.
                } else {
                    pcm[(loc + 1) % length * ch + c % ch]
                };
                mix[(start + i) * 2 + c] += (l + (h - l) * f) * gain * level * lr[c];
            }
            cursor += (rate + (to - rate) * t) as f64;
        }
    }
    let len = mix.len();
    for (i, v) in mix.iter_mut().enumerate() {
        *v = (*v * 0.52).tanh() * 0.94 * unit((len - i) as f32 / (0.14 * SR as f32))
    }
    println!("{} frames, peak {:0.3}", frames, peak(&mix));
    wave(out, 2, &mix);
}

#[test]
fn changing_pitch_keeps_one_shots_whole() {
    for (start, stop) in [(1.02, 1.06), (0.97, 0.91), (1.06, 1.18), (1., 1.)] {
        let len = 12345;
        let n = duration(len, start, stop);
        let used = n as f64 * (start as f64 + stop as f64) * 0.5;
        assert!(used >= len as f64 && used < len as f64 + 1.2);
    }
}
