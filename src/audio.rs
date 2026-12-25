use std::f32::consts::TAU;

const SAMPLE_RATE: u32 = 44100;

struct SimpleRng(u32);
impl SimpleRng {
    fn next_signed(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0
    }
}

pub fn synth_footstep() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.08) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = 96.0 * (1.0 - t * 6.5).max(0.35);
        ph += TAU * freq / SAMPLE_RATE as f32;
        let env = (1.0 - i as f32 / n as f32).powi(2) * 0.14;
        out.push(ph.sin() * env);
    }
    out
}

pub fn synth_lever() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.18) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = 175.0 + (58.0 - 175.0) * (t / 0.18).min(1.0);
        ph += TAU * freq / SAMPLE_RATE as f32;
        let env = (1.0 - i as f32 / n as f32).powi(2) * 0.24;
        let wave = (ph.sin() + (ph * 2.0).sin() * 0.35) * 0.7;
        out.push(wave * env);
    }
    out
}

pub fn synth_valve(open: bool) -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.42) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = SimpleRng(if open { 12345 } else { 54321 });
    let mut ph = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let creak = if t < 0.18 {
            let f = if open { 190.0 + t * 700.0 } else { 280.0 - t * 650.0 };
            ph += TAU * f / SAMPLE_RATE as f32;
            ph.sin().signum() * 0.08 * (1.0 - t / 0.18)
        } else {
            0.0
        };
        let env_hiss = (t * 25.0).min(1.0) * (1.0 - i as f32 / n as f32).powi(2);
        let hiss = rng.next_signed() * 0.12 * env_hiss;
        out.push((creak + hiss).clamp(-0.9, 0.9));
    }
    out
}

pub fn synth_steam_hiss() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.65) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = SimpleRng(9991);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (t * 20.0).min(1.0) * (1.0 - i as f32 / n as f32).powi(2) * 0.16;
        out.push(rng.next_signed() * env);
    }
    out
}

pub fn synth_ratchet() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.16) as usize;
    let mut out = vec![0.0; n];
    for c in 0..3 {
        let start = (c as f32 * 0.045 * SAMPLE_RATE as f32) as usize;
        let len = (0.032 * SAMPLE_RATE as f32) as usize;
        let mut ph = 0.0_f32;
        for j in 0..len {
            if start + j >= n {
                break;
            }
            let frac = j as f32 / len as f32;
            let f = (640.0 - c as f32 * 80.0) * (1.0 - frac * 0.65);
            ph += TAU * f / SAMPLE_RATE as f32;
            out[start + j] += ph.sin() * (1.0 - frac).powi(2) * 0.18;
        }
    }
    out
}

pub fn synth_organ_note(freq: f32, duration: f32) -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.045).min(1.0);
        let release = ((duration - t) / (duration * 0.35)).clamp(0.0, 1.0);
        let env = attack * release;
        let w1 = (TAU * freq * t).sin() * 0.28;
        let w2 = (TAU * freq * 2.0 * t).sin() * 0.14;
        let w3 = (TAU * freq * 3.0 * t).sin() * 0.06;
        out.push((w1 + w2 + w3) * env);
    }
    out
}

pub fn synth_arpeggio(freqs: &[f32], step_sec: f32, note_dur: f32) -> Vec<f32> {
    let total_sec = freqs.len() as f32 * step_sec + note_dur;
    let n = (SAMPLE_RATE as f32 * total_sec) as usize;
    let mut out = vec![0.0; n];
    for (idx, &f) in freqs.iter().enumerate() {
        let start = (idx as f32 * step_sec * SAMPLE_RATE as f32) as usize;
        let note = synth_organ_note(f, note_dur);
        for (j, &s) in note.iter().enumerate() {
            if start + j < n {
                out[start + j] = (out[start + j] + s * 0.85).clamp(-0.95, 0.95);
            }
        }
    }
    out
}

pub fn synth_bridge_rumble() -> Vec<f32> {
    let dur = 2.4_f32;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = SimpleRng(777);
    let mut ph = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let f = 52.0 - t * 6.0;
        ph += TAU * f / SAMPLE_RATE as f32;
        let env = (t / 0.25).min(1.0) * ((dur - t) / 0.8).clamp(0.0, 1.0);
        out.push((ph.sin() * 0.26 + rng.next_signed() * 0.08) * env);
    }
    out
}

pub fn synth_error_clunk() -> Vec<f32> {
    let dur = 0.24_f32;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let f = 110.0 - (t / dur) * 44.0;
        ph += TAU * f / SAMPLE_RATE as f32;
        let env = (1.0 - t / dur).powi(2) * 0.22;
        out.push(ph.sin().clamp(-0.8, 0.8) * env);
    }
    out
}

pub struct AudioEngine {
    pub muted: bool,
    #[cfg(not(target_arch = "wasm32"))]
    _stream: Option<rodio::OutputStream>,
    #[cfg(not(target_arch = "wasm32"))]
    handle: Option<rodio::OutputStreamHandle>,
    #[cfg(target_arch = "wasm32")]
    ctx: Option<web_sys::AudioContext>,
}

impl AudioEngine {
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match rodio::OutputStream::try_default() {
                Ok((stream, handle)) => Self {
                    muted: false,
                    _stream: Some(stream),
                    handle: Some(handle),
                },
                Err(e) => {
                    log::warn!("Audio disabled (no output device): {e}");
                    Self {
                        muted: false,
                        _stream: None,
                        handle: None,
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                muted: false,
                ctx: None,
            }
        }
    }

    pub fn unlock(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            if self.ctx.is_none() {
                if let Ok(ctx) = web_sys::AudioContext::new() {
                    self.ctx = Some(ctx);
                }
            }
            if let Some(ctx) = &self.ctx {
                let _ = ctx.resume();
            }
        }
    }

    pub fn play_samples(&mut self, samples: Vec<f32>) {
        if self.muted || samples.is_empty() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(handle) = &self.handle {
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    sink.set_volume(0.65);
                    sink.append(rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, samples));
                    sink.detach();
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.unlock();
            if let Some(ctx) = &self.ctx {
                if let Ok(buf) = ctx.create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32) {
                    let _ = buf.copy_to_channel(&samples, 0);
                    if let Ok(src) = ctx.create_buffer_source() {
                        src.set_buffer(Some(&buf));
                        if let Ok(gain) = ctx.create_gain() {
                            gain.gain().set_value(0.65);
                            let _ = src.connect_with_audio_node(&gain);
                            let _ = gain.connect_with_audio_node(&ctx.destination());
                            let _ = src.start();
                        }
                    }
                }
            }
        }
    }

    pub fn play_footstep(&mut self) { self.play_samples(synth_footstep()); }
    pub fn play_lever(&mut self) { self.play_samples(synth_lever()); }
    pub fn play_valve(&mut self, open: bool) { self.play_samples(synth_valve(open)); }
    pub fn play_steam(&mut self) { self.play_samples(synth_steam_hiss()); }
    pub fn play_ratchet(&mut self) { self.play_samples(synth_ratchet()); }
    pub fn play_organ(&mut self, freq: f32, dur: f32) { self.play_samples(synth_organ_note(freq, dur)); }
    pub fn play_page(&mut self) { self.play_samples(synth_arpeggio(&[523.25, 659.25], 0.09, 0.32)); }
    pub fn play_surge(&mut self) { self.play_samples(synth_arpeggio(&[196.0, 246.94, 293.66, 392.0, 493.88], 0.11, 0.75)); }
    pub fn play_bridge(&mut self) { self.play_samples(synth_bridge_rumble()); }
    pub fn play_error(&mut self) { self.play_samples(synth_error_clunk()); }
    pub fn play_finale(&mut self) { self.play_samples(synth_arpeggio(&[130.81, 196.0, 261.63, 329.63, 392.0, 523.25], 0.14, 2.2)); }
}
