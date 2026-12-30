//! Small Windows sink for the same stereo blocks used by the offline recorder.
//! The queue and all native resources stay on one thread. No system mixer APIs.
use std::{
    collections::VecDeque,
    sync::mpsc::{SyncSender, sync_channel},
    thread,
    time::{Duration, Instant},
};
#[repr(C)]
struct Format {
    encoding: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    block: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut i16,
    bytes: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: usize,
    reserved: usize,
}
#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(
        out: *mut usize,
        device: u32,
        format: *const Format,
        callback: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(device: usize, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(device: usize, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(device: usize, header: *mut Header, size: u32) -> u32;
    fn waveOutReset(device: usize) -> u32;
    fn waveOutClose(device: usize) -> u32;
}
const SIZE: u32 = std::mem::size_of::<Header>() as u32;
const QUEUED: usize = 5;
const STILL_PLAYING: u32 = 33; // WAVERR_STILLPLAYING
struct Packet {
    header: Box<std::cell::UnsafeCell<Header>>,
    _samples: Vec<i16>,
}
impl Packet {
    fn new(mut pcm: Vec<i16>) -> Self {
        let header = Box::new(std::cell::UnsafeCell::new(Header {
            data: pcm.as_mut_ptr(),
            bytes: (pcm.len() * 2) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: 0,
            reserved: 0,
        }));
        Self {
            header,
            _samples: pcm,
        }
    }
}

fn submit(dev: usize, queue: &mut VecDeque<Packet>, pcm: Vec<i16>) -> bool {
    let start = Instant::now();
    while let Some(front) = queue.front() {
        // SAFETY: the device and both allocations stay alive until unprepare.
        let status = unsafe { waveOutUnprepareHeader(dev, front.header.get(), SIZE) };
        match status {
            0 => {
                queue.pop_front();
            }
            STILL_PLAYING if queue.len() < QUEUED => break,
            STILL_PLAYING if start.elapsed() < Duration::from_millis(500) => {
                thread::sleep(Duration::from_millis(2));
            }
            _ => return false,
        }
    }
    let packet = Packet::new(pcm);
    let header = packet.header.get();
    // SAFETY: neither allocation moves between prepare and unprepare, even
    // if writing fails. The queue owns every successfully prepared header.
    if unsafe { waveOutPrepareHeader(dev, header, SIZE) } != 0 {
        return false;
    }
    let result = unsafe { waveOutWrite(dev, header, SIZE) };
    queue.push_back(packet);
    result == 0
}

fn close(dev: usize, queue: &mut VecDeque<Packet>) {
    // SAFETY: reset stops this stream only. Do not free a buffer the driver
    // may still own, even when unplugging a device caused the failure.
    unsafe {
        waveOutReset(dev);
    }
    for packet in queue.drain(..) {
        if unsafe { waveOutUnprepareHeader(dev, packet.header.get(), SIZE) } != 0 {
            std::mem::forget(packet);
        }
    }
    unsafe {
        waveOutClose(dev);
    }
}

pub fn connect() -> Option<SyncSender<Vec<i16>>> {
    let (tx, rx) = sync_channel::<Vec<i16>>(QUEUED);
    thread::Builder::new()
        .name("Stereo output".into())
        .spawn(move || {
            let rate = super::RATE;
            let fmt = Format {
                encoding: 1,
                channels: 2,
                rate,
                bytes_per_second: rate * 4,
                block: 4,
                bits: 16,
                extra: 0,
            };
            let mut device = None;
            let mut retry = Instant::now();
            let mut queue = VecDeque::<Packet>::new();
            while let Ok(pcm) = rx.recv() {
                // Consume stale blocks during an outage. Reconnection should
                // start at the current frame, never play back the missed turn.
                if pcm.is_empty() || Instant::now() < retry {
                    continue;
                }
                let dev = if let Some(dev) = device {
                    dev
                } else {
                    let mut dev = 0usize;
                    // SAFETY: WAVE_MAPPER with PCM WAVEFORMATEX and no callback.
                    if unsafe { waveOutOpen(&mut dev, u32::MAX, &fmt, 0, 0, 0) } != 0 {
                        retry = Instant::now() + Duration::from_secs(1);
                        continue;
                    }
                    device = Some(dev);
                    dev
                };
                if !submit(dev, &mut queue, pcm) {
                    close(dev, &mut queue);
                    device = None;
                    retry = Instant::now() + Duration::from_secs(1);
                }
            }
            if let Some(dev) = device {
                close(dev, &mut queue);
            }
        })
        .ok()?;
    Some(tx)
}
