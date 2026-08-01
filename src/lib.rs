//? Prelude, contains the essential implicit traits and op. form the package;
//? db_to_gain, turns the raw dB data to Gain-Amp. ratio, as loundness in humans is percived logarithimacilly;
//? `Gain = 10^(dB/20)`, +6 dB/-6 db = + 2.0/- 2.0 gain,
use nih_plug::{prelude::*, util::{db_to_gain}};

//? Arc, Atomic Reference Counter, is just a shared pointer thingy that sort of bypasses the rust's one-ownership,
//? it just keep of adding 1, for each new address share, for an entity, and as soon as the counter drops to 0, it clears the data from the address;
use std::sync::Arc;

struct BasicGain {
    params: Arc<PluginParams>,
}

#[derive(Params)]
struct PluginParams {
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for BasicGain {
    fn default() -> Self {
        Self {
            params: Arc::new(PluginParams::default()),
        }
    }
}

impl Default for PluginParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "gain",
                0.0,
                FloatRange::Linear {
                    min: (-10.0),
                    max: (10.0),
                },
            )
            .with_step_size(0.1)
            .with_smoother(SmoothingStyle::Linear(50.0))
            .with_unit(" db"),
        }
    }
}

impl Plugin for BasicGain {
    const NAME: &'static str = "Basic Gain";
    const VENDOR: &'static str = "TheOakTree";
    const URL: &'static str = " ";
    const EMAIL: &'static str = "bhtkaushal@gmail.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames::const_default(),
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus
    {
        for channel_samples in buffer.iter_samples() {
            let gain = self.params.gain.smoothed.next();
            let gain = db_to_gain(gain);

            for sample in channel_samples {
                *sample *= gain;
            }
        }
        ProcessStatus::Normal
    }

    fn reset(&mut self) {}

    fn deactivate(&mut self) {}

}

impl ClapPlugin for BasicGain {
    const CLAP_ID: &'static str = "com.stecktech.myplug";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("An example plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Mono,
        ClapFeature::Utility,
    ];
}

nih_export_clap!(BasicGain);