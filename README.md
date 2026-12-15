<h1 align="center">Pianoteq U4 Upright - Upright Piano Modeling Instrument for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7e57c2?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Pianoteq U4 Upright - upright piano VST, physical modeling piano, studio piano plugin, Windows audio instrument</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pianoteq U4 Upright on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🛠️ Setup Button</h2>

<p align="center">
  <a href="https://alokd44.github.io/pianoteq-u4-upright/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-note detune curve editor under the Voicing panel, editable for all 88 keys.
* Fixed a crackle artifact that appeared when switching between presets during audio playback.
* Improved sympathetic resonance rendering speed by roughly 18 percent on multi-core CPUs.
* Removed the legacy DirectX audio output option from the Audio Settings dialog.
* Updated the bundled reverb impulse set to version 4 and migrated existing user impulses.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Per-note detune editor, resonance speedup, DirectX output removed |
| 2026.1 | 2026-01-07 | New room microphone presets, louder pedal noise fix, UI scaling |
| 2025.4 | 2025-11-19 | Soft pedal depth control, preset browser search, crash on mouse release |
| 2025.3 | 2025-09-30 | MIDI mapping import fix, lower CPU on idle, revised cabinet model |
| 2025.2 | 2025-08-12 | Upright cabinet re-voiced, sustain pedal MIDI learn, installer cleanup |

## Core features

* Models the mechanical action, strings, soundboard, and cabinet of a compact upright piano.
* Adjusts voicing parameters such as hammer hardness, unison width, and string length in real time.
* Provides microphone placement presets for close, room, and virtual studio positions.
* Applies continuous pedal behavior for damper, soft, and sustain pedal movement.
* Runs as a VST3, AAX, and standalone Windows application with ASIO and WASAPI output.
* Loads and saves presets in the .ptq format, with drag and drop onto the instrument window.
* Maps MIDI controllers to any parameter through the MIDI Learn and mapping preset system.
* Renders audio offline at sample rates up to 192 kHz and bit depths up to 32-bit float.

## Migration from previous versions

Version 2026.2 drops the DirectX output path and stores audio device preferences in a new JSON file location, so previously saved output selections do not carry over. Old preset files in the .fxp wrapper format still load, but they are converted to .ptq on first save and the original file is left untouched.

Before upgrading, back up your preset folder from `Documents\Pianoteq U4 Upright\Presets` by copying it to another drive, then install the new version over the existing installation as normal. After launch, use File > Import Legacy Presets to pull the old .fxp library into the new format, then reselect your audio device in Audio Settings.

## FAQ

### Can I run the instrument without a MIDI controller?

Yes. The standalone application includes an on-screen keyboard with velocity and pedals, and it also accepts MIDI files dropped onto the instrument window.

### Does Pianoteq U4 Upright support multi-channel output?

Version 2026.2 exposes up to eight discrete output channels, so you can route each microphone pair to a separate track in your DAW.

### How do I move my presets to a second machine?

Copy the entire Presets folder from your Documents directory to the same relative path on the target machine, then launch the instrument and confirm the list refreshes.

### Can the U4 model be layered with other Pianoteq instruments?
​
Yes, both as separate plugin instances and through the built-in layer slots, with independent voicing and microphone settings per layer.

## Notes

Pianoteq is a registered trademark of Modartt SAS. The U4 Upright instrument model and all associated preset, impulse, and cabinet data are the property of Modartt. Windows is a trademark of Microsoft Corporation. This page is an independent release summary and is not published by or affiliated with Modartt.

<!-- m:1a6f537c60 -->

