# Basic Reverb Plugin

A simple reverb plugin written in Rust using the nih-plug framework.

## Features

This plugin implements a classic **Schroeder reverb** algorithm with the following components:
- 8 parallel comb filters for creating the reverberant tail
- 4 series allpass filters for diffusion
- Simple damping filter to simulate high-frequency absorption

## Parameters

- **Mix** (0-100%): Controls the wet/dry balance
  - 0% = fully dry signal
  - 100% = fully wet (reverb) signal
  - Default: 30%

- **Room Size** (0-100%): Controls the feedback amount in comb filters
  - Larger values create longer reverb tails
  - Range: 70% to 98% feedback
  - Default: 50%

- **Damping** (0-100%): Controls high-frequency absorption
  - Higher values create darker, more damped reverb
  - Simulates material absorption
  - Default: 50%

## Building

```bash
cargo build --release
```

The plugin binary will be located at:
- **Linux**: `target/release/libbasic_reverb.so`
- **macOS**: `target/release/libbasic_reverb.dylib`
- **Windows**: `target/release/basic_reverb.dll`

## Plugin Formats

This plugin exports both:
- **CLAP** format
- **VST3** format

## Installation

### VST3
Copy the built library to your VST3 plugins folder:
- **Linux**: `~/.vst3/`
- **macOS**: `~/Library/Audio/Plug-Ins/VST3/`
- **Windows**: `C:\Program Files\Common Files\VST3\`

### CLAP
Copy the built library to your CLAP plugins folder:
- **Linux**: `~/.clap/`
- **macOS**: `~/Library/Audio/Plug-Ins/CLAP/`
- **Windows**: `C:\Program Files\Common Files\CLAP\`

## How It Works

The Schroeder reverb is one of the earliest and simplest digital reverb algorithms:

1. **Comb Filters**: Eight parallel comb filters with different delay times create the initial echo density
2. **Allpass Filters**: Four series allpass filters add diffusion without coloring the frequency response
3. **Damping**: A simple lowpass filter in the feedback path simulates natural high-frequency absorption
4. **Stereo**: Odd-numbered comb filters process the left channel, even-numbered process the right channel

## Customization

To modify the plugin:
- Edit delay times in the `comb_delays` and `allpass_delays` vectors in `src/lib.rs:31-35`
- Adjust feedback ranges in `src/lib.rs:125`
- Modify damping characteristics in `src/lib.rs:151`

## License

MIT (or your preferred license)
