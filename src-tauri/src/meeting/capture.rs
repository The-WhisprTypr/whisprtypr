//! Listens to the microphone and to what the computer plays, for as long as a meeting lasts.

use crate::audio::{devices, recording, TARGET_SAMPLE_RATE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// Who is heard: the user, through the microphone, or the others, through the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    You,
    Others,
}

impl Who {
    pub fn name(self) -> &'static str {
        match self {
            Who::You => "you",
            Who::Others => "others",
        }
    }
}

/// A microphone that says nothing for this long was unplugged.
const LOST_AFTER: Duration = Duration::from_secs(4);
const LOOK_EVERY: Duration = Duration::from_secs(4);
/// Sound arrives a little late. Less than this is not a gap.
const LATE: usize = TARGET_SAMPLE_RATE as usize;
const ASLEEP: usize = 30 * TARGET_SAMPLE_RATE as usize;

pub struct Source {
    pub who: Who,
    microphone: Option<String>,
    stream: Stream,
    started: Instant,
    /// Samples handed out so far.
    given: usize,
    heard: Instant,
    looked: Instant,
}

/// Lives on a thread of its own: on some systems a stream must not change threads.
struct Stream {
    samples: Arc<Mutex<Vec<f32>>>,
    running: Arc<AtomicBool>,
    /// The device it listens to, to notice when the computer switches to another.
    device: Option<String>,
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl Source {
    /// `started`: when the meeting began, the same for both sources.
    pub fn open(who: Who, microphone: Option<String>, started: Instant) -> Result<Self, String> {
        let stream = open(who, microphone.as_deref())?;
        let now = Instant::now();
        Ok(Self { who, microphone, stream, started, given: 0, heard: now, looked: now })
    }

    /// New sound. Gaps are filled with silence, so that both sources keep the same time: some
    /// systems send nothing at all while nothing plays.
    ///
    /// The second value is a longer time without sound, in samples: the computer slept.
    pub fn take(&mut self) -> (Vec<f32>, usize) {
        let mut new = std::mem::take(&mut *self.stream.samples.lock().unwrap_or_else(|e| e.into_inner()));
        if !new.is_empty() {
            self.heard = Instant::now();
        }
        let due = (self.started.elapsed().as_secs_f64() * f64::from(TARGET_SAMPLE_RATE)) as usize;
        let have = self.given + new.len();
        if have + ASLEEP < due {
            self.given = due - LATE;
            return (new, due - LATE - have);
        }
        if have + LATE < due {
            new.resize(new.len() + due - LATE - have, 0.0);
        }
        self.given += new.len();
        (new, 0)
    }

    /// Goes on with another device if this one is gone, such as headphones that were taken off.
    pub fn look_after(&mut self) {
        if self.looked.elapsed() < LOOK_EVERY {
            return;
        }
        self.looked = Instant::now();
        let gone = match self.who {
            Who::You => self.heard.elapsed() > LOST_AFTER,
            Who::Others => current_output() != self.stream.device,
        };
        if !gone {
            return;
        }
        match open(self.who, self.microphone.as_deref()) {
            Ok(stream) => {
                log::info!("Meeting: listening to another device for {}", self.who.name());
                self.stream = stream;
                self.heard = Instant::now();
            }
            Err(e) => log::warn!("Meeting: no device for {}: {e}", self.who.name()),
        }
    }
}

fn open(who: Who, microphone: Option<&str>) -> Result<Stream, String> {
    let samples = Arc::new(Mutex::new(Vec::new()));
    let running = Arc::new(AtomicBool::new(true));
    let stream = Stream { samples: samples.clone(), running: running.clone(), device: if who == Who::Others { current_output() } else { None } };
    let microphone = microphone.map(str::to_string);
    let (ready, opened) = mpsc::channel();
    std::thread::spawn(move || {
        let result = match who {
            Who::You => listen_to_microphone(microphone.as_deref(), samples, running, &ready),
            Who::Others => system::listen(samples, running, &ready),
        };
        if let Err(e) = result {
            log::warn!("Meeting: {e}");
            let _ = ready.send(Err(e));
        }
    });
    opened
        .recv_timeout(Duration::from_secs(15))
        .unwrap_or_else(|_| Err("The sound system does not respond".to_string()))?;
    Ok(stream)
}

type Ready = mpsc::Sender<Result<(), String>>;

fn wait_while(running: &AtomicBool) {
    while running.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn listen_to_microphone(name: Option<&str>, samples: Arc<Mutex<Vec<f32>>>, running: Arc<AtomicBool>, ready: &Ready) -> Result<(), String> {
    use cpal::traits::StreamTrait;
    let device = devices::select_input_device(&cpal::default_host(), name)?;
    let stream = recording::build_capture_stream(device, recording::CaptureDeviceKind::Input, samples, running.clone())?;
    stream.play().map_err(|e| format!("The microphone could not start: {e}"))?;
    let _ = ready.send(Ok(()));
    wait_while(&running);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn current_output() -> Option<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().default_output_device().and_then(|device| device.name().ok())
}

#[cfg(target_os = "linux")]
fn current_output() -> Option<String> {
    let output = system::command("pactl").arg("get-default-sink").output().ok()?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Windows lets a program listen to an output as if it were an input.
#[cfg(target_os = "windows")]
mod system {
    use super::*;
    use cpal::traits::StreamTrait;

    pub fn listen(samples: Arc<Mutex<Vec<f32>>>, running: Arc<AtomicBool>, ready: &Ready) -> Result<(), String> {
        let device = devices::select_output_device(&cpal::default_host(), None)?;
        let stream = recording::build_capture_stream(device, recording::CaptureDeviceKind::OutputLoopback, samples, running.clone())?;
        stream.play().map_err(|e| format!("The computer's sound could not be heard: {e}"))?;
        let _ = ready.send(Ok(()));
        wait_while(&running);
        Ok(())
    }
}

/// PulseAudio and PipeWire offer what is played as a "monitor". `parec` belongs to both.
#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use std::io::Read;
    use std::process::{Command, Stdio};

    /// A program of the system, which must not load the libraries of an AppImage.
    pub fn command(program: &str) -> Command {
        let mut command = Command::new(program);
        command.env_remove("LD_LIBRARY_PATH").stdin(Stdio::null()).stderr(Stdio::null());
        command
    }

    pub fn listen(samples: Arc<Mutex<Vec<f32>>>, running: Arc<AtomicBool>, ready: &Ready) -> Result<(), String> {
        let mut child = command("parec")
            .args(["--device=@DEFAULT_MONITOR@", "--format=float32le", "--channels=1", "--latency-msec=100"])
            .arg(format!("--rate={TARGET_SAMPLE_RATE}"))
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| "To hear the others, install the package \"pulseaudio-utils\".".to_string())?;
        let mut sound = child.stdout.take().ok_or("The computer's sound could not be heard")?;
        let _ = ready.send(Ok(()));
        // Reading waits for sound, so somebody else has to end the program.
        let reader = std::thread::spawn({
            let running = running.clone();
            move || {
                let (mut buffer, mut rest) = ([0u8; 6400], Vec::new());
                while running.load(Ordering::SeqCst) {
                    let Ok(count @ 1..) = sound.read(&mut buffer) else { break };
                    rest.extend_from_slice(&buffer[..count]);
                    let whole = rest.len() / 4 * 4;
                    let new = rest.drain(..whole).collect::<Vec<u8>>();
                    let new = new.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                    samples.lock().unwrap_or_else(|e| e.into_inner()).extend(new);
                }
            }
        });
        wait_while(&running);
        let _ = child.kill();
        let _ = child.wait();
        let _ = reader.join();
        Ok(())
    }
}

/// macOS 14.6 and newer.
#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use crate::audio::resample::Resampler;
    use cpal_taps::traits::{DeviceTrait, HostTrait, StreamTrait};

    fn is_supported() -> bool {
        let version = std::process::Command::new("sw_vers").arg("-productVersion").output();
        let version = version.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        let mut numbers = version.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
        (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0)) >= (14, 6)
    }

    pub fn listen(samples: Arc<Mutex<Vec<f32>>>, running: Arc<AtomicBool>, ready: &Ready) -> Result<(), String> {
        if !is_supported() {
            return Err("Hearing the others needs macOS 14.6 or newer.".to_string());
        }
        let device = cpal_taps::default_host().default_output_device().ok_or("This Mac has no sound output")?;
        let config = device.default_output_config().map_err(|e| format!("The computer's sound could not be heard: {e}"))?;
        let channels = usize::from(config.channels()).max(1);
        let mut resampler = Resampler::new(config.sample_rate(), TARGET_SAMPLE_RATE);
        let mut config: cpal_taps::StreamConfig = config.into();
        config.buffer_size = cpal_taps::BufferSize::Default;
        let stream = device
            .build_input_stream(
                config,
                move |data: &[f32], _: &_| {
                    let mono: Vec<f32> = data.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32).collect();
                    let mut new = Vec::with_capacity(mono.len());
                    resampler.process(&mono, &mut new);
                    samples.lock().unwrap_or_else(|e| e.into_inner()).extend(new);
                },
                |e| log::warn!("Meeting: computer sound: {e}"),
                None,
            )
            .map_err(|e| format!("The computer's sound could not be heard. Allow it under System Settings, Privacy & Security, Screen & System Audio Recording. ({e})"))?;
        stream.play().map_err(|e| format!("The computer's sound could not be heard: {e}"))?;
        let _ = ready.send(Ok(()));
        wait_while(&running);
        Ok(())
    }
}
