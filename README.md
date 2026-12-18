> **Languages / Idiomas:** **English** | [Español](README.es.md)
> *This project (interface and documentation) is available in both English and Spanish.*

# Carnotaurus Audio

Lightweight, **Linux-first** solid-interface spatial audio DSP processor for **PipeWire**, built with **Rust + Tauri v2** — with an optional **portable `.exe` preview** for Windows.

## Key Features (v1.2.0)
- **Linux / PipeWire First:** real-time 7.1, 5.1, 2.1, **Speakers (RACE/XTC)**, **Monitor**, and Direct (2.0) modes with `.sofa` HRTF support, passive **Call Auto-Bypass** (0% idle CPU), and selectable **PipeWire Quantum** (`256 / 512 / 1024` frames).
- **Ultra-Light Solid UI:** designed for low-power CPUs and 4 GB RAM machines — zero CAVA visualizer and minimal GPU overhead.
- **Dynamics & Equalization:** **Night Mode**, Loudness, Dialogue Enhancer, Volume Leveler, **L/R Balance**, 10-band graphic EQ, parametric EQ (PEQ), Auto-Preamp, and 360-degree tests.
- **Manual Update Checker:** 0% background network traffic; checks GitHub Releases only when requested.
- **Windows Portable Preview:** single standalone `carnotaurus-audio-windows-portable.exe` (no installer required) using WASAPI/cpal and analytical HRTF for quick testing on Windows.

## Screenshots

**Carnotaurus Audio** shares the spatial DSP architecture of the **T-Rex Audio Spatial** family in a clean, solid-UI edition with minimal resource usage:

- [General View and Equalizer](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h47m15s_screenshot.png)
- [360° Tests and Surround Radar](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h49m41s_screenshot.png)
- [Settings and Styles](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h50m05s_screenshot.png)

## Modular Architecture
- `src-tauri/src/`: Linux PipeWire backend (`pw_node.rs`, `outputs.rs`, `autostart.rs`), portable Windows WASAPI layer (`win_*.rs`), and shared `dsp/` engine (`spatial`, `speakers`, `dynamics`, `biquad`, `chain`).
- `src/js/`: Native ES modules with no bundler.
- `src/styles/`: Solid-UI CSS stylesheets.

## Local Build (Linux)
```bash
npm install
npm run tauri dev      # Development
npm run tauri build    # Release package
```

## Security and Privacy
- **100% local DSP processing.** No API keys, no AI tokens, and zero telemetry.
- Strict validation of subprocesses, `.sofa` paths, and minimal Tauri capabilities (`core:default`).
- Details in [SECURITY.md](SECURITY.md).

## Disclaimer and License
Please review the safe volume guidelines in [DISCLAIMER.md](DISCLAIMER.md).

Distributed under the **MIT** License ([LICENSE](LICENSE)) — provided `AS IS`, without warranty.

## Support the Project
If you find this software useful and want to support independent development, you can buy me a coffee on Ko-fi:

- **Ko-fi:** [https://ko-fi.com/huaydog19](https://ko-fi.com/huaydog19)

> Donations are strictly voluntary and do not constitute a commercial purchase, guaranteed support, or additional warranty (see [DISCLAIMER.md](DISCLAIMER.md)).

## DSP Family and Official Downloads

| Project | Platform | Focus | Release |
|---|---|---|---|
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Full edition: lock-free `rtrb` DSP, XTC/Monitor, Night Mode, dynamic themes, media controls, and CAVA | [v2.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v2.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) + Windows Portable | Lightweight: solid UI, low resource usage, no CAVA, plus portable `.exe` preview for Windows | [v1.2.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.2.0) |
| **Raptor Spatial Audio** | Android | System EQ, multiband dynamics & AutoEQ (`DynamicsProcessing`, 100% offline, no `INTERNET` permission) | [v1.0.0](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0) |

### Verify Integrity (`SHA256SUMS.txt`)

Download your package and `SHA256SUMS.txt` from **Releases** and verify before installing:

```bash
sha256sum -c SHA256SUMS.txt
```

### Linux Installation (Primary)

- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./carnotaurus-audio_1.2.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./carnotaurus-audio-1.2.0-1.x86_64.rpm`
- **Universal Linux (`.AppImage`):** `chmod +x carnotaurus-audio_1.2.0_amd64.AppImage && ./carnotaurus-audio_1.2.0_amd64.AppImage`

### Windows Portable Preview (Secondary — Requires VB-CABLE)

Windows does not expose a native PipeWire-style loopback graph, so the portable build uses **VB-CABLE** to intercept system audio in 3 steps:

1. Install the free [**VB-CABLE Virtual Audio Device**](https://vb-audio.com/Cable/) driver.
2. In Windows Sound Settings, set **`CABLE Input (VB-Audio Virtual Cable)`** as your default playback device.
3. Run `carnotaurus-audio-windows-portable.exe` — it automatically captures from `CABLE Output`, applies the DSP, and outputs to your real headphones or speakers (if you install VB-CABLE while the app is open, it detects it automatically).

> Full `.sofa` HRTF routing, PipeWire Quantum control, and passive Call Auto-Bypass remain exclusive to Linux.
