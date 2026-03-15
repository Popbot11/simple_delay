#![feature(portable_simd)]
#![feature(type_info)]

use nih_plug::prelude::*;
use nih_plug_iced::IcedState;
use std::sync::Arc;
use windows::core::w;
use windows::Win32::System::Diagnostics::Debug::OutputDebugStringW;

mod modules;
mod buffer;
mod editor;

use crate::modules::_filter;

// const MAX_BLOCK_SIZE: usize = 64;
// const DELAY_TIME_TEMP: usize = 10000;


struct SimpleDelay {
    params: Arc<SimpleDelayParams>,
    dsp_channels: Vec<modules::_filter::MultiDelay>,
    debug_text: String
}

#[derive(Params)]
struct SimpleDelayParams {

    #[persist = "editor-state"]
    editor_state: Arc<IcedState>,

    /// The parameter's ID is used to identify the parameter in the wrappred plugin API. As long as
    /// these IDs remain constant, you can rename and reorder these fields as you wish. The
    /// parameters are exposed to the host in the same order they were defined.
    
    #[id = "feedback"]
    pub feedback: FloatParam,

    #[id = "delay max"]
    pub delay_max: IntParam,

    #[id = "delay min"]
    pub delay_min: IntParam,
}

impl Default for SimpleDelay {
    fn default() -> Self {
        Self {
            params: Arc::new(SimpleDelayParams::default()),

            // Vector containing an instance of the dsp chain for each channel. in almost all cases this will be 2 (stereo)
            dsp_channels: Vec::new(),

            debug_text: "AAHAGHGHH".to_string()
        }
    }
}

impl Default for SimpleDelayParams {
    fn default() -> Self {
        Self {

            // errs cause editor doesnt have any code in it yet
            editor_state: editor::default_state(),



            feedback: FloatParam::new(
                "Feedback",
                0.9,
                FloatRange::Linear { min: 0.0, max: 0.9999 },
            ),

            delay_max: IntParam::new(
                "delay max",
                10000,
                IntRange::Linear { min: 1, max: 44100 } 
            ),

            delay_min: IntParam::new(
                "delay min",
                1,
                IntRange::Linear { min: 1, max: 44100 }
            )
        }
    }
}

impl Plugin for SimpleDelay {
    const NAME: &'static str = "10 Multi Delay";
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

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(
            self.params.clone(),
            self.debug_text.clone(),
            self.params.editor_state.clone(),
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {

        unsafe { OutputDebugStringW(w!("Initializing Plugin\n")); }

        let sample_rate = _buffer_config.sample_rate as usize;

        let num_output_channels = _audio_io_layout
                .main_output_channels
                .expect("plugin does not have a main output")
                .get() as usize;

        self.dsp_channels.resize(num_output_channels, _filter::MultiDelay::default());
        for channel in &mut self.dsp_channels {
            channel.initialize(sample_rate, sample_rate, 10);
        }
        // Resize buffers and perform other potentially expensive initialization operations here.
        // The `reset()` function is always called right after this function. You can remove this
        // function if you do not need it.

    
        
        

        true
    }

    fn reset(&mut self) {
        // Reset buffers and envelopes here. This can be called from the audio thread and may not
        // allocate. You can remove this function if you do not need it.

        for channel in &mut self.dsp_channels {
            channel.reset();
        }
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>,) -> ProcessStatus {

        for channel_samples in buffer.iter_samples() {
            for (sample, dsp) in channel_samples.into_iter().zip(&mut self.dsp_channels) {
                // *sample = *sample * 0.5;
                // *sample = delay.process(*sample, self.params.delay.smoothed.next(), self.params.feedback.value());
                *sample = dsp.process(
                    *sample, 
                    self.params.delay_min.smoothed.next() as usize, 
                    self.params.delay_max.smoothed.next() as usize, 
                    self.params.feedback.smoothed.next(), 
                    0.0)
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
    const VST3_CLASS_ID: [u8; 16] = *b"PB_Test_Modular_";

    // And also don't forget to change these categories
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}

nih_export_clap!(SimpleDelay);
nih_export_vst3!(SimpleDelay);
