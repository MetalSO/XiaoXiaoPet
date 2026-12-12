use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    Original,
    #[default]
    Cute,
    Funny,
    Deep,
}

impl Effect {
    pub const MENU: [(Self, &'static str, &'static str); 4] = [
        (Self::Original, "original", "原声"),
        (Self::Cute, "cute", "可爱"),
        (Self::Funny, "funny", "搞怪"),
        (Self::Deep, "deep", "低沉"),
    ];
    fn speed(self) -> f64 {
        match self {
            Self::Original => 1.,
            Self::Cute => 1.2,
            Self::Funny => 1.45,
            Self::Deep => 0.8,
        }
    }
}

// Analyse 20 ms frames. Retain a short lead-in so soft consonants survive.
#[derive(Default)]
struct Detector {
    samples: Vec<f32>,
    loud: usize,
    quiet: usize,
}
impl Detector {
    fn push(&mut self, frame: &[f32]) -> Option<Vec<f32>> {
        let power = frame.iter().map(|x| x * x).sum::<f32>() / frame.len() as f32;
        self.samples.extend_from_slice(frame);
        if power > 0.012_f32.powi(2) {
            self.loud += 1;
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        if self.loud < 4 && self.quiet >= 3 {
            self.loud = 0;
            let keep = 6 * frame.len();
            self.samples
                .drain(..self.samples.len().saturating_sub(keep));
        }
        if self.samples.len() >= 500 * frame.len() || (self.loud >= 4 && self.quiet >= 30) {
            self.samples
                .truncate(self.samples.len() - self.quiet.saturating_sub(4) * frame.len());
            return Some(std::mem::take(&mut self.samples));
        }
        None
    }
}

enum Event {
    Stop,
    Error,
    Recording,
    Clip(Vec<f32>),
    Finished,
}

#[derive(Clone, Copy, Default)]
pub enum Status {
    #[default]
    Off,
    Connecting,
    Ready,
    Recording,
    Playing(f32),
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Connecting => "正在连接麦克风",
            Self::Ready => "麦克风已开启",
            Self::Recording => "正在听你说",
            Self::Playing(_) => "正在复读",
        }
    }
    pub fn busy(self) -> bool {
        matches!(self, Self::Recording | Self::Playing(_))
    }
}
pub struct Voice {
    pub effect: Effect,
    tx: Sender<Event>,
    status: Receiver<Status>,
    pub current: Status,
}
impl Drop for Voice {
    fn drop(&mut self) {
        let _ = self.tx.send(Event::Stop);
    }
}
impl Voice {
    pub fn start(effect: Effect) -> Self {
        let (tx, rx) = mpsc::channel();
        let (report, status) = mpsc::channel();
        let sender = tx.clone();
        std::thread::spawn(move || {
            if let Err(e) = run(effect, sender, rx, report) {
                eprintln!("Voice: {e}");
            }
        });
        Self {
            effect,
            tx,
            status,
            current: Status::Connecting,
        }
    }
    pub fn poll(&mut self) -> bool {
        loop {
            match self.status.try_recv() {
                Ok(status) => self.current = status,
                Err(mpsc::TryRecvError::Empty) => return true,
                Err(_) => return false,
            }
        }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn run(
    effect: Effect,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    report: Sender<Status>,
) -> Result<()> {
    let host = cpal::default_host();
    let mic = host.default_input_device().ok_or("no microphone")?;
    let speaker = host.default_output_device().ok_or("no output")?;
    let input = mic.default_input_config()?;
    let output = speaker.default_output_config()?;
    let step = effect.speed() * input.sample_rate().0 as f64 / output.sample_rate().0 as f64;
    loop {
        // Let the previous output drain before opening the microphone.
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(Event::Stop) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            _ => return Err("audio device failed".into()),
        }
        let stream = match input.sample_format() {
            SampleFormat::F32 => capture::<f32>,
            SampleFormat::I16 => capture::<i16>,
            SampleFormat::I32 => capture::<i32>,
            _ => return Err("unsupported microphone format".into()),
        }(&mic, input.config(), tx.clone())?;
        stream.play()?;
        report.send(Status::Ready)?;
        let clip = loop {
            match rx.recv()? {
                Event::Recording => report.send(Status::Recording)?,
                Event::Clip(clip) => break clip,
                Event::Stop => return Ok(()),
                _ => return Err("capture failed".into()),
            }
        };
        drop(stream);
        let stream = match output.sample_format() {
            SampleFormat::F32 => playback::<f32>,
            SampleFormat::I16 => playback::<i16>,
            SampleFormat::I32 => playback::<i32>,
            _ => return Err("unsupported output format".into()),
        }(
            &speaker,
            output.config(),
            tx.clone(),
            clip,
            step,
            report.clone(),
        )?;
        stream.play()?;
        match rx.recv()? {
            Event::Stop => return Ok(()),
            Event::Finished => (),
            _ => return Err("playback failed".into()),
        }
        drop(stream);
    }
}

fn capture<T: SizedSample>(
    device: &Device,
    config: StreamConfig,
    tx: Sender<Event>,
) -> Result<Stream>
where
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let size = config.sample_rate.0 as usize / 50;
    let mut frame = Vec::with_capacity(size);
    let mut detector = Detector::default();
    detector.samples.reserve(size * 500);
    let errors = tx.clone();
    let mut done = false;
    Ok(device.build_input_stream(
        &config,
        move |data: &[T], _| {
            if done {
                return;
            }
            for chunk in data.chunks_exact(channels) {
                frame.push(
                    chunk.iter().map(|&s| s.to_sample::<f32>()).sum::<f32>() / channels as f32,
                );
                if frame.len() == size {
                    let was_idle = detector.loud < 4;
                    if let Some(clip) = detector.push(&frame) {
                        done = true;
                        let _ = tx.send(Event::Clip(clip));
                        return;
                    }
                    if was_idle && detector.loud >= 4 {
                        let _ = tx.send(Event::Recording);
                    }
                    frame.clear();
                }
            }
        },
        move |_| {
            let _ = errors.send(Event::Error);
        },
        None,
    )?)
}

fn interpolate(clip: &[f32], pos: f64) -> f32 {
    let i = pos as usize;
    let a = clip.get(i).copied().unwrap_or_default();
    let b = clip.get(i + 1).copied().unwrap_or(a);
    a + (b - a) * pos.fract() as f32
}

fn playback<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    tx: Sender<Event>,
    clip: Vec<f32>,
    step: f64,
    report: Sender<Status>,
) -> Result<Stream> {
    let channels = config.channels as usize;
    let mut pos = 0.;
    let mut level = 0_f32;
    let mut end = clip.len() as f64 + step * config.sample_rate.0 as f64 * 0.15;
    let errors = tx.clone();
    Ok(device.build_output_stream(
        &config,
        move |data: &mut [T], _| {
            let mut peak = 0_f32;
            for chunk in data.chunks_exact_mut(channels) {
                let sample = interpolate(&clip, pos).clamp(-1., 1.);
                peak = peak.max(sample.abs());
                chunk.fill(T::from_sample(sample));
                pos += step;
            }
            level = (level * 0.9).max((peak * 4.).min(1.));
            let _ = report.send(Status::Playing(level));
            if pos >= end {
                end = f64::INFINITY;
                let _ = tx.send(Event::Finished);
            }
        },
        move |_| {
            let _ = errors.send(Event::Error);
        },
        None,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignore_clicks_and_keep_lead_in() {
        let mut d = Detector::default();
        for _ in 0..100 {
            assert!(d.push(&[0.5]).is_none());
            for _ in 0..10 {
                assert!(d.push(&[0.001]).is_none());
            }
        }
        assert_eq!(d.samples.len(), 6);
        for _ in 0..12 {
            assert!(d.push(&[0.1]).is_none());
        }
        for _ in 0..29 {
            assert!(d.push(&[0.]).is_none());
        }
        let clip = d.push(&[0.]).unwrap();
        assert_eq!(clip.len(), 6 + 12 + 4);
        assert_eq!(&clip[6..18], &[0.1; 12]);
    }
    #[test]
    fn continuous_sound_stops_at_ten_seconds() {
        let mut d = Detector::default();
        for _ in 0..499 {
            assert!(d.push(&[0.2; 320]).is_none());
        }
        assert_eq!(d.push(&[0.2; 320]).unwrap().len(), 160_000);
    }
    #[test]
    fn pitch_presets_and_end_padding() {
        let clip = [0., 0.5, 1.];
        for (effect, expected) in [
            (Effect::Original, 0.5),
            (Effect::Deep, 0.4),
            (Effect::Cute, 0.6),
            (Effect::Funny, 0.725),
        ] {
            assert!((interpolate(&clip, effect.speed()) - expected).abs() < 1e-6);
        }
        assert_eq!(interpolate(&clip, 3.), 0.);
    }
}
