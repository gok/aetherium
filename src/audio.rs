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
    synth_footstep_surface(crate::world::SurfaceKind::SnowStone)
}

pub fn synth_footstep_surface(surface: crate::world::SurfaceKind) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    match surface {
        crate::world::SurfaceKind::Wood => {
            let n = (sr * 0.095) as usize;
            let mut out = Vec::with_capacity(n);
            let mut ph1 = 0.0_f32;
            let mut ph2 = 0.0_f32;
            for i in 0..n {
                let t = i as f32 / sr;
                let frac = i as f32 / n as f32;
                ph1 += TAU * (115.0 * (1.0 - t * 3.5).max(0.55)) / sr;
                ph2 += TAU * (260.0 * (1.0 - t * 5.0).max(0.60)) / sr;
                let env = (t / 0.003).min(1.0) * (1.0 - frac).powf(2.4);
                let click = if t < 0.008 { (1.0 - t / 0.008) * 0.10 } else { 0.0 };
                out.push(((ph1.sin() * 0.58 + ph2.sin() * 0.34) * env * 0.22 + click).clamp(-0.9, 0.9));
            }
            out
        }
        crate::world::SurfaceKind::IronGrate => {
            let n = (sr * 0.14) as usize;
            let mut out = Vec::with_capacity(n);
            let mut ph1 = 0.0_f32;
            let mut ph2 = 0.0_f32;
            let mut ph3 = 0.0_f32;
            for i in 0..n {
                let t = i as f32 / sr;
                ph1 += TAU * 410.0 / sr;
                ph2 += TAU * 675.0 / sr;
                ph3 += TAU * 1120.0 / sr;
                let atk = (t / 0.002).min(1.0);
                let s = ph1.sin() * 0.34 * (-t * 24.0).exp()
                    + ph2.sin() * 0.28 * (-t * 32.0).exp()
                    + ph3.sin() * 0.18 * (-t * 46.0).exp();
                out.push((s * atk * 0.32).clamp(-0.9, 0.9));
            }
            out
        }
        crate::world::SurfaceKind::SnowStone => {
            let n = (sr * 0.105) as usize;
            let mut out = Vec::with_capacity(n);
            let mut rng = SimpleRng(4242);
            let mut ph = 0.0_f32;
            let mut lp = 0.0_f32;
            let mut prev = 0.0_f32;
            for i in 0..n {
                let t = i as f32 / sr;
                let frac = i as f32 / n as f32;
                ph += TAU * (88.0 * (1.0 - t * 6.0).max(0.4)) / sr;
                let thud = ph.sin() * (1.0 - frac).powi(2) * 0.14;
                // Band-shaped winter snow crunch
                let white = rng.next_signed();
                lp += (white - lp) * 0.38;
                let bp = lp - prev;
                prev = lp;
                let env_c = (t / 0.012).min(1.0) * (1.0 - frac).powf(1.8);
                out.push((thud + bp * env_c * 0.22).clamp(-0.9, 0.9));
            }
            out
        }
    }
}

pub fn synth_owl_hoot() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 1.45) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(8821);
    // Tiny brass wind-up click at start
    let click_len = (sr * 0.025) as usize;
    let mut cph = 0.0_f32;
    for (i, s) in buf.iter_mut().take(click_len).enumerate() {
        let t = i as f32 / sr;
        cph += TAU * (980.0 - t * 8000.0).max(300.0) / sr;
        *s += cph.sin() * (1.0 - i as f32 / click_len as f32).powi(2) * 0.14;
    }
    // Two soft gliding woodwind hoots: (start, dur, f0, f1, amp)
    for &(start, dur, f0, f1, amp) in &[
        (0.08_f32, 0.42_f32, 440.0_f32, 392.0_f32, 0.42_f32),
        (0.62_f32, 0.56_f32, 392.0_f32, 349.23_f32, 0.46_f32),
    ] {
        let s_idx = (start * sr) as usize;
        let len = (dur * sr) as usize;
        let mut ph = 0.0_f32;
        for j in 0..len {
            if s_idx + j >= n {
                break;
            }
            let u = j as f32 / len as f32;
            let freq = f0 + (f1 - f0) * (u * u * (3.0 - 2.0 * u));
            ph += TAU * freq / sr;
            let atk = (u / 0.14).min(1.0);
            let rel = ((1.0 - u) / 0.30).min(1.0);
            let env = atk * rel * rel;
            let breath = rng.next_signed() * 0.035;
            let wave = ph.sin() * 0.72 + (ph * 2.0).sin() * 0.16 + breath;
            buf[s_idx + j] += wave * env * amp;
        }
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_harbor_whistle() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 3.65) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(31415);

    // 1. Primary Victorian 3-chime brass steam whistle chord (C3 + G3 + D4), 0.0..1.55s
    let w1_len = (sr * 1.55) as usize;
    let mut ph = [0.0_f32; 3];
    let freqs1 = [130.81_f32, 196.00, 293.66];
    let amps1 = [0.24_f32, 0.20, 0.12];
    let mut lp = 0.0_f32;
    for (i, sample) in buf.iter_mut().take(w1_len).enumerate() {
        let t = i as f32 / sr;
        let u = i as f32 / w1_len as f32;
        let scoop = 0.94 + 0.06 * (t / 0.16).min(1.0);
        let env = (t / 0.09).min(1.0) * ((1.0 - u) / 0.24).clamp(0.0, 1.0).powf(1.4);
        let mut chord = 0.0_f32;
        for c in 0..3 {
            ph[c] += TAU * freqs1[c] * scoop / sr;
            chord += (ph[c].sin() * 0.76 + (ph[c] * 2.0).sin() * 0.18 + (ph[c] * 3.0).sin() * 0.06) * amps1[c];
        }
        let white = rng.next_signed();
        lp += (white - lp) * 0.22;
        let steam = (white - lp * 0.5) * 0.10;
        *sample += (chord + steam) * env;
    }

    // 2. Answering distant low dirigible airship horn (F2 + C3), 1.95..3.35s
    let s2 = (sr * 1.95) as usize;
    let w2_len = (sr * 1.40) as usize;
    let mut ph2 = [0.0_f32; 2];
    let freqs2 = [87.31_f32, 130.81];
    let amps2 = [0.20_f32, 0.12];
    for j in 0..w2_len {
        if s2 + j >= n {
            break;
        }
        let t = j as f32 / sr;
        let u = j as f32 / w2_len as f32;
        let env = (t / 0.18).min(1.0) * ((1.0 - u) / 0.35).clamp(0.0, 1.0).powf(1.6);
        let mut horn = 0.0_f32;
        for c in 0..2 {
            ph2[c] += TAU * freqs2[c] / sr;
            horn += (ph2[c].sin() * 0.80 + (ph2[c] * 2.0).sin() * 0.16) * amps2[c];
        }
        buf[s2 + j] += horn * env;
    }

    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_sleigh_bells() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.95) as usize;
    let mut buf = vec![0.0_f32; n];
    let hits: &[(f32, f32, f32)] = &[
        (0.00, 2349.3, 0.22),
        (0.02, 3136.0, 0.16),
        (0.05, 3951.1, 0.14),
        (0.11, 2637.0, 0.22),
        (0.14, 3520.0, 0.16),
        (0.17, 4698.6, 0.12),
        (0.26, 2793.8, 0.24),
        (0.29, 3729.3, 0.15),
        (0.32, 4186.0, 0.14),
        (0.42, 3136.0, 0.20),
        (0.45, 4434.9, 0.12),
    ];
    for &(st, f, vel) in hits {
        let idx = (st * sr) as usize;
        let len = (0.36 * sr) as usize;
        for j in 0..len {
            if idx + j >= n {
                break;
            }
            let t = j as f32 / sr;
            let env = (t / 0.002).min(1.0) * (-t * 14.0).exp();
            let w = (TAU * f * t).sin() * 0.56
                + (TAU * f * 1.48 * t).sin() * 0.26
                + (TAU * f * 2.13 * t).sin() * 0.18;
            buf[idx + j] += w * env * vel;
        }
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_lantern_toggle(on: bool) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.34) as usize;
    let mut out = vec![0.0_f32; n];
    let mut rng = SimpleRng(if on { 5511 } else { 1155 });
    // Crisp brass latch click
    let c_len = (sr * 0.030) as usize;
    let mut ph = 0.0_f32;
    for (i, s) in out.iter_mut().take(c_len).enumerate() {
        let t = i as f32 / sr;
        let f = if on { 1250.0 } else { 880.0 } * (1.0 - t * 18.0).max(0.5);
        ph += TAU * f / sr;
        *s += ph.sin() * (1.0 - i as f32 / c_len as f32).powi(2) * 0.20;
    }
    // Soft flame whoosh or extinguish puff
    let mut lp = 0.0_f32;
    for (i, s) in out.iter_mut().enumerate().skip((sr * 0.025) as usize) {
        let t = (i as f32 / sr) - 0.025;
        let white = rng.next_signed();
        lp += (white - lp) * if on { 0.16 } else { 0.09 };
        let env = (t / 0.035).min(1.0) * (-t * if on { 9.5 } else { 13.0 }).exp();
        *s = (*s + lp * env * if on { 0.36 } else { 0.24 }).clamp(-0.9, 0.9);
    }
    out
}

pub fn synth_lighthouse_bell() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 3.2) as usize;
    let mut buf = vec![0.0_f32; n];
    let partials: &[(f32, f32, f32)] = &[
        (196.0, 0.36, 1.05),
        (235.2, 0.22, 1.45),
        (294.0, 0.18, 1.85),
        (392.0, 0.16, 2.35),
        (588.0, 0.10, 3.80),
    ];
    for (i, sample) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let atk = (t / 0.006).min(1.0);
        let mut s = 0.0_f32;
        for &(freq, amp, dec) in partials {
            s += (TAU * freq * t).sin() * amp * (-t * dec).exp();
        }
        *sample = s * atk * 0.85;
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_lens_click() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.62) as usize;
    let mut buf = vec![0.0_f32; n];
    let c_len = (sr * 0.032) as usize;
    let mut ph = 0.0_f32;
    for (i, s) in buf.iter_mut().take(c_len).enumerate() {
        let t = i as f32 / sr;
        ph += TAU * (780.0 - t * 9000.0).max(260.0) / sr;
        *s += ph.sin() * (1.0 - i as f32 / c_len as f32).powi(2) * 0.18;
    }
    mix_note(&mut buf, 0.025, 0.22, 1046.5, 0.30, Timbre::MusicBox);
    mix_note(&mut buf, 0.075, 0.28, 1318.5, 0.26, Timbre::MusicBox);
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_relic_chime(idx: usize) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 1.65) as usize;
    let mut buf = vec![0.0_f32; n];
    let base = 60 + (idx as i32 % 5) * 2;
    let intervals = [0, 4, 7, 12];
    for (k, &semi) in intervals.iter().enumerate() {
        mix_note(&mut buf, k as f32 * 0.095, 0.42, midi_freq(base + semi), 0.38, Timbre::MusicBox);
    }
    mix_note(&mut buf, 0.28, 0.65, midi_freq(base + 12), 0.24, Timbre::TubularBells);
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_firework_burst() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 2.25) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(90210);
    // Ascending whistle sweep (0.0..0.55s)
    let w_len = (sr * 0.55) as usize;
    let mut w_ph = 0.0_f32;
    for (i, s) in buf.iter_mut().take(w_len).enumerate() {
        let u = i as f32 / w_len as f32;
        let f = 420.0 + u * u * 1650.0;
        w_ph += TAU * f / sr;
        let env = (u / 0.15).min(1.0) * (1.0 - u).powf(0.8);
        *s += (w_ph.sin() * 0.14 + rng.next_signed() * 0.04) * env;
    }
    // Soft deep starburst boom + crackling shimmer (0.55..2.25s)
    let b_idx = w_len;
    let mut b_ph = 0.0_f32;
    let mut lp = 0.0_f32;
    for (j, s) in buf[b_idx..].iter_mut().enumerate() {
        let t = j as f32 / sr;
        b_ph += TAU * (95.0 * (-t * 3.8).exp() + 36.0) / sr;
        let boom = b_ph.sin() * (-t * 5.2).exp() * 0.44;
        let white = rng.next_signed();
        lp += (white - lp) * 0.08;
        let roar = lp * (-t * 3.4).exp() * 0.55;
        let crackle = if t > 0.12 && rng.next_signed().abs() > 0.965 {
            rng.next_signed() * (-t * 2.1).exp() * 0.30
        } else {
            0.0
        };
        *s += (boom + roar + crackle).clamp(-0.9, 0.9);
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_carol_greensleeves() -> Vec<f32> {
    // "What Child Is This?" — E Minor, 6/8 feel (3 beats/bar), 168 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.95, 64, 0.40),
        (1.0, 1.9, 67, 0.44), (3.0, 0.95, 69, 0.42),
        (4.0, 1.45, 71, 0.46), (5.5, 0.48, 72, 0.38), (6.0, 0.95, 71, 0.44),
        (7.0, 1.9, 69, 0.42), (9.0, 0.95, 66, 0.40),
        (10.0, 1.45, 62, 0.42), (11.5, 0.48, 64, 0.38), (12.0, 0.95, 66, 0.42),
        (13.0, 1.9, 67, 0.44), (15.0, 0.95, 64, 0.42),
        (16.0, 1.45, 64, 0.42), (17.5, 0.48, 63, 0.38), (18.0, 0.95, 64, 0.42),
        (19.0, 1.9, 66, 0.44), (21.0, 0.95, 63, 0.42),
        (22.0, 3.0, 64, 0.48),
    ];
    let organ: &[(f32, f32, i32, f32)] = &[
        (1.0, 2.8, 52, 0.22), (1.0, 2.8, 59, 0.16),
        (4.0, 2.8, 55, 0.22), (4.0, 2.8, 59, 0.16),
        (7.0, 2.8, 50, 0.22), (7.0, 2.8, 57, 0.16),
        (10.0, 2.8, 50, 0.22), (10.0, 2.8, 54, 0.16),
        (13.0, 2.8, 52, 0.22), (13.0, 2.8, 55, 0.16),
        (16.0, 2.8, 48, 0.22), (16.0, 2.8, 52, 0.16),
        (19.0, 2.8, 47, 0.24), (19.0, 2.8, 54, 0.16),
        (22.0, 3.0, 52, 0.26), (22.0, 3.0, 59, 0.18),
    ];
    synth_score(168.0, &[(Timbre::MusicBox, mel), (Timbre::PipeOrgan, organ)])
}

pub fn synth_carol_hark_the_herald() -> Vec<f32> {
    // "Hark! The Herald Angels Sing" — G Major, 4/4, 152 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.95, 62, 0.42), (1.0, 0.95, 67, 0.44), (2.0, 1.45, 67, 0.46), (3.5, 0.48, 66, 0.38),
        (4.0, 0.95, 67, 0.44), (5.0, 0.95, 71, 0.46), (6.0, 0.95, 71, 0.46), (7.0, 0.95, 69, 0.42),
        (8.0, 0.95, 74, 0.48), (9.0, 0.95, 74, 0.46), (10.0, 1.45, 74, 0.48), (11.5, 0.48, 72, 0.40),
        (12.0, 0.95, 71, 0.46), (13.0, 0.95, 69, 0.44), (14.0, 3.0, 71, 0.50),
    ];
    let chords: &[(f32, f32, i32, f32)] = &[
        (0.0, 3.8, 55, 0.22), (0.0, 3.8, 59, 0.16),
        (4.0, 3.8, 55, 0.22), (4.0, 3.8, 62, 0.16),
        (8.0, 3.8, 50, 0.22), (8.0, 3.8, 57, 0.16),
        (12.0, 1.9, 55, 0.22), (12.0, 1.9, 50, 0.16),
        (14.0, 3.0, 55, 0.28), (14.0, 3.0, 59, 0.20), (14.0, 3.0, 62, 0.18),
    ];
    synth_score(152.0, &[(Timbre::TubularBells, mel), (Timbre::PipeOrgan, chords)])
}

/// Seamless 4.0s winter coastal wind + slow rolling harbor surf loop.
pub fn synth_ambient_wind_surf() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let dur = 4.0_f32;
    let n = (sr * dur) as usize;
    let mut raw = vec![0.0_f32; n];
    let mut rng = SimpleRng(7331);
    let mut lp1 = 0.0_f32;
    let mut lp2 = 0.0_f32;
    let mut lp_w = 0.0_f32;
    for (i, sample) in raw.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let ph = TAU * (t / dur);
        let white = rng.next_signed();
        // Low-passed rolling surf swell
        lp1 += (white - lp1) * 0.028;
        lp2 += (lp1 - lp2) * 0.028;
        let surf_mod = 0.58 + 0.42 * (ph).sin();
        // Subtle whistling coastal breeze
        lp_w += (white - lp_w) * 0.14;
        let breeze = (lp_w - lp1) * (0.45 + 0.35 * (ph * 2.0 + 0.9).sin());
        *sample = (lp2 * 1.45 * surf_mod + breeze * 0.26).clamp(-0.85, 0.85);
    }
    // Crossfade end into start for click-free infinite looping
    let xf = (sr * 0.15) as usize;
    let head: Vec<f32> = raw[..xf].to_vec();
    for i in 0..xf {
        let u = i as f32 / xf as f32;
        let j = n - xf + i;
        raw[j] = raw[j] * (1.0 - u) + head[i] * u;
    }
    raw
}

/// Seamless 4.0s distant boiler hearth rumble + delicate brass escapement tick-tock loop.
pub fn synth_ambient_clockwork() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let dur = 4.0_f32;
    let n = (sr * dur) as usize;
    let mut raw = vec![0.0_f32; n];
    let mut rng = SimpleRng(9191);
    let mut lp1 = 0.0_f32;
    let mut lp2 = 0.0_f32;
    for (i, sample) in raw.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let white = rng.next_signed();
        lp1 += (white - lp1) * 0.018;
        lp2 += (lp1 - lp2) * 0.018;
        let hum = (TAU * 55.0 * t).sin() * 0.065 * (0.85 + 0.15 * (TAU * t / dur).sin());
        *sample = (lp2 * 1.25 + hum).clamp(-0.85, 0.85);
    }
    // 8 delicate evenly-spaced brass escapement tick-tocks across 4.0s (seamless!)
    for k in 0..8usize {
        let start = (k as f32 * 0.5 * sr) as usize;
        let tick_len = (0.022 * sr) as usize;
        let f_tick = if k % 2 == 0 { 1480.0_f32 } else { 1180.0_f32 };
        let mut ph = 0.0_f32;
        for j in 0..tick_len {
            let idx = (start + j) % n;
            let u = j as f32 / tick_len as f32;
            ph += TAU * f_tick / sr;
            raw[idx] = (raw[idx] + ph.sin() * (1.0 - u).powi(3) * 0.13).clamp(-0.9, 0.9);
        }
    }
    let xf = (sr * 0.15) as usize;
    let head: Vec<f32> = raw[..xf].to_vec();
    for i in 0..xf {
        let u = i as f32 / xf as f32;
        let j = n - xf + i;
        raw[j] = raw[j] * (1.0 - u) + head[i] * u;
    }
    raw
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

#[derive(Clone, Copy)]
enum Timbre {
    MusicBox,
    PipeOrgan,
    TubularBells,
}

#[inline]
fn midi_freq(midi: i32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69) as f32 / 12.0)
}

fn mix_note(buf: &mut [f32], start_sec: f32, dur_sec: f32, freq: f32, vel: f32, timbre: Timbre) {
    let sr = SAMPLE_RATE as f32;
    let start_idx = (start_sec * sr).max(0.0) as usize;
    let ring_sec = match timbre {
        Timbre::MusicBox => dur_sec + 0.55,
        Timbre::PipeOrgan => dur_sec + 0.28,
        Timbre::TubularBells => dur_sec + 1.15,
    };
    let len = (ring_sec * sr) as usize;
    let end_idx = (start_idx + len).min(buf.len());
    for (k, sample) in buf[start_idx..end_idx].iter_mut().enumerate() {
        let t = k as f32 / sr;
        let w = match timbre {
            Timbre::MusicBox => {
                let atk = (t / 0.004).min(1.0);
                let dec = (-t * (2.6 + 1.8 / (dur_sec.max(0.15) + 0.35))).exp();
                let h1 = (TAU * freq * t).sin() * 0.52;
                let h2 = (TAU * freq * 2.0 * t).sin() * 0.24 * (-t * 4.2).exp();
                let h3 = (TAU * freq * 3.0 * t).sin() * 0.14 * (-t * 6.5).exp();
                let h4 = (TAU * freq * 4.02 * t).sin() * 0.08 * (-t * 9.5).exp();
                (h1 + h2 + h3 + h4) * atk * dec
            }
            Timbre::PipeOrgan => {
                let atk = (t / 0.035).min(1.0);
                let rel = if t > dur_sec {
                    (1.0 - (t - dur_sec) / 0.28).clamp(0.0, 1.0).powi(2)
                } else {
                    1.0
                };
                let vib = 1.0 + 0.0028 * (TAU * 5.2 * t).sin() * (t / 0.18).min(1.0);
                let p1 = TAU * freq * vib * t;
                let p2 = TAU * (freq * 1.0022) * t;
                let w1 = (p1.sin() + p2.sin()) * 0.24;
                let w2 = (p1 * 2.0).sin() * 0.20;
                let w3 = (p1 * 3.0).sin() * 0.11;
                let w4 = (p1 * 4.0).sin() * 0.06;
                let w5 = (p1 * 5.0).sin() * 0.03;
                (w1 + w2 + w3 + w4 + w5) * atk * rel
            }
            Timbre::TubularBells => {
                let atk = (t / 0.005).min(1.0);
                let env_f = (-t * 1.45).exp();
                let p = TAU * freq * t;
                let h1 = p.sin() * 0.44 * env_f;
                let h2 = (p * 2.0).sin() * 0.26 * (-t * 2.6).exp();
                let h3 = (p * 2.76).sin() * 0.18 * (-t * 4.8).exp();
                let h4 = (p * 5.40).sin() * 0.08 * (-t * 8.5).exp();
                (h1 + h2 + h3 + h4) * atk
            }
        };
        *sample += w * vel;
    }
}

fn apply_hall_reverb(buf: &mut [f32]) {
    let d1 = (SAMPLE_RATE as f32 * 0.047) as usize;
    let d2 = (SAMPLE_RATE as f32 * 0.103) as usize;
    let d3 = (SAMPLE_RATE as f32 * 0.179) as usize;
    let dry = buf.to_vec();
    for (i, sample) in buf.iter_mut().enumerate() {
        let mut s = dry[i];
        if i >= d1 {
            s += dry[i - d1] * 0.22;
        }
        if i >= d2 {
            s += dry[i - d2] * 0.13;
        }
        if i >= d3 {
            s += dry[i - d3] * 0.07;
        }
        *sample = (s * 0.92).tanh();
    }
}

/// Render a polyphonic score: `(Timbre, &[(start_beat, dur_beat, midi_note, velocity)])`.
fn synth_score(bpm: f32, voices: &[(Timbre, &[(f32, f32, i32, f32)])]) -> Vec<f32> {
    let beat_sec = 60.0 / bpm;
    let mut max_end = 0.5_f32;
    for (timbre, notes) in voices {
        let tail = match timbre {
            Timbre::MusicBox => 0.60,
            Timbre::PipeOrgan => 0.35,
            Timbre::TubularBells => 1.20,
        };
        for &(sb, db, _, _) in *notes {
            let end = (sb + db) * beat_sec + tail;
            if end > max_end {
                max_end = end;
            }
        }
    }
    let mut buf = vec![0.0_f32; (max_end * SAMPLE_RATE as f32) as usize];
    for (timbre, notes) in voices {
        for &(sb, db, midi, vel) in *notes {
            mix_note(&mut buf, sb * beat_sec, db * beat_sec, midi_freq(midi), vel, *timbre);
        }
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_organ_note(freq: f32, duration: f32) -> Vec<f32> {
    let len = ((duration + 0.32) * SAMPLE_RATE as f32) as usize;
    let mut buf = vec![0.0_f32; len];
    mix_note(&mut buf, 0.0, duration, freq, 0.58, Timbre::PipeOrgan);
    buf
}

pub fn synth_music_box_chime(freq: f32) -> Vec<f32> {
    let len = (0.75 * SAMPLE_RATE as f32) as usize;
    let mut buf = vec![0.0_f32; len];
    mix_note(&mut buf, 0.0, 0.25, freq, 0.52, Timbre::MusicBox);
    mix_note(&mut buf, 0.03, 0.22, freq * 2.0, 0.24, Timbre::MusicBox);
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_carol_deck_the_halls() -> Vec<f32> {
    // C Major, 4/4, 165 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.4, 67, 0.44), (1.5, 0.5, 65, 0.40), (2.0, 0.9, 64, 0.42), (3.0, 0.9, 62, 0.42),
        (4.0, 0.9, 60, 0.44), (5.0, 0.9, 62, 0.42), (6.0, 0.9, 64, 0.42), (7.0, 0.9, 60, 0.42),
        (8.0, 0.48, 62, 0.42), (8.5, 0.48, 64, 0.42), (9.0, 0.48, 65, 0.42), (9.5, 0.48, 62, 0.42),
        (10.0, 1.4, 64, 0.46), (11.5, 0.5, 62, 0.40), (12.0, 0.9, 60, 0.44), (13.0, 0.9, 59, 0.42),
        (14.0, 2.2, 60, 0.50),
    ];
    let harm: &[(f32, f32, i32, f32)] = &[
        (0.0, 3.8, 48, 0.24), (0.0, 3.8, 52, 0.20),
        (4.0, 3.8, 48, 0.24), (4.0, 3.8, 55, 0.18),
        (8.0, 1.9, 43, 0.24), (8.0, 1.9, 55, 0.18),
        (10.0, 1.9, 48, 0.22), (12.0, 1.9, 43, 0.24),
        (14.0, 2.2, 48, 0.28), (14.0, 2.2, 55, 0.22), (14.0, 2.2, 64, 0.18),
    ];
    synth_score(165.0, &[(Timbre::PipeOrgan, mel), (Timbre::PipeOrgan, harm)])
}

pub fn synth_carol_silent_night() -> Vec<f32> {
    // C Major, 6/8 feel (3 beats/bar), 180 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.45, 67, 0.42), (1.5, 0.5, 69, 0.38), (2.0, 0.95, 67, 0.40),
        (3.0, 2.8, 64, 0.44),
        (6.0, 1.45, 67, 0.42), (7.5, 0.5, 69, 0.38), (8.0, 0.95, 67, 0.40),
        (9.0, 2.8, 64, 0.44),
        (12.0, 1.9, 74, 0.46), (14.0, 0.95, 74, 0.42),
        (15.0, 2.8, 71, 0.44),
        (18.0, 1.9, 72, 0.48), (20.0, 0.95, 72, 0.42),
        (21.0, 2.8, 67, 0.46),
    ];
    let shimmer: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.0, 79, 0.18), (3.0, 1.5, 76, 0.18),
        (6.0, 1.0, 79, 0.18), (9.0, 1.5, 76, 0.18),
        (12.0, 1.5, 86, 0.16), (15.0, 1.5, 83, 0.16),
        (18.0, 1.5, 84, 0.18), (21.0, 2.0, 79, 0.20),
    ];
    let bass: &[(f32, f32, i32, f32)] = &[
        (0.0, 5.8, 48, 0.24), (0.0, 5.8, 55, 0.16),
        (6.0, 5.8, 48, 0.24), (6.0, 5.8, 52, 0.16),
        (12.0, 5.8, 43, 0.24), (12.0, 5.8, 55, 0.16),
        (18.0, 5.8, 48, 0.26), (18.0, 5.8, 52, 0.18), (18.0, 5.8, 55, 0.16),
    ];
    synth_score(
        180.0,
        &[(Timbre::PipeOrgan, mel), (Timbre::PipeOrgan, bass), (Timbre::MusicBox, shimmer)],
    )
}

pub fn synth_carol_we_three_kings() -> Vec<f32> {
    // E Minor, 3/4, 165 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.9, 71, 0.44), (2.0, 0.9, 69, 0.40),
        (3.0, 1.9, 67, 0.42), (5.0, 0.9, 64, 0.40),
        (6.0, 0.9, 66, 0.40), (7.0, 0.9, 67, 0.42), (8.0, 0.9, 66, 0.40),
        (9.0, 2.8, 64, 0.46),
        (12.0, 1.9, 71, 0.44), (14.0, 0.9, 69, 0.40),
        (15.0, 1.9, 67, 0.42), (17.0, 0.9, 64, 0.40),
        (18.0, 0.9, 66, 0.40), (19.0, 0.9, 67, 0.42), (20.0, 0.9, 66, 0.40),
        (21.0, 2.9, 64, 0.50),
    ];
    let bells: &[(f32, f32, i32, f32)] = &[
        (0.0, 2.8, 52, 0.24), (3.0, 2.8, 52, 0.22),
        (6.0, 2.8, 47, 0.22), (9.0, 2.8, 52, 0.24),
        (12.0, 2.8, 52, 0.24), (15.0, 2.8, 52, 0.22),
        (18.0, 2.8, 47, 0.24), (21.0, 2.9, 52, 0.28), (21.0, 2.9, 59, 0.18),
    ];
    synth_score(165.0, &[(Timbre::MusicBox, mel), (Timbre::TubularBells, bells)])
}

pub fn synth_carol_of_the_bells() -> Vec<f32> {
    // E Minor, 3/4, 192 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        // Ostinato x4
        (0.0, 0.95, 67, 0.42), (1.0, 0.48, 66, 0.36), (1.5, 0.48, 67, 0.38), (2.0, 0.95, 64, 0.40),
        (3.0, 0.95, 67, 0.42), (4.0, 0.48, 66, 0.36), (4.5, 0.48, 67, 0.38), (5.0, 0.95, 64, 0.40),
        (6.0, 0.95, 67, 0.44), (7.0, 0.48, 66, 0.38), (7.5, 0.48, 67, 0.40), (8.0, 0.95, 64, 0.42),
        (9.0, 0.95, 67, 0.44), (10.0, 0.48, 66, 0.38), (10.5, 0.48, 67, 0.40), (11.0, 0.95, 64, 0.42),
        // Rising answer
        (12.0, 0.95, 71, 0.46), (13.0, 0.48, 69, 0.40), (13.5, 0.48, 71, 0.42), (14.0, 0.95, 67, 0.44),
        (15.0, 0.95, 76, 0.48), (16.0, 0.48, 74, 0.42), (16.5, 0.48, 72, 0.42), (17.0, 0.95, 71, 0.44),
        (18.0, 0.95, 69, 0.44), (19.0, 0.48, 67, 0.40), (19.5, 0.48, 66, 0.38), (20.0, 0.95, 67, 0.42),
        (21.0, 2.8, 64, 0.50), (21.0, 2.8, 67, 0.30),
    ];
    let bass: &[(f32, f32, i32, f32)] = &[
        (0.0, 2.8, 52, 0.24), (3.0, 2.8, 50, 0.24), (6.0, 2.8, 48, 0.24), (9.0, 2.8, 47, 0.26),
        (12.0, 2.8, 52, 0.26), (15.0, 2.8, 48, 0.26), (18.0, 2.8, 47, 0.26),
        (21.0, 2.8, 52, 0.30), (21.0, 2.8, 59, 0.20),
    ];
    synth_score(192.0, &[(Timbre::TubularBells, mel), (Timbre::TubularBells, bass)])
}

pub fn synth_carol_god_rest_ye_merry() -> Vec<f32> {
    // E Minor, 4/4, 156 BPM
    let bells: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.9, 64, 0.42),
        (1.0, 0.9, 64, 0.42), (2.0, 0.9, 71, 0.46), (3.0, 0.9, 71, 0.44), (4.0, 0.9, 69, 0.42),
        (5.0, 0.9, 67, 0.42), (6.0, 0.9, 66, 0.42), (7.0, 0.9, 64, 0.42), (8.0, 0.9, 62, 0.40),
        (9.0, 0.9, 64, 0.42), (10.0, 0.9, 66, 0.44), (11.0, 0.9, 67, 0.44), (12.0, 0.9, 69, 0.46),
        (13.0, 3.2, 71, 0.50),
    ];
    let organ: &[(f32, f32, i32, f32)] = &[
        (0.0, 4.8, 52, 0.22), (0.0, 4.8, 55, 0.16),
        (5.0, 3.8, 50, 0.22), (5.0, 3.8, 55, 0.16),
        (9.0, 3.8, 48, 0.22), (9.0, 3.8, 52, 0.16),
        (13.0, 3.2, 47, 0.26), (13.0, 3.2, 54, 0.18), (13.0, 3.2, 59, 0.18),
    ];
    synth_score(156.0, &[(Timbre::TubularBells, bells), (Timbre::PipeOrgan, organ)])
}

pub fn synth_carol_o_christmas_tree() -> Vec<f32> {
    // F Major, 3/4, 122 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.95, 60, 0.40),
        (1.0, 0.72, 65, 0.44), (1.75, 0.24, 65, 0.36), (2.0, 0.95, 65, 0.44), (3.0, 0.95, 67, 0.42),
        (4.0, 0.72, 69, 0.46), (4.75, 0.24, 69, 0.38), (5.0, 1.45, 69, 0.46), (6.5, 0.48, 69, 0.38),
        (7.0, 0.48, 67, 0.42), (7.5, 0.48, 69, 0.42), (8.0, 0.95, 70, 0.46), (9.0, 0.95, 64, 0.42),
        (10.0, 0.95, 67, 0.42), (11.0, 2.0, 65, 0.48),
    ];
    let acc: &[(f32, f32, i32, f32)] = &[
        (1.0, 2.8, 53, 0.22), (1.0, 2.8, 60, 0.16),
        (4.0, 2.8, 57, 0.20), (4.0, 2.8, 60, 0.16),
        (7.0, 1.8, 58, 0.22), (9.0, 1.8, 48, 0.22),
        (11.0, 2.0, 53, 0.26), (11.0, 2.0, 57, 0.18), (11.0, 2.0, 60, 0.18),
    ];
    synth_score(122.0, &[(Timbre::MusicBox, mel), (Timbre::MusicBox, acc)])
}

pub fn synth_carol_jingle_bells() -> Vec<f32> {
    // C Major, 4/4, 180 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.9, 76, 0.44), (1.0, 0.9, 76, 0.44), (2.0, 1.8, 76, 0.48),
        (4.0, 0.9, 76, 0.44), (5.0, 0.9, 76, 0.44), (6.0, 1.8, 76, 0.48),
        (8.0, 0.9, 76, 0.44), (9.0, 0.9, 79, 0.46), (10.0, 1.4, 72, 0.46), (11.5, 0.48, 74, 0.40),
        (12.0, 3.2, 76, 0.50),
    ];
    let acc: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.9, 60, 0.22), (2.0, 0.9, 67, 0.20),
        (4.0, 0.9, 60, 0.22), (6.0, 0.9, 67, 0.20),
        (8.0, 0.9, 60, 0.22), (10.0, 0.9, 67, 0.20),
        (12.0, 3.2, 60, 0.24), (12.0, 3.2, 64, 0.18), (12.0, 3.2, 67, 0.18),
    ];
    synth_score(180.0, &[(Timbre::MusicBox, mel), (Timbre::MusicBox, acc)])
}

pub fn synth_carol_joy_to_the_world() -> Vec<f32> {
    // C Major, 4/4, 140 BPM
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.95, 72, 0.44), (1.0, 0.72, 71, 0.42), (1.75, 0.24, 69, 0.36), (2.0, 1.45, 67, 0.44), (3.5, 0.48, 65, 0.38),
        (4.0, 0.95, 64, 0.42), (5.0, 0.95, 62, 0.42), (6.0, 1.45, 60, 0.46), (7.5, 0.48, 67, 0.40),
        (8.0, 1.45, 69, 0.44), (9.5, 0.48, 69, 0.40), (10.0, 1.45, 71, 0.44), (11.5, 0.48, 71, 0.40),
        (12.0, 3.2, 72, 0.50),
    ];
    let organ_chords: &[(f32, f32, i32, f32)] = &[
        (0.0, 3.8, 48, 0.24), (0.0, 3.8, 52, 0.18), (0.0, 3.8, 55, 0.18),
        (4.0, 3.8, 48, 0.24), (4.0, 3.8, 55, 0.16),
        (8.0, 1.9, 41, 0.24), (8.0, 1.9, 53, 0.16),
        (10.0, 1.9, 43, 0.24), (10.0, 1.9, 55, 0.16),
        (12.0, 3.2, 48, 0.28), (12.0, 3.2, 52, 0.20), (12.0, 3.2, 55, 0.20), (12.0, 3.2, 60, 0.20),
    ];
    synth_score(
        140.0,
        &[(Timbre::TubularBells, mel), (Timbre::PipeOrgan, organ_chords)],
    )
}

pub fn synth_harbor_bells() -> Vec<f32> {
    // Brief "I Saw Three Ships" phrase in F Major
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.5, 60, 0.40),
        (0.5, 0.95, 65, 0.44),
        (1.5, 0.5, 65, 0.38),
        (2.0, 0.95, 67, 0.42),
        (3.0, 0.5, 69, 0.42),
        (3.5, 2.0, 72, 0.48),
    ];
    synth_score(168.0, &[(Timbre::TubularBells, mel)])
}

pub fn synth_spyglass_chime() -> Vec<f32> {
    // Delicate E Minor starlight celesta shimmer
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.6, 76, 0.34),
        (0.6, 0.6, 71, 0.32),
        (1.2, 0.6, 67, 0.30),
        (1.8, 1.6, 76, 0.36),
    ];
    synth_score(120.0, &[(Timbre::MusicBox, mel)])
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

/// Seamless 16.0s hypnotic winter ambient soundtrack ("Nocturne of the Clockwork Isle").
pub fn synth_exploration_music() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let dur = 16.0_f32;
    let n = (sr * dur) as usize;
    let mut buf = vec![0.0_f32; n];

    // Warm low organ pad progression across 4 bars (4.0s each): Dm9 -> Bbmaj7 -> C6 -> Am7
    let chords: &[(f32, &[i32])] = &[
        (0.0, &[38, 45, 50, 53, 57]),
        (4.0, &[46, 53, 57, 62]),
        (8.0, &[48, 55, 60, 64]),
        (12.0, &[45, 52, 55, 60]),
    ];
    for &(start, notes) in chords {
        for &m in notes {
            mix_note(&mut buf, start, 3.85, midi_freq(m), 0.10, Timbre::PipeOrgan);
        }
    }
    // Delicate crystalline celesta/music-box arpeggios floating over the pads
    let arp: &[(f32, i32, f32)] = &[
        (0.5, 69, 0.16), (1.0, 74, 0.14), (1.5, 72, 0.12), (2.25, 69, 0.14), (3.0, 65, 0.12),
        (4.5, 70, 0.16), (5.0, 74, 0.14), (5.75, 77, 0.15), (6.5, 74, 0.12), (7.25, 69, 0.12),
        (8.5, 72, 0.16), (9.0, 76, 0.14), (9.75, 79, 0.15), (10.5, 76, 0.12), (11.25, 72, 0.12),
        (12.5, 69, 0.16), (13.0, 72, 0.14), (13.75, 76, 0.15), (14.5, 74, 0.13), (15.25, 69, 0.12),
    ];
    for &(st, m, vel) in arp {
        mix_note(&mut buf, st, 0.9, midi_freq(m), vel, Timbre::MusicBox);
    }
    // Distant winter tubular chime accents
    mix_note(&mut buf, 0.0, 2.2, midi_freq(62), 0.12, Timbre::TubularBells);
    mix_note(&mut buf, 8.0, 2.2, midi_freq(64), 0.11, Timbre::TubularBells);

    apply_hall_reverb(&mut buf);
    let xf = (sr * 0.40) as usize;
    let head: Vec<f32> = buf[..xf].to_vec();
    for i in 0..xf {
        let u = i as f32 / xf as f32;
        let j = n - xf + i;
        buf[j] = buf[j] * (1.0 - u) + head[i] * u;
    }
    buf
}

pub fn synth_carol_clockwork_waltz() -> Vec<f32> {
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.9, 69, 0.40), (1.0, 0.9, 74, 0.44), (2.0, 0.9, 76, 0.42),
        (3.0, 1.9, 77, 0.46), (5.0, 0.9, 76, 0.40),
        (6.0, 0.9, 74, 0.42), (7.0, 0.9, 72, 0.40), (8.0, 0.9, 69, 0.40),
        (9.0, 2.8, 70, 0.44),
        (12.0, 0.9, 67, 0.40), (13.0, 0.9, 72, 0.42), (14.0, 0.9, 74, 0.44),
        (15.0, 1.9, 76, 0.46), (17.0, 0.9, 74, 0.40),
        (18.0, 0.9, 72, 0.42), (19.0, 0.9, 69, 0.40), (20.0, 0.9, 64, 0.38),
        (21.0, 2.8, 62, 0.48),
    ];
    let bass: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.8, 50, 0.24), (1.0, 0.7, 57, 0.16), (2.0, 0.7, 62, 0.16),
        (3.0, 0.8, 50, 0.24), (4.0, 0.7, 57, 0.16), (5.0, 0.7, 62, 0.16),
        (6.0, 0.8, 48, 0.22), (7.0, 0.7, 55, 0.15), (8.0, 0.7, 60, 0.15),
        (9.0, 2.6, 46, 0.24),
        (12.0, 0.8, 43, 0.22), (13.0, 0.7, 55, 0.15), (14.0, 0.7, 58, 0.15),
        (15.0, 0.8, 45, 0.24), (16.0, 0.7, 52, 0.16), (17.0, 0.7, 57, 0.16),
        (18.0, 0.8, 45, 0.24), (19.0, 0.7, 52, 0.16), (20.0, 0.7, 55, 0.16),
        (21.0, 2.8, 50, 0.26), (21.0, 2.8, 57, 0.18),
    ];
    synth_score(138.0, &[(Timbre::MusicBox, mel), (Timbre::PipeOrgan, bass)])
}

pub fn synth_grotto_nocturne() -> Vec<f32> {
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.4, 64, 0.36), (1.5, 1.4, 71, 0.34), (3.0, 1.4, 76, 0.38),
        (4.5, 1.4, 74, 0.34), (6.0, 2.6, 71, 0.36),
        (9.0, 1.4, 67, 0.34), (10.5, 1.4, 72, 0.36), (12.0, 2.6, 76, 0.40),
    ];
    let bells: &[(f32, f32, i32, f32)] = &[
        (0.0, 2.8, 52, 0.20), (4.5, 2.8, 50, 0.18), (9.0, 2.8, 48, 0.20), (12.0, 2.8, 52, 0.22),
    ];
    synth_score(108.0, &[(Timbre::MusicBox, mel), (Timbre::TubularBells, bells)])
}

pub fn synth_carol_o_holy_night() -> Vec<f32> {
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 1.9, 64, 0.42), (2.0, 0.9, 64, 0.38), (3.0, 1.9, 64, 0.44), (5.0, 0.9, 67, 0.42),
        (6.0, 1.9, 67, 0.44), (8.0, 0.9, 65, 0.38), (9.0, 0.9, 64, 0.40), (10.0, 0.9, 67, 0.44), (11.0, 0.9, 72, 0.48),
        (12.0, 2.6, 76, 0.50), (15.0, 2.8, 74, 0.46),
        (18.0, 3.0, 72, 0.50),
    ];
    let organ: &[(f32, f32, i32, f32)] = &[
        (0.0, 5.8, 48, 0.24), (0.0, 5.8, 55, 0.18),
        (6.0, 5.8, 41, 0.24), (6.0, 5.8, 53, 0.18),
        (12.0, 2.8, 48, 0.24), (15.0, 2.8, 43, 0.24),
        (18.0, 3.0, 48, 0.28), (18.0, 3.0, 52, 0.20), (18.0, 3.0, 55, 0.20),
    ];
    synth_score(150.0, &[(Timbre::TubularBells, mel), (Timbre::PipeOrgan, organ)])
}

pub fn synth_carol_sea_shanty() -> Vec<f32> {
    let mel: &[(f32, f32, i32, f32)] = &[
        (0.0, 0.95, 62, 0.40), (1.0, 0.95, 67, 0.44), (2.0, 0.95, 67, 0.42), (3.0, 0.95, 67, 0.42),
        (4.0, 0.95, 71, 0.46), (5.0, 0.95, 69, 0.42), (6.0, 0.95, 67, 0.44), (7.0, 0.95, 64, 0.40),
        (8.0, 0.95, 62, 0.42), (9.0, 0.95, 64, 0.42), (10.0, 0.95, 66, 0.44), (11.0, 0.95, 69, 0.46),
        (12.0, 2.8, 67, 0.50),
    ];
    let bells: &[(f32, f32, i32, f32)] = &[
        (0.0, 2.8, 55, 0.22), (4.0, 2.8, 52, 0.20), (8.0, 2.8, 50, 0.22), (12.0, 2.8, 55, 0.26), (12.0, 2.8, 59, 0.18),
    ];
    synth_score(176.0, &[(Timbre::MusicBox, mel), (Timbre::TubularBells, bells)])
}

pub fn synth_freeplay_note(freq: f32, dur: f32, timbre_idx: usize) -> Vec<f32> {
    let timbre = match timbre_idx % 3 {
        1 => Timbre::MusicBox,
        2 => Timbre::TubularBells,
        _ => Timbre::PipeOrgan,
    };
    let tail = match timbre {
        Timbre::MusicBox => 0.55,
        Timbre::TubularBells => 1.0,
        Timbre::PipeOrgan => 0.30,
    };
    let len = ((dur + tail) * SAMPLE_RATE as f32) as usize;
    let mut buf = vec![0.0_f32; len];
    mix_note(&mut buf, 0.0, dur, freq, 0.56, timbre);
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_train_whistle() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.95) as usize;
    let mut buf = vec![0.0_f32; n];
    for &(st, dur) in &[(0.02_f32, 0.24_f32), (0.34, 0.42)] {
        let idx = (st * sr) as usize;
        let len = (dur * sr) as usize;
        for j in 0..len {
            if idx + j >= n { break; }
            let u = j as f32 / len as f32;
            let env = (u / 0.10).min(1.0) * ((1.0 - u) / 0.22).clamp(0.0, 1.0);
            let t = j as f32 / sr;
            let w = (TAU * 587.33 * t).sin() * 0.34 + (TAU * 880.0 * t).sin() * 0.24 + (TAU * 1174.66 * t).sin() * 0.12;
            buf[idx + j] += w * env * 0.65;
        }
    }
    apply_hall_reverb(&mut buf);
    buf
}

pub fn synth_pneumatic_whoosh() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 1.15) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(60606);
    let mut ph = 0.0_f32;
    let mut lp = 0.0_f32;
    for (i, s) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let u = i as f32 / n as f32;
        let thump = if t < 0.14 {
            ph += TAU * (145.0 - t * 680.0).max(45.0) / sr;
            ph.sin() * (1.0 - t / 0.14).powi(2) * 0.45
        } else {
            0.0
        };
        let white = rng.next_signed();
        lp += (white - lp) * (0.08 + 0.28 * (1.0 - u));
        let env = (t / 0.05).min(1.0) * (1.0 - u).powf(1.5);
        *s = (thump + (white - lp * 0.4) * env * 0.32).clamp(-0.9, 0.9);
    }
    buf
}

pub fn synth_snowball_throw() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.26) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(13579);
    let mut lp = 0.0_f32;
    for (i, s) in buf.iter_mut().enumerate() {
        let u = i as f32 / n as f32;
        let white = rng.next_signed();
        lp += (white - lp) * (0.14 + 0.36 * u);
        let env = (u * std::f32::consts::PI).sin().powf(1.2);
        *s = (white - lp * 0.5) * env * 0.28;
    }
    buf
}

pub fn synth_snowball_splash() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.72) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(24680);
    let mut lp = 0.0_f32;
    let mut ph = 0.0_f32;
    for (i, s) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let u = i as f32 / n as f32;
        ph += TAU * (210.0 * (-t * 6.0).exp() + 85.0) / sr;
        let plop = ph.sin() * (-t * 11.0).exp() * 0.28;
        let white = rng.next_signed();
        lp += (white - lp) * 0.26;
        let spray = lp * (t / 0.02).min(1.0) * (1.0 - u).powf(1.7) * 0.55;
        *s = (plop + spray).clamp(-0.9, 0.9);
    }
    buf
}

pub fn synth_snowball_splat() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.18) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(13579);
    let mut lp = 0.0_f32;
    let mut prev = 0.0_f32;
    let mut ph = 0.0_f32;
    for (i, s) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let u = i as f32 / n as f32;
        let freq = 115.0 + (44.0 - 115.0) * u.sqrt();
        ph += TAU * freq / sr;
        let thud = ph.sin() * (t / 0.004).min(1.0) * (-t * 22.0).exp() * 0.34;
        let white = rng.next_signed();
        lp += (white - lp) * 0.42;
        let bp = lp - prev;
        prev = lp;
        let crunch = bp * (t / 0.006).min(1.0) * (1.0 - u).powf(1.9) * 0.58;
        *s = (thud + crunch).clamp(-0.9, 0.9);
    }
    buf
}

pub fn synth_camera_shutter() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 0.28) as usize;
    let mut buf = vec![0.0_f32; n];
    let mut rng = SimpleRng(44444);
    for &(st, amp, dec) in &[(0.0_f32, 0.42_f32, 160.0_f32), (0.075, 0.26, 120.0)] {
        let idx = (st * sr) as usize;
        let len = (0.04 * sr) as usize;
        for j in 0..len {
            if idx + j >= n { break; }
            let t = j as f32 / sr;
            buf[idx + j] += (rng.next_signed() * 0.65 + (TAU * 1950.0 * t).sin() * 0.35) * (-t * dec).exp() * amp;
        }
    }
    buf
}

pub fn synth_weather_chime() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (sr * 1.45) as usize;
    let mut buf = vec![0.0_f32; n];
    mix_note(&mut buf, 0.0, 0.65, 293.66, 0.34, Timbre::TubularBells);
    mix_note(&mut buf, 0.14, 0.72, 440.00, 0.28, Timbre::TubularBells);
    mix_note(&mut buf, 0.30, 0.80, 587.33, 0.24, Timbre::MusicBox);
    apply_hall_reverb(&mut buf);
    buf
}

pub struct AudioEngine {
    pub muted: bool,
    ambient_started: bool,
    music_duck_timer: f32,
    master_vol: f32,
    music_vol: f32,
    #[cfg(not(target_arch = "wasm32"))]
    _stream: Option<rodio::OutputStream>,
    #[cfg(not(target_arch = "wasm32"))]
    handle: Option<rodio::OutputStreamHandle>,
    #[cfg(not(target_arch = "wasm32"))]
    music_sink: Option<rodio::Sink>,
    #[cfg(not(target_arch = "wasm32"))]
    wind_sink: Option<rodio::Sink>,
    #[cfg(not(target_arch = "wasm32"))]
    mech_sink: Option<rodio::Sink>,
    #[cfg(not(target_arch = "wasm32"))]
    bgm_sink: Option<rodio::Sink>,
    #[cfg(target_arch = "wasm32")]
    ctx: Option<web_sys::AudioContext>,
    #[cfg(target_arch = "wasm32")]
    music_source: Option<web_sys::AudioBufferSourceNode>,
    #[cfg(target_arch = "wasm32")]
    wind_gain: Option<web_sys::GainNode>,
    #[cfg(target_arch = "wasm32")]
    mech_gain: Option<web_sys::GainNode>,
    #[cfg(target_arch = "wasm32")]
    bgm_gain: Option<web_sys::GainNode>,
}

impl AudioEngine {
    pub fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match rodio::OutputStream::try_default() {
                Ok((stream, handle)) => Self {
                    muted: false,
                    ambient_started: false,
                    music_duck_timer: 0.0,
                    master_vol: 0.85,
                    music_vol: 0.70,
                    _stream: Some(stream),
                    handle: Some(handle),
                    music_sink: None,
                    wind_sink: None,
                    mech_sink: None,
                    bgm_sink: None,
                },
                Err(e) => {
                    log::warn!("Audio disabled (no output device): {e}");
                    Self {
                        muted: false,
                        ambient_started: false,
                        music_duck_timer: 0.0,
                        master_vol: 0.85,
                        music_vol: 0.70,
                        _stream: None,
                        handle: None,
                        music_sink: None,
                        wind_sink: None,
                        mech_sink: None,
                        bgm_sink: None,
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                muted: false,
                ambient_started: false,
                music_duck_timer: 0.0,
                master_vol: 0.85,
                music_vol: 0.70,
                ctx: None,
                music_source: None,
                wind_gain: None,
                mech_gain: None,
                bgm_gain: None,
            }
        }
    }

    pub fn start_ambient(&mut self) {
        if self.ambient_started {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use rodio::Source;
            if let Some(handle) = &self.handle {
                if let (Ok(ws), Ok(ms), Ok(bs)) = (
                    rodio::Sink::try_new(handle),
                    rodio::Sink::try_new(handle),
                    rodio::Sink::try_new(handle),
                ) {
                    ws.set_volume(0.0);
                    ms.set_volume(0.0);
                    bs.set_volume(0.0);
                    ws.append(rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, synth_ambient_wind_surf()).repeat_infinite());
                    ms.append(rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, synth_ambient_clockwork()).repeat_infinite());
                    bs.append(rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, synth_exploration_music()).repeat_infinite());
                    self.wind_sink = Some(ws);
                    self.mech_sink = Some(ms);
                    self.bgm_sink = Some(bs);
                    self.ambient_started = true;
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.unlock();
            if let Some(ctx) = &self.ctx {
                let spawn_loop = |samples: Vec<f32>| -> Option<web_sys::GainNode> {
                    let buf = ctx.create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32).ok()?;
                    let _ = buf.copy_to_channel(&samples, 0);
                    let src = ctx.create_buffer_source().ok()?;
                    src.set_buffer(Some(&buf));
                    src.set_loop(true);
                    let gain = ctx.create_gain().ok()?;
                    gain.gain().set_value(0.0);
                    let _ = src.connect_with_audio_node(&gain);
                    let _ = gain.connect_with_audio_node(&ctx.destination());
                    let _ = src.start();
                    Some(gain)
                };
                if let (Some(wg), Some(mg), Some(bg)) = (
                    spawn_loop(synth_ambient_wind_surf()),
                    spawn_loop(synth_ambient_clockwork()),
                    spawn_loop(synth_exploration_music()),
                ) {
                    self.wind_gain = Some(wg);
                    self.mech_gain = Some(mg);
                    self.bgm_gain = Some(bg);
                    self.ambient_started = true;
                }
            }
        }
    }

    pub fn update_ambient(
        &mut self,
        player_pos: glam::Vec3,
        conduits_lit: usize,
        awakened: bool,
        blizzard: bool,
        dt: f32,
        settings: &crate::state::UserSettings,
    ) {
        self.master_vol = settings.master_vol.clamp(0.0, 1.0);
        self.music_vol = settings.music_vol.clamp(0.0, 1.0);
        if self.music_duck_timer > 0.0 {
            self.music_duck_timer = (self.music_duck_timer - dt).max(0.0);
        }
        if !self.ambient_started {
            return;
        }
        if self.muted {
            self.set_ambient_volumes(0.0, 0.0, 0.0);
            return;
        }
        let x = player_pos.x;
        let z = player_pos.z;
        let d_foundry = (x + 32.0).hypot(z - 4.0);
        let d_cons = (x - 32.0).hypot(z - 4.0);
        let d_lookout = (x - 20.0).hypot(z + 20.0);
        let d_plaza = x.hypot(z);

        let mut wind_vol = 0.11_f32;
        if z > 18.0 || d_lookout < 11.0 || z < -30.0 {
            wind_vol += 0.08;
        }
        if d_foundry < 10.0 || d_cons < 10.0 {
            wind_vol -= 0.04;
        }
        if blizzard {
            wind_vol *= 1.75;
        }
        wind_vol = (wind_vol * self.master_vol * settings.ambient_vol).clamp(0.0, 0.36);

        let foundry_mix = (1.0 - (d_foundry / 16.0).clamp(0.0, 1.0)) * 0.125;
        let plaza_mix = (1.0 - (d_plaza / 15.0).clamp(0.0, 1.0)) * (0.085 + 0.01 * conduits_lit as f32);
        let mut mech_vol = 0.025_f32 + foundry_mix.max(plaza_mix);
        if awakened {
            mech_vol *= 0.80;
        }
        mech_vol = (mech_vol * self.master_vol * settings.ambient_vol).clamp(0.0, 0.24);

        let duck = if self.music_duck_timer > 0.0 { 0.14 } else { 1.0 };
        let bgm_base = if awakened { 0.20 } else { 0.155 + conduits_lit as f32 * 0.012 };
        let bgm_vol = (bgm_base * duck * self.master_vol * self.music_vol).clamp(0.0, 0.32);

        self.set_ambient_volumes(wind_vol, mech_vol, bgm_vol);
    }

    fn set_ambient_volumes(&mut self, wind_vol: f32, mech_vol: f32, bgm_vol: f32) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(ws) = &self.wind_sink {
                ws.set_volume(ws.volume() + (wind_vol - ws.volume()) * 0.10);
            }
            if let Some(ms) = &self.mech_sink {
                ms.set_volume(ms.volume() + (mech_vol - ms.volume()) * 0.10);
            }
            if let Some(bs) = &self.bgm_sink {
                bs.set_volume(bs.volume() + (bgm_vol - bs.volume()) * 0.06);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(wg) = &self.wind_gain {
                let cur = wg.gain().value();
                wg.gain().set_value(cur + (wind_vol - cur) * 0.10);
            }
            if let Some(mg) = &self.mech_gain {
                let cur = mg.gain().value();
                mg.gain().set_value(cur + (mech_vol - cur) * 0.10);
            }
            if let Some(bg) = &self.bgm_gain {
                let cur = bg.gain().value();
                bg.gain().set_value(cur + (bgm_vol - cur) * 0.06);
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

    pub fn stop_music(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(sink) = self.music_sink.take() {
                sink.stop();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(src) = self.music_source.take() {
                let _ = web_sys::AudioScheduledSourceNode::stop(&src);
            }
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if muted {
            self.stop_music();
            #[cfg(not(target_arch = "wasm32"))]
            {
                if let Some(ws) = &self.wind_sink {
                    ws.set_volume(0.0);
                }
                if let Some(ms) = &self.mech_sink {
                    ms.set_volume(0.0);
                }
                if let Some(bs) = &self.bgm_sink {
                    bs.set_volume(0.0);
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                if let Some(wg) = &self.wind_gain {
                    wg.gain().set_value(0.0);
                }
                if let Some(mg) = &self.mech_gain {
                    mg.gain().set_value(0.0);
                }
                if let Some(bg) = &self.bgm_gain {
                    bg.gain().set_value(0.0);
                }
            }
        }
    }

    pub fn play_samples(&mut self, samples: Vec<f32>) {
        if self.muted || samples.is_empty() {
            return;
        }
        let vol = 0.65 * self.master_vol;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(handle) = &self.handle {
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    sink.set_volume(vol);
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
                            gain.gain().set_value(vol);
                            let _ = src.connect_with_audio_node(&gain);
                            let _ = gain.connect_with_audio_node(&ctx.destination());
                            let _ = src.start();
                        }
                    }
                }
            }
        }
    }

    pub fn play_music(&mut self, samples: Vec<f32>) {
        self.stop_music();
        if self.muted || samples.is_empty() {
            return;
        }
        self.music_duck_timer = (samples.len() as f32 / SAMPLE_RATE as f32) + 0.8;
        let vol = 0.65 * self.master_vol * self.music_vol;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(handle) = &self.handle {
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    sink.set_volume(vol);
                    sink.append(rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, samples));
                    self.music_sink = Some(sink);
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
                            gain.gain().set_value(vol);
                            let _ = src.connect_with_audio_node(&gain);
                            let _ = gain.connect_with_audio_node(&ctx.destination());
                            let _ = src.start();
                            self.music_source = Some(src);
                        }
                    }
                }
            }
        }
    }

    pub fn play_footstep(&mut self) { self.play_samples(synth_footstep()); }
    pub fn play_footstep_surface(&mut self, surface: crate::world::SurfaceKind) {
        self.play_samples(synth_footstep_surface(surface));
    }
    pub fn play_owl_hoot(&mut self) { self.play_samples(synth_owl_hoot()); }
    pub fn play_harbor_whistle(&mut self) { self.play_samples(synth_harbor_whistle()); }
    pub fn play_sleigh_bells(&mut self) { self.play_samples(synth_sleigh_bells()); }
    pub fn play_lantern_toggle(&mut self, on: bool) { self.play_samples(synth_lantern_toggle(on)); }
    pub fn play_lighthouse_bell(&mut self) { self.play_samples(synth_lighthouse_bell()); }
    pub fn play_lens_click(&mut self) { self.play_samples(synth_lens_click()); }
    pub fn play_relic_chime(&mut self, idx: usize) { self.play_samples(synth_relic_chime(idx)); }
    pub fn play_firework_burst(&mut self) { self.play_samples(synth_firework_burst()); }
    pub fn play_carol_greensleeves(&mut self) { self.play_music(synth_carol_greensleeves()); }
    pub fn play_carol_hark_the_herald(&mut self) { self.play_music(synth_carol_hark_the_herald()); }
    pub fn play_carol_clockwork_waltz(&mut self) { self.play_music(synth_carol_clockwork_waltz()); }
    pub fn play_grotto_nocturne(&mut self) { self.play_music(synth_grotto_nocturne()); }
    pub fn play_carol_o_holy_night(&mut self) { self.play_music(synth_carol_o_holy_night()); }
    pub fn play_carol_sea_shanty(&mut self) { self.play_music(synth_carol_sea_shanty()); }
    pub fn play_freeplay_note(&mut self, freq: f32, dur: f32, timbre_idx: usize) {
        self.play_samples(synth_freeplay_note(freq, dur, timbre_idx));
    }
    pub fn play_train_whistle(&mut self) { self.play_samples(synth_train_whistle()); }
    pub fn play_pneumatic_whoosh(&mut self) { self.play_samples(synth_pneumatic_whoosh()); }
    pub fn play_snowball_throw(&mut self) { self.play_samples(synth_snowball_throw()); }
    pub fn play_snowball_splash(&mut self) { self.play_samples(synth_snowball_splash()); }
    pub fn play_snowball_splat(&mut self) { self.play_samples(synth_snowball_splat()); }
    pub fn play_camera_shutter(&mut self) { self.play_samples(synth_camera_shutter()); }
    pub fn play_weather_chime(&mut self) { self.play_samples(synth_weather_chime()); }
    pub fn play_lever(&mut self) { self.play_samples(synth_lever()); }
    pub fn play_valve(&mut self, open: bool) { self.play_samples(synth_valve(open)); }
    pub fn play_steam(&mut self) { self.play_samples(synth_steam_hiss()); }
    pub fn play_ratchet(&mut self) { self.play_samples(synth_ratchet()); }
    pub fn play_organ(&mut self, freq: f32, dur: f32) { self.play_samples(synth_organ_note(freq, dur)); }
    pub fn play_page(&mut self) {
        let len = (0.65 * SAMPLE_RATE as f32) as usize;
        let mut buf = vec![0.0_f32; len];
        mix_note(&mut buf, 0.0, 0.18, 523.25, 0.44, Timbre::MusicBox);
        mix_note(&mut buf, 0.09, 0.25, 659.25, 0.46, Timbre::MusicBox);
        apply_hall_reverb(&mut buf);
        self.play_samples(buf);
    }
    pub fn play_yule_chime(&mut self, freq: f32) { self.play_samples(synth_music_box_chime(freq)); }
    pub fn play_carol_deck_the_halls(&mut self) { self.play_music(synth_carol_deck_the_halls()); }
    pub fn play_carol_silent_night(&mut self) { self.play_music(synth_carol_silent_night()); }
    pub fn play_carol_we_three_kings(&mut self) { self.play_music(synth_carol_we_three_kings()); }
    pub fn play_carol_of_the_bells(&mut self) { self.play_music(synth_carol_of_the_bells()); }
    pub fn play_carol_god_rest_ye_merry(&mut self) { self.play_music(synth_carol_god_rest_ye_merry()); }
    pub fn play_carol_o_christmas_tree(&mut self) { self.play_music(synth_carol_o_christmas_tree()); }
    pub fn play_carol_jingle_bells(&mut self) { self.play_music(synth_carol_jingle_bells()); }
    pub fn play_carol_joy_to_the_world(&mut self) { self.play_music(synth_carol_joy_to_the_world()); }
    pub fn play_harbor_bells(&mut self) { self.play_music(synth_harbor_bells()); }
    pub fn play_spyglass_chime(&mut self) { self.play_music(synth_spyglass_chime()); }
    pub fn play_yule_pattern_carol(&mut self, pattern: usize) {
        match pattern % 5 {
            0 => self.play_carol_o_christmas_tree(),
            1 => self.play_carol_jingle_bells(),
            2 => self.play_carol_deck_the_halls(),
            3 => self.play_carol_of_the_bells(),
            _ => self.play_carol_joy_to_the_world(),
        }
    }
    pub fn play_bridge(&mut self) { self.play_samples(synth_bridge_rumble()); }
    pub fn play_error(&mut self) { self.play_samples(synth_error_clunk()); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn christmas_carols_synthesize_cleanly() {
        let tracks: [(&str, Vec<f32>); 10] = [
            ("deck_the_halls", synth_carol_deck_the_halls()),
            ("silent_night", synth_carol_silent_night()),
            ("we_three_kings", synth_carol_we_three_kings()),
            ("carol_of_the_bells", synth_carol_of_the_bells()),
            ("god_rest_ye_merry", synth_carol_god_rest_ye_merry()),
            ("o_christmas_tree", synth_carol_o_christmas_tree()),
            ("jingle_bells", synth_carol_jingle_bells()),
            ("joy_to_the_world", synth_carol_joy_to_the_world()),
            ("harbor_bells", synth_harbor_bells()),
            ("spyglass_chime", synth_spyglass_chime()),
        ];
        for (name, buf) in tracks {
            assert!(!buf.is_empty(), "{name} should be non-empty");
            assert!(buf.len() <= SAMPLE_RATE as usize * 11, "{name} too long: {} samples", buf.len());
            let mut peak = 0.0_f32;
            for &s in &buf {
                assert!(s.is_finite(), "{name} produced non-finite sample");
                peak = peak.max(s.abs());
            }
            assert!(peak > 0.08, "{name} peak too quiet: {peak}");
            assert!(peak <= 1.0, "{name} clipped: {peak}");
        }
    }

    #[test]
    fn ambient_and_interactive_sfx_synthesize_cleanly() {
        let tracks: [(&str, Vec<f32>); 27] = [
            ("foot_wood", synth_footstep_surface(crate::world::SurfaceKind::Wood)),
            ("foot_grate", synth_footstep_surface(crate::world::SurfaceKind::IronGrate)),
            ("foot_snow", synth_footstep_surface(crate::world::SurfaceKind::SnowStone)),
            ("owl_hoot", synth_owl_hoot()),
            ("harbor_whistle", synth_harbor_whistle()),
            ("sleigh_bells", synth_sleigh_bells()),
            ("lantern_on", synth_lantern_toggle(true)),
            ("ambient_wind_surf", synth_ambient_wind_surf()),
            ("ambient_clockwork", synth_ambient_clockwork()),
            ("lighthouse_bell", synth_lighthouse_bell()),
            ("lens_click", synth_lens_click()),
            ("relic_chime", synth_relic_chime(2)),
            ("firework_burst", synth_firework_burst()),
            ("greensleeves", synth_carol_greensleeves()),
            ("hark_the_herald", synth_carol_hark_the_herald()),
            ("exploration_music", synth_exploration_music()),
            ("clockwork_waltz", synth_carol_clockwork_waltz()),
            ("grotto_nocturne", synth_grotto_nocturne()),
            ("o_holy_night", synth_carol_o_holy_night()),
            ("sea_shanty", synth_carol_sea_shanty()),
            ("freeplay_bells", synth_freeplay_note(329.63, 0.4, 2)),
            ("train_whistle", synth_train_whistle()),
            ("pneumatic_whoosh", synth_pneumatic_whoosh()),
            ("snowball_throw", synth_snowball_throw()),
            ("snowball_splash", synth_snowball_splash()),
            ("snowball_splat", synth_snowball_splat()),
            ("camera_shutter", synth_camera_shutter()),
        ];
        for (name, buf) in tracks {
            assert!(!buf.is_empty(), "{name} should be non-empty");
            let mut peak = 0.0_f32;
            for &s in &buf {
                assert!(s.is_finite(), "{name} produced non-finite sample");
                peak = peak.max(s.abs());
            }
            assert!(peak > 0.02, "{name} peak too quiet: {peak}");
            assert!(peak <= 1.0, "{name} clipped: {peak}");
        }
    }
}
