use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Device, Host, SampleFormat, Stream, StreamConfig};

use crate::dsp::chain::{DspChain, SharedDspState};

const RING_CAP: usize = 4096;
const RING_MASK: usize = RING_CAP - 1;

static OUTPUT_GEN: AtomicU64 = AtomicU64::new(1);
static PREFERRED_OUTPUT: OnceLock<Mutex<String>> = OnceLock::new();

fn preferred_output_slot() -> &'static Mutex<String> {
    PREFERRED_OUTPUT.get_or_init(|| Mutex::new(String::new()))
}

pub fn sanitize_quantum_frames(frames: u32) -> u32 {
    match frames {
        256 | 512 | 1024 => frames,
        _ => 512,
    }
}

fn is_virtual_cable_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("cable input")
        || lower.contains("cable output")
        || lower.contains("vb-audio")
        || lower.contains("virtual cable")
}

fn is_virtual_capture_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("cable output")
        || lower.contains("vb-audio")
        || lower.contains("virtual cable")
        || lower.contains("voicemeeter")
}

pub fn list_windows_outputs() -> (Vec<(String, String)>, String) {
    let host = cpal::default_host();
    let mut all_devs = Vec::new();
    let mut physical_devs = Vec::new();

    if let Ok(devices) = host.output_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                all_devs.push((name.clone(), name.clone()));
                if !is_virtual_cable_name(&name) {
                    physical_devs.push((name.clone(), name));
                }
            }
        }
    }

    let list = if physical_devs.is_empty() {
        all_devs
    } else {
        physical_devs
    };

    let pref = preferred_output_slot().lock().unwrap().clone();
    let active = if !pref.is_empty() && list.iter().any(|(n, _)| n == &pref) {
        pref
    } else if let Some(def) = host.default_output_device().and_then(|d| d.name().ok()) {
        if list.iter().any(|(n, _)| n == &def) {
            def
        } else {
            list.first().map(|(n, _)| n.clone()).unwrap_or_default()
        }
    } else {
        list.first().map(|(n, _)| n.clone()).unwrap_or_default()
    };

    (list, active)
}

pub fn select_windows_output(name: String) {
    *preferred_output_slot().lock().unwrap() = name;
    OUTPUT_GEN.fetch_add(1, Ordering::SeqCst);
}

struct FrameRingBuffer {
    slots: Box<[AtomicU32]>,
    write_idx: AtomicUsize,
    read_idx: AtomicUsize,
}

impl FrameRingBuffer {
    fn new() -> Self {
        let mut v = Vec::with_capacity(RING_CAP * 8);
        for _ in 0..(RING_CAP * 8) {
            v.push(AtomicU32::new(0));
        }
        Self {
            slots: v.into_boxed_slice(),
            write_idx: AtomicUsize::new(0),
            read_idx: AtomicUsize::new(0),
        }
    }

    #[inline]
    fn push_frame(&self, frame: &[f32; 8]) {
        let w = self.write_idx.load(Ordering::Relaxed);
        let r = self.read_idx.load(Ordering::Acquire);
        if w.wrapping_sub(r) >= RING_CAP {
            return;
        }
        let base = (w & RING_MASK) * 8;
        for i in 0..8 {
            self.slots[base + i].store(frame[i].to_bits(), Ordering::Relaxed);
        }
        self.write_idx.store(w.wrapping_add(1), Ordering::Release);
    }

    #[inline]
    fn pop_frame(&self) -> Option<[f32; 8]> {
        let r = self.read_idx.load(Ordering::Relaxed);
        let w = self.write_idx.load(Ordering::Acquire);
        if r == w {
            return None;
        }
        let base = (r & RING_MASK) * 8;
        let mut out = [0.0_f32; 8];
        for i in 0..8 {
            out[i] = f32::from_bits(self.slots[base + i].load(Ordering::Relaxed));
        }
        self.read_idx.store(r.wrapping_add(1), Ordering::Release);
        Some(out)
    }
}

fn pick_output_device(host: &Host) -> Option<Device> {
    let pref = preferred_output_slot().lock().unwrap().clone();
    if !pref.is_empty() {
        if let Ok(devices) = host.output_devices() {
            for dev in devices {
                if dev.name().ok().as_deref() == Some(pref.as_str()) {
                    return Some(dev);
                }
            }
        }
    }
    if let Some(def) = host.default_output_device() {
        if let Ok(name) = def.name() {
            if !is_virtual_cable_name(&name) {
                return Some(def);
            }
        }
    }
    if let Ok(devices) = host.output_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                if !is_virtual_cable_name(&name) {
                    return Some(dev);
                }
            }
        }
    }
    host.default_output_device()
}

fn pick_virtual_input_device(host: &Host) -> Option<Device> {
    let devices = host.input_devices().ok()?;
    for dev in devices {
        if let Ok(name) = dev.name() {
            if is_virtual_capture_name(&name) {
                return Some(dev);
            }
        }
    }
    None
}

#[inline]
fn map_slice_to_71(slice: &[f32]) -> [f32; 8] {
    let mut f = [0.0_f32; 8];
    match slice.len() {
        0 => {}
        1 => {
            f[0] = slice[0];
            f[1] = slice[0];
        }
        2 => {
            f[0] = slice[0];
            f[1] = slice[1];
        }
        6 => {
            f[0] = slice[0];
            f[1] = slice[1];
            f[2] = slice[2];
            f[3] = slice[3];
            f[4] = slice[4];
            f[5] = slice[5];
        }
        n => {
            let take = n.min(8);
            f[..take].copy_from_slice(&slice[..take]);
        }
    }
    f
}

fn build_input_stream(
    dev: &Device,
    target_sr: u32,
    quantum: u32,
    ring: Arc<FrameRingBuffer>,
) -> Option<Stream> {
    let supported = dev.default_input_config().ok()?;
    let format = supported.sample_format();
    let channels = supported.channels() as usize;
    let mut cfg: StreamConfig = supported.into();
    if cfg.sample_rate.0 != target_sr {
        if let Ok(ranges) = dev.supported_input_configs() {
            for r in ranges {
                if r.channels() as usize == channels
                    && r.sample_format() == format
                    && r.min_sample_rate().0 <= target_sr
                    && r.max_sample_rate().0 >= target_sr
                {
                    cfg = r.with_sample_rate(cpal::SampleRate(target_sr)).into();
                    break;
                }
            }
        }
    }

    let try_build = |buf_size: BufferSize| -> Result<Stream, cpal::BuildStreamError> {
        let mut c = cfg.clone();
        c.buffer_size = buf_size;
        let rb = ring.clone();
        let err_fn = |err| eprintln!("[CARNOTAURUS WIN] Error en entrada WASAPI: {}", err);
        match format {
            SampleFormat::F32 => dev.build_input_stream(
                &c,
                move |data: &[f32], _| {
                    for chunk in data.chunks_exact(channels) {
                        rb.push_frame(&map_slice_to_71(chunk));
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => dev.build_input_stream(
                &c,
                move |data: &[i16], _| {
                    let mut tmp = [0.0_f32; 8];
                    for chunk in data.chunks_exact(channels) {
                        let take = channels.min(8);
                        for i in 0..take {
                            tmp[i] = chunk[i] as f32 / 32768.0;
                        }
                        rb.push_frame(&map_slice_to_71(&tmp[..take]));
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => dev.build_input_stream(
                &c,
                move |data: &[u16], _| {
                    let mut tmp = [0.0_f32; 8];
                    for chunk in data.chunks_exact(channels) {
                        let take = channels.min(8);
                        for i in 0..take {
                            tmp[i] = (chunk[i] as f32 - 32768.0) / 32768.0;
                        }
                        rb.push_frame(&map_slice_to_71(&tmp[..take]));
                    }
                },
                err_fn,
                None,
            ),
            _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
        }
    };

    let stream = try_build(BufferSize::Fixed(quantum))
        .or_else(|_| try_build(BufferSize::Default))
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}

fn build_output_stream(
    dev: &Device,
    quantum: u32,
    shared: Arc<SharedDspState>,
    ring: Arc<FrameRingBuffer>,
) -> Option<(Stream, u32)> {
    let supported = dev.default_output_config().ok()?;
    let format = supported.sample_format();
    let channels = supported.channels() as usize;
    let sr = supported.sample_rate().0;
    let cfg: StreamConfig = supported.into();

    let try_build = |buf_size: BufferSize| -> Result<Stream, cpal::BuildStreamError> {
        let mut c = cfg.clone();
        c.buffer_size = buf_size;
        let sh = shared.clone();
        let rb = ring.clone();
        let mut dsp = DspChain::new(sr as f32);
        let err_fn = |err| eprintln!("[CARNOTAURUS WIN] Error en salida WASAPI: {}", err);

        match format {
            SampleFormat::F32 => dev.build_output_stream(
                &c,
                move |data: &mut [f32], _| {
                    dsp.sync_if_needed(&sh);
                    let mut peak = 0.0_f32;
                    let mut clipped = false;
                    for chunk in data.chunks_exact_mut(channels) {
                        let incoming = rb.pop_frame().unwrap_or([0.0_f32; 8]);
                        let (l, r) = dsp.process_frame(&incoming);
                        let p = l.abs().max(r.abs());
                        if p > peak { peak = p; }
                        if p >= 0.995 { clipped = true; }
                        if channels == 1 {
                            chunk[0] = 0.5 * (l + r);
                        } else {
                            chunk[0] = l;
                            chunk[1] = r;
                            for extra in chunk.iter_mut().skip(2) {
                                *extra = 0.0;
                            }
                        }
                    }
                    sh.report_meter(peak, clipped);
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => dev.build_output_stream(
                &c,
                move |data: &mut [i16], _| {
                    dsp.sync_if_needed(&sh);
                    let mut peak = 0.0_f32;
                    let mut clipped = false;
                    for chunk in data.chunks_exact_mut(channels) {
                        let incoming = rb.pop_frame().unwrap_or([0.0_f32; 8]);
                        let (l, r) = dsp.process_frame(&incoming);
                        let p = l.abs().max(r.abs());
                        if p > peak { peak = p; }
                        if p >= 0.995 { clipped = true; }
                        if channels == 1 {
                            chunk[0] = ((0.5 * (l + r)).clamp(-1.0, 1.0) * 32767.0) as i16;
                        } else {
                            chunk[0] = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
                            chunk[1] = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
                            for extra in chunk.iter_mut().skip(2) {
                                *extra = 0;
                            }
                        }
                    }
                    sh.report_meter(peak, clipped);
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => dev.build_output_stream(
                &c,
                move |data: &mut [u16], _| {
                    dsp.sync_if_needed(&sh);
                    let mut peak = 0.0_f32;
                    let mut clipped = false;
                    for chunk in data.chunks_exact_mut(channels) {
                        let incoming = rb.pop_frame().unwrap_or([0.0_f32; 8]);
                        let (l, r) = dsp.process_frame(&incoming);
                        let p = l.abs().max(r.abs());
                        if p > peak { peak = p; }
                        if p >= 0.995 { clipped = true; }
                        if channels == 1 {
                            chunk[0] = (((0.5 * (l + r)).clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u16;
                        } else {
                            chunk[0] = ((l.clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u16;
                            chunk[1] = ((r.clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u16;
                            for extra in chunk.iter_mut().skip(2) {
                                *extra = 32768;
                            }
                        }
                    }
                    sh.report_meter(peak, clipped);
                },
                err_fn,
                None,
            ),
            _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
        }
    };

    let stream = try_build(BufferSize::Fixed(quantum))
        .or_else(|_| try_build(BufferSize::Default))
        .ok()?;
    stream.play().ok()?;
    Some((stream, sr))
}

pub struct AudioEngineHandle {
    stop_flag: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl AudioEngineHandle {
    pub fn start(shared: Arc<SharedDspState>) -> Self {
        Self::start_with_quantum(shared, 512)
    }

    pub fn start_with_quantum(shared: Arc<SharedDspState>, quantum_frames: u32) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_bg = stop_flag.clone();
        let q = sanitize_quantum_frames(quantum_frames);

        let handle = thread::spawn(move || {
            let host = cpal::default_host();
            let mut active_gen = 0_u64;
            let mut out_stream: Option<Stream> = None;
            let mut in_stream: Option<Stream> = None;
            let mut retry_ticks = 0_u32;

            while !stop_bg.load(Ordering::Relaxed) {
                let cur_gen = OUTPUT_GEN.load(Ordering::Relaxed);
                let need_rebuild = cur_gen != active_gen
                    || (out_stream.is_none() && retry_ticks % 20 == 0);

                if need_rebuild {
                    in_stream = None;
                    out_stream = None;
                    active_gen = cur_gen;

                    if let Some(out_dev) = pick_output_device(&host) {
                        let ring = Arc::new(FrameRingBuffer::new());
                        if let Some((os, sr)) = build_output_stream(&out_dev, q, shared.clone(), ring.clone()) {
                            if let Some(in_dev) = pick_virtual_input_device(&host) {
                                in_stream = build_input_stream(&in_dev, sr, q, ring);
                            }
                            out_stream = Some(os);
                        }
                    }
                } else if out_stream.is_some() && in_stream.is_none() && retry_ticks % 40 == 0 {
                    // Reintenta detectar VB-CABLE si el usuario lo instala con la app abierta
                    if pick_virtual_input_device(&host).is_some() {
                        OUTPUT_GEN.fetch_add(1, Ordering::Relaxed);
                    }
                }

                retry_ticks = retry_ticks.wrapping_add(1);
                thread::sleep(Duration::from_millis(100));
            }

            drop(in_stream);
            drop(out_stream);
        });

        Self {
            stop_flag,
            thread: Some(handle),
        }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for AudioEngineHandle {
    fn drop(&mut self) {
        self.stop();
    }
}
