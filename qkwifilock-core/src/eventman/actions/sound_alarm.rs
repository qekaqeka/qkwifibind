use std::{fmt::Display, fs::File, io::BufReader, path::PathBuf};
use super::Action;
use rodio::{Decoder, DeviceTrait, OutputStream, OutputStreamBuilder, Sink, cpal::traits::HostTrait};
use std::error::Error as StdError;
use rodio::cpal::Host;

#[derive(Debug)]
pub enum Error {
    DeviceNotFound(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DeviceNotFound(name) => write!(f, "Device {} wasn't found", name)
        }
    }
}

impl StdError for Error {}

pub struct SoundAlarmAction {
    sound_file: PathBuf,
    device_name: Option<String>,
}

impl SoundAlarmAction {
    pub fn new(sound_file: PathBuf, device_name: Option<String>) -> Self {
        Self {
            sound_file: sound_file,
            device_name: device_name,
        }
    }

    fn get_out_stream(&self) -> Result<OutputStream, Box<dyn StdError>> {
        if let Some(dev_name) = &self.device_name {
            for dev in Host::default().output_devices()? {
                if dev.name()? == *dev_name {
                    return Ok(OutputStreamBuilder::from_device(dev)?.open_stream()?);
                }
            }

            Err(
                Box::new(Error::DeviceNotFound(dev_name.clone()))
            )
        } else {
            Ok(OutputStreamBuilder::open_default_stream()?)
        }
    }

    fn play(&self) -> Result<(), Box<dyn StdError>> {
        let stream = self.get_out_stream()?;

        let file = File::open(&self.sound_file)?;
        let file = BufReader::new(file);

        let _ = rodio::play(stream.mixer(), file);

        Ok(())
    }
}

impl Action for SoundAlarmAction {
    fn run(&self) -> Result<(), Box<dyn StdError>> {
        self.play()
    }
}
