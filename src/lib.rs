#![feature(portable_simd)]

use nih_plug::{audio_setup, prelude::*};
use std::{simd::f32x2, sync::Arc};

mod filter;

// This is a shortened version of the gain example with most comments removed, check out
// https://github.com/robbert-vdh/nih-plug/blob/master/plugins/examples/gain/src/lib.rs to get
// started

const MAX_BLOCK_SIZE: usize = 64;
// const DELAY_TIME_TEMP: usize = 10000;


struct SimpleDelay {
    params: Arc<SimpleDelayParams>,
    delay: Vec<filter::VariableDelay<f32>>
}

#[derive(Params)]
struct SimpleDelayParams {
    /// The parameter's ID is used to identify the parameter in the wrappred plugin API. As long as
    /// these IDs remain constant, you can rename and reorder these fields as you wish. The
    /// parameters are exposed to the host in the same order they were defined. In this case, this
    /// gain parameter is stored as linear gain while the values are displayed in decibels.
    #[id = "delay"]
    pub delay: FloatParam,

    #[id = "feedback"]
    pub feedback: FloatParam,
}

impl Default for SimpleDelay {
    fn default() -> Self {
        Self {
            params: Arc::new(SimpleDelayParams::default()),

            delay: Vec::new(),
        }
    }
}

impl Default for SimpleDelayParams {
    fn default() -> Self {
        Self {

            delay: FloatParam::new(
                "Delay",
                util::db_to_gain(0.0),
                FloatRange::Linear {
                    min: 0.0,
                    max: 1000.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(50.0))
            .with_unit(" ms"),

            feedback: FloatParam::new(
                "Feedback",
                0.9,
                FloatRange::Linear { min: 0.0, max: 0.9999 },
            )
        }
    }
}

impl Plugin for SimpleDelay {
    const NAME: &'static str = "Simple Delay";
    const VENDOR: &'static str = "Popbot";
    const URL: &'static str = env!("CARGO_PKG_HOMEPAGE");
    const EMAIL: &'static str = "popbotmusic@gmail.com";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // The first audio IO layout is used as the default. The other layouts may be selected either
    // explicitly or automatically by the host or the user depending on the plugin API/backend.
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),

            aux_input_ports: &[],
            aux_output_ports: &[],

            // Individual ports and the layout as a whole can be named here. By default these names
            // are generated as needed. This layout will be called 'Stereo', while a layout with
            // only one input and output channel would be called 'Mono'.
            names: PortNames::const_default(),
        }
    ];


    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;

    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    

    // If the plugin can send or receive SysEx messages, it can define a type to wrap around those
    // messages here. The type implements the `SysExMessage` trait, which allows conversion to and
    // from plain byte buffers.
    type SysExMessage = ();
    // More advanced plugins can use this to run expensive background tasks. See the field's
    // documentation for more information. `()` means that the plugin does not have any background
    // tasks.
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

        let sample_rate = _buffer_config.sample_rate as usize;

        let num_output_channels = _audio_io_layout
                .main_output_channels
                .expect("plugin does not have a main output")
                .get() as usize;

        self.delay.resize(num_output_channels, filter::VariableDelay::default());
        for channel in self.delay.iter_mut() {
            channel.initialize(sample_rate, 1500);
        }
        // Resize buffers and perform other potentially expensive initialization operations here.
        // The `reset()` function is always called right after this function. You can remove this
        // function if you do not need it.

        true
    }

    fn reset(&mut self) {
        // Reset buffers and envelopes here. This can be called from the audio thread and may not
        // allocate. You can remove this function if you do not need it.

        for channel in &mut self.delay {
            channel.reset();
        }
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>,) -> ProcessStatus {
        
        for mut channel_samples in buffer.iter_samples() {
            for (sample, delay) in channel_samples.into_iter().zip(&mut self.delay) {
                // *sample = *sample * 0.5;
                *sample = delay.process(*sample, self.params.delay.smoothed.next(), self.params.feedback.value());
            }
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for SimpleDelay {
    const CLAP_ID: &'static str = "com.your-domain.simple-delay";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("simple delay plugin. stepping stons");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;

    // Don't forget to change these features
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for SimpleDelay {
    const VST3_CLASS_ID: [u8; 16] = *b"Exactly16Chars!!";

    // And also don't forget to change these categories
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}

nih_export_clap!(SimpleDelay);
nih_export_vst3!(SimpleDelay);
