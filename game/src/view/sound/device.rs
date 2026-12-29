//! Small Windows sink for the same stereo blocks used by the offline recorder.
//! The queue and all native resources stay on one thread. No system mixer APIs.
use std::{
    collections::VecDeque,
    sync::mpsc::{SyncSender, sync_channel},
    thread,
    time::Duration,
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
pub fn connect() -> Option<SyncSender<Vec<i16>>> {
    let (tx, rx) = sync_channel::<Vec<i16>>(5);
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
            let mut dev = 0usize;
            // SAFETY: use WAVE_MAPPER with a PCM WAVEFORMATEX, no callback, and a
            // valid pointer for the returned handle. No native callback into Rust.
            if unsafe { waveOutOpen(&mut dev, u32::MAX, &fmt, 0, 0, 0) } != 0 {
                return;
            }
            let mut queue = VecDeque::<Packet>::new();
            while let Ok(pcm) = rx.recv() {
                if pcm.is_empty() {
                    continue;
                }
                // Unprepare is the ownership fence. Keep the header and sample
                // allocations pinned until the driver has finished this buffer.
                while let Some(front) = queue.front_mut() {
                    // SAFETY: dev is open and queued buffers remain allocated.
                    if unsafe { waveOutUnprepareHeader(dev, front.header.get(), SIZE) } == 0 {
                        queue.pop_front();
                    } else if queue.len() < 5 {
                        break;
                    } else {
                        thread::sleep(Duration::from_millis(1));
                    }
                }
                let packet = Packet::new(pcm);
                let header = packet.header.get();
                // SAFETY: both allocations are owned by the packet. Neither Vec
                // nor Box reallocates between prepare and successful unprepare.
                if unsafe { waveOutPrepareHeader(dev, header, SIZE) } != 0 {
                    break;
                }
                let result = unsafe { waveOutWrite(dev, header, SIZE) };
                queue.push_back(packet);
                if result != 0 {
                    break;
                }
            }
            // SAFETY: reset stops this stream only. The remaining packets are
            // kept alive until unprepare, even on an error or early close.
            unsafe {
                waveOutReset(dev);
            }
            for packet in queue {
                if unsafe { waveOutUnprepareHeader(dev, packet.header.get(), SIZE) } != 0 {
                    std::mem::forget(packet);
                }
            }
            unsafe {
                waveOutClose(dev);
            }
        })
        .ok()?;
    Some(tx)
}
