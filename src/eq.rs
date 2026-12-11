//! Ten-band Winamp-style equalizer, preamp, stereo balance, and real-time audio analyzer.

use std::sync::atomic::{AtomicI16, AtomicI32, AtomicU16, AtomicU32, Ordering};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};

pub const BANDS: usize = 10;
pub const FREQS: [f32; BANDS] = [
    60.0, 170.0, 310.0, 600.0, 1000.0, 3000.0, 6000.0, 12000.0, 14000.0, 16000.0,
];
#[allow(dead_code)]
pub const LABELS: [&str; BANDS] = [
    "60", "170", "310", "600", "1K", "3K", "6K", "12K", "14K", "16K",
];
pub const MAX_DB: f32 = 12.0;

pub const SPEC_BARS: usize = 20;
pub const OSC_POINTS: usize = 32;
const FFT_N: usize = 512;

pub const PRESETS: [(&str, [f32; BANDS]); 10] = [
    ("Plano", [0.0; BANDS]),
    ("Graves", [7.5, 6.0, 4.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Agudos", [0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.5, 6.5, 7.0, 7.5]),
    (
        "Rock",
        [5.0, 3.5, -2.5, -3.5, -1.5, 2.5, 5.0, 6.0, 6.0, 6.0],
    ),
    (
        "Pop",
        [-1.5, 2.5, 4.5, 4.5, 3.0, 0.0, -1.5, -1.5, -1.0, -1.0],
    ),
    (
        "Voz",
        [-3.0, -2.0, 0.0, 3.5, 5.0, 4.5, 2.0, 0.0, -1.5, -2.5],
    ),
    (
        "Electrónica",
        [6.0, 4.5, 1.5, 0.0, -1.5, 2.0, 1.5, 4.0, 5.5, 6.0],
    ),
    (
        "Clásica",
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.5, -3.5, -3.5, -5.0],
    ),
    ("Club", [0.0, 0.0, 4.0, 3.5, 3.5, 3.5, 2.0, 0.0, 0.0, 0.0]),
    (
        "Winamp Full",
        [5.5, 4.0, 0.0, -4.0, -2.5, 1.5, 5.0, 6.5, 7.0, 7.0],
    ),
];

// Gains and preamp in tenths of a decibel, balance in thousandths (-1000..1000).
static GAINS: [AtomicI32; BANDS] = [const { AtomicI32::new(0) }; BANDS];
static PREAMP: AtomicI32 = AtomicI32::new(0);
static BALANCE: AtomicI32 = AtomicI32::new(0);
static VERSION: AtomicU32 = AtomicU32::new(1);

// Real-time visualizer state (0..1000 for spectrum, -1000..1000 for oscilloscope).
static SPECTRUM: [AtomicU16; SPEC_BARS] = [const { AtomicU16::new(0) }; SPEC_BARS];
static OSCILLOSCOPE: [AtomicI16; OSC_POINTS] = [const { AtomicI16::new(0) }; OSC_POINTS];

pub fn set_gains(gains: [f32; BANDS]) {
    for (slot, g) in GAINS.iter().zip(gains) {
        slot.store((g.clamp(-MAX_DB, MAX_DB) * 10.0) as i32, Ordering::Relaxed);
    }
    VERSION.fetch_add(1, Ordering::Release);
}

pub fn set_preamp(db: f32) {
    PREAMP.store((db.clamp(-MAX_DB, MAX_DB) * 10.0) as i32, Ordering::Relaxed);
    VERSION.fetch_add(1, Ordering::Release);
}

pub fn set_balance(bal: f32) {
    BALANCE.store((bal.clamp(-1.0, 1.0) * 1000.0) as i32, Ordering::Relaxed);
    VERSION.fetch_add(1, Ordering::Release);
}

pub fn spectrum() -> [f32; SPEC_BARS] {
    std::array::from_fn(|i| SPECTRUM[i].load(Ordering::Relaxed) as f32 / 1000.0)
}

pub fn oscilloscope() -> [f32; OSC_POINTS] {
    std::array::from_fn(|i| OSCILLOSCOPE[i].load(Ordering::Relaxed) as f32 / 1000.0)
}

pub fn clear_vis() {
    for s in &SPECTRUM {
        s.store(0, Ordering::Relaxed);
    }
    for o in &OSCILLOSCOPE {
        o.store(0, Ordering::Relaxed);
    }
}

fn gains() -> [f32; BANDS] {
    std::array::from_fn(|i| GAINS[i].load(Ordering::Relaxed) as f32 / 10.0)
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Biquad {
    /// Peaking filter from the RBJ audio EQ cookbook (Q ≈ 1.4 for 10-band octave spacing).
    fn peaking(freq: f32, gain_db: f32, rate: f32) -> Self {
        let freq = freq.min(rate * 0.45);
        let a = 10f32.powf(gain_db / 40.0);
        let w = 2.0 * std::f32::consts::PI * freq / rate;
        let alpha = w.sin() / (2.0 * 1.41);
        let a0 = 1.0 + alpha / a;
        Biquad {
            b0: (1.0 + alpha * a) / a0,
            b1: -2.0 * w.cos() / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }
}

pub struct Equalizer<S> {
    input: S,
    version: u32,
    channels: usize,
    rate: u32,
    channel: usize,
    active: [bool; BANDS],
    preamp: f32,
    bal_l: f32,
    bal_r: f32,
    filters: [Biquad; BANDS],
    /// Per channel and band: the two delay values of a transposed direct form II.
    state: Vec<[[f32; 2]; BANDS]>,
    // Mono frame accumulator for real-time spectrum / oscilloscope.
    frame_sum: f32,
    vis_buf: [f32; FFT_N],
    vis_pos: usize,
    fft_re: [f32; FFT_N],
    fft_im: [f32; FFT_N],
}

impl<S: Source> Equalizer<S> {
    pub fn new(input: S) -> Self {
        Equalizer {
            input,
            version: 0,
            channels: 0,
            rate: 0,
            channel: 0,
            active: [false; BANDS],
            preamp: 1.0,
            bal_l: 1.0,
            bal_r: 1.0,
            filters: [Biquad::default(); BANDS],
            state: vec![],
            frame_sum: 0.0,
            vis_buf: [0.0; FFT_N],
            vis_pos: 0,
            fft_re: [0.0; FFT_N],
            fft_im: [0.0; FFT_N],
        }
    }

    fn configure(&mut self, version: u32) {
        let channels = self.input.channels().get() as usize;
        let rate = self.input.sample_rate().get();
        if channels != self.channels || rate != self.rate {
            self.state = vec![[[0.0; 2]; BANDS]; channels];
            self.channel = 0;
            self.frame_sum = 0.0;
        }
        (self.channels, self.rate, self.version) = (channels, rate, version);
        let gains = gains();
        for i in 0..BANDS {
            self.active[i] = gains[i].abs() >= 0.05;
            self.filters[i] = Biquad::peaking(FREQS[i], gains[i], rate as f32);
        }
        // Leave headroom for the loudest boost + user preamp.
        let boost = gains.iter().cloned().fold(0.0f32, f32::max);
        let user_pre = PREAMP.load(Ordering::Relaxed) as f32 / 10.0;
        self.preamp = 10f32.powf((user_pre - boost) / 20.0).min(2.0);
        let bal = BALANCE.load(Ordering::Relaxed) as f32 / 1000.0;
        self.bal_l = (1.0 - bal).clamp(0.0, 1.0);
        self.bal_r = (1.0 + bal).clamp(0.0, 1.0);
    }

    fn analyze(&mut self) {
        // Oscilloscope: 32 evenly spaced samples.
        let step = FFT_N / OSC_POINTS;
        for i in 0..OSC_POINTS {
            let s = self.vis_buf[i * step].clamp(-1.0, 1.0);
            OSCILLOSCOPE[i].store((s * 1000.0) as i16, Ordering::Relaxed);
        }

        // Apply Hann window and run in-place radix-2 FFT.
        for i in 0..FFT_N {
            let w =
                0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_N - 1) as f32).cos());
            self.fft_re[i] = self.vis_buf[i] * w;
            self.fft_im[i] = 0.0;
        }
        fft_radix2(&mut self.fft_re, &mut self.fft_im);

        // Map bins 1..FFT_N/2 into SPEC_BARS logarithmic bands (60 Hz .. ~16 kHz).
        let rate = self.rate.max(8000) as f32;
        let max_bin = FFT_N / 2 - 1;
        let f_min = 55.0f32;
        let f_max = (rate * 0.45).min(16500.0).max(f_min * 2.0);
        let ratio = (f_max / f_min).powf(1.0 / SPEC_BARS as f32);
        let mut lo_f = f_min;
        for b in 0..SPEC_BARS {
            let hi_f = lo_f * ratio;
            let lo = ((lo_f * FFT_N as f32 / rate).floor() as usize).clamp(1, max_bin);
            let hi = ((hi_f * FFT_N as f32 / rate).ceil() as usize).clamp(lo, max_bin);
            let mut peak = 0.0f32;
            for k in lo..=hi {
                let mag = (self.fft_re[k] * self.fft_re[k] + self.fft_im[k] * self.fft_im[k])
                    .sqrt()
                    / (FFT_N as f32 * 0.25);
                if mag > peak {
                    peak = mag;
                }
            }
            // Convert magnitude to dB-scaled 0..1 bar height.
            let db = 20.0 * (peak + 1e-6).log10();
            let norm = ((db + 52.0) / 52.0).clamp(0.0, 1.0);
            let prev = SPECTRUM[b].load(Ordering::Relaxed) as f32 / 1000.0;
            let smooth = if norm > prev {
                prev * 0.3 + norm * 0.7
            } else {
                prev * 0.78 + norm * 0.22
            };
            SPECTRUM[b].store((smooth * 1000.0) as u16, Ordering::Relaxed);
            lo_f = hi_f;
        }
    }
}

fn fft_radix2(re: &mut [f32; FFT_N], im: &mut [f32; FFT_N]) {
    let mut j = 0usize;
    for i in 1..FFT_N {
        let mut bit = FFT_N >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= FFT_N {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let (wlen_re, wlen_im) = (ang.cos(), ang.sin());
        let half = len / 2;
        for start in (0..FFT_N).step_by(len) {
            let (mut w_re, mut w_im) = (1.0f32, 0.0f32);
            for k in 0..half {
                let u_re = re[start + k];
                let u_im = im[start + k];
                let v_re = re[start + k + half] * w_re - im[start + k + half] * w_im;
                let v_im = re[start + k + half] * w_im + im[start + k + half] * w_re;
                re[start + k] = u_re + v_re;
                im[start + k] = u_im + v_im;
                re[start + k + half] = u_re - v_re;
                im[start + k + half] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
            }
        }
        len <<= 1;
    }
}

impl<S: Source> Iterator for Equalizer<S> {
    type Item = S::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let mut x = self.input.next()?;
        if self.channel == 0 {
            let version = VERSION.load(Ordering::Acquire);
            if version != self.version
                || self.input.channels().get() as usize != self.channels
                || self.input.sample_rate().get() != self.rate
            {
                self.configure(version);
            }
        }
        let ch = self.channel;
        let state = &mut self.state[ch];
        self.channel = (ch + 1) % self.channels;
        x *= self.preamp;
        for i in 0..BANDS {
            if !self.active[i] {
                continue;
            }
            let f = &self.filters[i];
            let s = &mut state[i];
            let y = f.b0 * x + s[0];
            s[0] = f.b1 * x - f.a1 * y + s[1];
            s[1] = f.b2 * x - f.a2 * y;
            x = y;
        }
        if self.channels >= 2 {
            if ch == 0 {
                x *= self.bal_l;
            } else if ch == 1 {
                x *= self.bal_r;
            }
        }
        self.frame_sum += x;
        if self.channel == 0 {
            self.vis_buf[self.vis_pos] = self.frame_sum / self.channels.max(1) as f32;
            self.frame_sum = 0.0;
            self.vis_pos += 1;
            if self.vis_pos >= FFT_N {
                self.vis_pos = 0;
                self.analyze();
            }
        }
        Some(x)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.input.size_hint()
    }
}

impl<S: Source> Source for Equalizer<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.input.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.input.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.input.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.input.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.state.fill([[0.0; 2]; BANDS]);
        self.vis_pos = 0;
        self.frame_sum = 0.0;
        self.input.try_seek(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn level(freq: f32, gains: [f32; BANDS]) -> f32 {
        set_gains(gains);
        set_preamp(0.0);
        set_balance(0.0);
        let rate = 44100;
        let samples: Vec<f32> = (0..rate)
            .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin() * 0.1)
            .collect();
        let source = rodio::buffer::SamplesBuffer::new(
            ChannelCount::new(1).unwrap(),
            SampleRate::new(rate).unwrap(),
            samples,
        );
        let out: Vec<f32> = Equalizer::new(source).collect();
        (out[rate as usize / 2..].iter().map(|s| s * s).sum::<f32>() / (rate as f32 / 2.0)).sqrt()
    }

    #[test]
    fn boosts_only_the_chosen_band() {
        let _guard = LOCK.lock().unwrap();
        let flat = level(60.0, [0.0; BANDS]);
        let mut g = [0.0; BANDS];
        g[0] = 6.0;
        let bass = level(60.0, g);
        let treble = level(12000.0, g);
        assert!((bass / flat - 1.0).abs() < 0.08, "{bass} vs {flat}");
        assert!((treble / flat - 0.5).abs() < 0.08, "{treble} vs {flat}");
        set_gains([0.0; BANDS]);
    }

    #[test]
    fn spectrum_reacts_to_audio_and_balance_pans() {
        let _guard = LOCK.lock().unwrap();
        clear_vis();
        set_gains([0.0; BANDS]);
        set_preamp(0.0);
        set_balance(1.0); // full right
        let rate = 44100;
        let mut samples = Vec::with_capacity(4096 * 2);
        for i in 0..4096 {
            let v = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / rate as f32).sin() * 0.5;
            samples.push(v);
            samples.push(v);
        }
        let source = rodio::buffer::SamplesBuffer::new(
            ChannelCount::new(2).unwrap(),
            SampleRate::new(rate).unwrap(),
            samples,
        );
        let out: Vec<f32> = Equalizer::new(source).collect();
        // Left channel should be silenced, right channel active.
        let left_rms: f32 = out.iter().step_by(2).map(|s| s * s).sum::<f32>().sqrt();
        let right_rms: f32 = out
            .iter()
            .skip(1)
            .step_by(2)
            .map(|s| s * s)
            .sum::<f32>()
            .sqrt();
        assert!(left_rms < 1e-3, "expected left silenced, got {left_rms}");
        assert!(right_rms > 5.0, "expected right active, got {right_rms}");
        let spec = spectrum();
        let peak = spec.iter().cloned().fold(0.0f32, f32::max);
        assert!(peak > 0.3, "expected spectrum activity, got {peak}");
        set_balance(0.0);
        clear_vis();
    }
}
