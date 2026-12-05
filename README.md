> **Languages / Idiomas:** **English** | [Español](README.es.md)
> *This project (interface and documentation) is available in both English and Spanish.*

# Carnotaurus Audio

Lightweight, solid-interface edition of the real-time spatial DSP audio processor for Linux on **PipeWire**, built with **Rust + Tauri v2**.

## Key Features
- Real-time spatial DSP engine (7.1, 5.1, 2.1) with reduced GPU overhead and solid UI mode.
- 10-band graphic equalizer, parametric equalizer (PEQ), Auto-Preamp, and 360-degree channel tests.
- Quick Waybar mini-window and optional autostart on login.

## Screenshots

**Carnotaurus Audio** shares the PipeWire spatial DSP engine and tab layout of the **T-Rex Audio Spatial** family, delivered as a lightweight edition with a solid interface and no CAVA visualizer or visual overhead:

- [General View and Equalizer](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h47m15s_screenshot.png)
- [360° Tests and Surround Radar](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h49m41s_screenshot.png)
- [Settings and Styles](https://github.com/huayodogo19-web/trex-audio-spatial/blob/main/docs/screenshots/261205_14h50m05s_screenshot.png)

## Modular Architecture
- `src-tauri/src/`: Rust backend split into 7 functional modules + `dsp/` engine and `pw_node.rs`.
- `src/js/`: 10 native ES modules.
- `src/styles/`: 9 CSS stylesheets (including `solid.css`).

## Local Build (Linux)
```bash
npm install
npm run tauri dev      # Development
npm run tauri build    # Release package
```

## Security and Privacy
- **100% local DSP processing.** No API keys, AI tokens, or embedded credentials.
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
| **T-Rex Audio Spatial** | Linux (`PipeWire`) | Full edition: transparency, dynamic themes, media controls, and CAVA | [v1.0.0](https://github.com/huayodogo19-web/trex-audio-spatial/releases/tag/v1.0.0) |
| **Carnotaurus Audio** | Linux (`PipeWire`) | Lightweight: solid interface, low resource usage, no CAVA | [v1.0.0](https://github.com/huayodogo19-web/carnotaurus-audio/releases/tag/v1.0.0) |
| **Raptor Spatial Audio** | Android | 100% offline, no `INTERNET` permission, `allowBackup=false` | [v1.0.0-snapshot.2](https://github.com/huayodogo19-web/raptor-spatial-audio/releases/tag/v1.0.0-snapshot.2) |

### Verify Integrity (`SHA256SUMS.txt`)

Download your package and `SHA256SUMS.txt` from **Releases** and verify before installing:

```bash
sha256sum -c SHA256SUMS.txt
```

### Linux Installation

- **Arch / CachyOS / EndeavourOS (`.pkg.tar.zst`):** `sudo pacman -U carnotaurus-audio-1.0.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu / Mint (`.deb`):** `sudo apt install ./carnotaurus-audio_1.0.0_amd64.deb`
- **Fedora / openSUSE (`.rpm`):** `sudo dnf install ./carnotaurus-audio-1.0.0-1.x86_64.rpm`
