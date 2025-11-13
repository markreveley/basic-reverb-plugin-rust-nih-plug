use nih_plug::prelude::*;
use std::sync::Arc;

/// A basic reverb plugin using a simple Schroeder reverb algorithm
struct BasicReverb {
    params: Arc<BasicReverbParams>,
    // Comb filters (parallel)
    comb_buffers: Vec<Vec<f32>>,
    comb_indices: Vec<usize>,
    comb_feedback: Vec<f32>,
    // Allpass filters (series)
    allpass_buffers: Vec<Vec<f32>>,
    allpass_indices: Vec<usize>,
}

#[derive(Params)]
struct BasicReverbParams {
    #[id = "mix"]
    pub mix: FloatParam,

    #[id = "room_size"]
    pub room_size: FloatParam,

    #[id = "damping"]
    pub damping: FloatParam,
}

impl Default for BasicReverb {
    fn default() -> Self {
        // Comb filter delay times in samples (at 44.1kHz)
        let comb_delays = vec![1557, 1617, 1491, 1422, 1277, 1356, 1188, 1116];
        let num_combs = comb_delays.len();

        // Allpass filter delay times
        let allpass_delays = vec![225, 556, 441, 341];
        let num_allpass = allpass_delays.len();

        Self {
            params: Arc::new(BasicReverbParams::default()),
            comb_buffers: comb_delays.iter().map(|&size| vec![0.0; size]).collect(),
            comb_indices: vec![0; num_combs],
            comb_feedback: vec![0.0; num_combs],
            allpass_buffers: allpass_delays.iter().map(|&size| vec![0.0; size]).collect(),
            allpass_indices: vec![0; num_allpass],
        }
    }
}

impl Default for BasicReverbParams {
    fn default() -> Self {
        Self {
            mix: FloatParam::new(
                "Mix",
                0.3,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(2))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            room_size: FloatParam::new(
                "Room Size",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(2))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            damping: FloatParam::new(
                "Damping",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(2))
            .with_string_to_value(formatters::s2v_f32_percentage()),
        }
    }
}

impl Plugin for BasicReverb {
    const NAME: &'static str = "Basic Reverb";
    const VENDOR: &'static str = "Your Name";
    const URL: &'static str = "https://yourdomain.com";
    const EMAIL: &'static str = "your@email.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
    ];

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
    ) -> ProcessStatus {
        let mix = self.params.mix.value();
        let room_size = self.params.room_size.value();
        let damping = self.params.damping.value();

        // Update comb filter feedback based on room size
        for feedback in &mut self.comb_feedback {
            *feedback = 0.7 + room_size * 0.28; // Range: 0.7 to 0.98
        }

        for mut channel_samples in buffer.iter_samples() {
            let mut left = *channel_samples.get_mut(0).unwrap();
            let mut right = if channel_samples.len() > 1 {
                *channel_samples.get_mut(1).unwrap()
            } else {
                left
            };

            // Store dry signal
            let dry_left = left;
            let dry_right = right;

            // Process through comb filters (parallel)
            let mut comb_out_left = 0.0;
            let mut comb_out_right = 0.0;

            for i in 0..self.comb_buffers.len() {
                let buffer_len = self.comb_buffers[i].len();
                let idx = self.comb_indices[i];

                // Get delayed sample
                let delayed = self.comb_buffers[i][idx];

                // Apply damping (simple low-pass filter)
                let filtered = delayed * (1.0 - damping * 0.5);

                // Comb filter output
                let input = if i % 2 == 0 { left } else { right };
                let output = input + filtered * self.comb_feedback[i];

                // Store in buffer
                self.comb_buffers[i][idx] = output;

                // Accumulate output
                if i % 2 == 0 {
                    comb_out_left += output;
                } else {
                    comb_out_right += output;
                }

                // Update index
                self.comb_indices[i] = (idx + 1) % buffer_len;
            }

            // Average the comb outputs
            comb_out_left /= (self.comb_buffers.len() / 2) as f32;
            comb_out_right /= (self.comb_buffers.len() / 2) as f32;

            // Process through allpass filters (series)
            let mut ap_left = comb_out_left;
            let mut ap_right = comb_out_right;

            for i in 0..self.allpass_buffers.len() {
                let buffer_len = self.allpass_buffers[i].len();
                let idx = self.allpass_indices[i];

                let delayed_left = self.allpass_buffers[i][idx];
                let output_left = -ap_left + delayed_left;
                self.allpass_buffers[i][idx] = ap_left + output_left * 0.5;
                ap_left = output_left;

                self.allpass_indices[i] = (idx + 1) % buffer_len;

                // Use same processing for right channel
                ap_right = -ap_right + delayed_left;
            }

            // Mix wet and dry signals
            left = dry_left * (1.0 - mix) + ap_left * mix;
            right = dry_right * (1.0 - mix) + ap_right * mix;

            // Write back to buffer
            *channel_samples.get_mut(0).unwrap() = left;
            if channel_samples.len() > 1 {
                *channel_samples.get_mut(1).unwrap() = right;
            }
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for BasicReverb {
    const CLAP_ID: &'static str = "com.your-domain.basic-reverb";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A basic reverb plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Reverb,
    ];
}

impl Vst3Plugin for BasicReverb {
    const VST3_CLASS_ID: [u8; 16] = *b"BasicReverbRust!";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Reverb,
    ];
}

nih_plug::nih_export_clap!(BasicReverb);
nih_plug::nih_export_vst3!(BasicReverb);
