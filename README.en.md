<div align="center">

[한국어](README.md) · **English**

<img src="branding/aerorush-logo-full.svg" alt="AERORUSH FPV" width="180" />

# AeroRush Cast

**Your FPV feed, on every screen.** &nbsp;·&nbsp; by **AERORUSH FPV** (Cheonan · Asan)

Raspberry Pi 4 box that takes the live video from your DJI goggles or a USB
camera and sends it to an HDMI screen, any browser, RTSP/SRT/RTMP/UDP streams
and recordings - all at once, set up from a web interface.

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-2563eb.svg?style=flat-square)](LICENSE)
[![Raspberry Pi 4](https://img.shields.io/badge/Raspberry%20Pi-4%20Model%20B-c51a4a?style=flat-square&logo=raspberrypi&logoColor=white)](https://www.raspberrypi.com/products/raspberry-pi-4-model-b/)
[![Tested](https://img.shields.io/badge/tested-Raspberry%20Pi%204%20%C2%B7%20Goggles%202%20%C2%B7%20v0.2.0-2ea44f?style=flat-square)](docs/RACE.ko.md#테스트-현황)
[![Based on YStreamer](https://img.shields.io/badge/based%20on-YStreamer-3d8bff?style=flat-square)](https://github.com/YLabs-FPV/YStreamer)

[**⬇️ Download**](https://github.com/devilcg/aerorush-cast/releases/latest) &nbsp;·&nbsp;
[**📘 한국어 설치 가이드**](docs/INSTALL.ko.md) &nbsp;·&nbsp;
[**🧰 Case (STL)**](hardware/case)

</div>

> **AeroRush Cast is a modified version of [YStreamer](https://github.com/YLabs-FPV/YStreamer)
> by YarosFPV**, used under the GNU GPL v3. Changes by AERORUSH FPV (2026-12): name and logo,
> Wi-Fi network `AeroRush-Cast`, hostname `aerorush-cast.local`, and an own update channel
> (GitHub releases of this repository, signed with the AERORUSH key). Video, outputs and the
> web interface are YStreamer's work. See [CHANGELOG.md](CHANGELOG.md) and the commit history
> for every change. Not affiliated with YarosFPV or DJI.

---

## 🆕 New: race & classroom tools (v0.2.0)

> ✅ **Tested (2026-12):** on a Raspberry Pi 4 with DJI Goggles 2 and the v0.2.0 SD image: the core outputs (HDMI, browser, streams, recording) and all race & classroom tools (text on the video, RotorHazard, replay, QR download, multiview).

- 🏷️ **Text on the video** — pilot name, race clock and laps drawn into the picture, so TV, live streams and recordings all carry them
- ⏱️ **RotorHazard** — race clock, laps and the heat's pilot from a RotorHazard timer; pick a seat per box
- 🎬 **Record each race** (0.3.0) — starts at staging, stops after the finish, then a download QR code
- 🏆 **Best lap clips** (0.3.0) — each heat's best lap for this seat, saved automatically
- ⏪ **Instant replay** — show the last 10–60 s again on every output, or save it as a clip
- 🎓 **Per-student recordings + QR** — files named after the pilot; a download QR code on the TV after each recording
- 🖥️ **Multiview** — up to four boxes side by side
- 📡 **Telemetry capture** — a research tool for decoding altitude and speed (developer mode)

<img src="docs/images/race-overlay.png" alt="Pilot name, race clock and laps in a recording" width="60%" />

Guide (Korean): [docs/RACE.ko.md](docs/RACE.ko.md) · [CHANGELOG.md](CHANGELOG.md)

## What it does

Plug your goggles into a Raspberry Pi 4 and everyone else gets to see what you
see. One USB-C cable in, and every output at the same time:

- **HDMI** - the feed on a TV, monitor or projector, with your logo on top.
- **Any browser** - live view on phones and laptops, over WebRTC or WebSocket.
- **Streams** - an RTSP server, plus SRT, RTMP (YouTube, Twitch, Facebook) and
  UDP for OBS, VLC, QGroundControl and Mission Planner.
- **Mixers** - NDI and OMT sources that vMix, OBS and TriCaster find on the
  local network by themselves.
- **Recording** - MP4 or MPEG-TS to the SD card or a USB drive, started by hand,
  automatically when video arrives, or with a physical button.

It also changes the **air unit's camera settings** from the browser, shows the
**goggles' battery and link quality**, passes the goggles' link through to
**DJI Fly** on an Android phone, offers **remote access** through
Tailscale or WireGuard, and **updates itself** with signed releases that roll
back if a new version doesn't start.

Everything is set up from the web interface at `http://aerorush-cast.local`. No
terminal needed.

## See it in action

<table>
  <tr>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="site/public/images/docs/ystreamer-ui/dark/watch-page.webp" />
        <img src="site/public/images/docs/ystreamer-ui/light/watch-page.webp" alt="The Watch page with live video and the camera settings" width="100%" />
      </picture>
      <br /><sub><b>Live view and camera settings</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="branding/hdmi-splash.png" alt="The HDMI splash screen" width="100%" />
      <br /><sub><b>On HDMI, before the goggles connect</b></sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="site/public/images/docs/ystreamer-ui/dark/recordings-card.webp" />
        <img src="site/public/images/docs/ystreamer-ui/light/recordings-card.webp" alt="Recordings on the device" width="100%" />
      </picture>
      <br /><sub><b>Recordings</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="site/public/images/docs/other-software/obs.webp" alt="The feed in OBS over SRT" width="100%" />
      <br /><sub><b>Into OBS over SRT</b></sub>
    </td>
  </tr>
</table>

## Supported inputs

| Source                                        | Port  | Video | Camera settings | Battery & link |
| --------------------------------------------- | :---: | :---: | :-------------: | :------------: |
| DJI Goggles 2, Integra, Goggles 3, Goggles N3 | USB-C |  ✅   |       ✅        |       ✅       |
| DJI RC-N2 / RC-N3 remote _(experimental)_     | USB-C |  ✅   |       ❔        |       ❔       |
| DJI FPV Goggles V1 / V2 _(experimental)_      | USB-A |  ✅   |       ❌        |       ❌       |
| USB cameras, capture sticks, analog receivers | USB-A |  ✅   |        -        |       -        |
| RTMP stream from OBS, a phone app or DJI Fly  |  LAN  |  ✅   |        -        |       -        |

_Which camera settings can be changed depends on the air unit (O3, O4, O4 Pro).
Over an RC-N remote, camera settings and battery haven't been tried yet._

> [!NOTE]
> AeroRush Cast (like YStreamer) is an independent project. It is not affiliated with, endorsed by
> or sponsored by DJI.

## What you need

- **Raspberry Pi 4 Model B** - the only board YStreamer is tested on.
- **A microSD card**, 16 GB or more.
- **Power through the GPIO header or a PoE HAT** - the USB-C port is reserved
  for the goggles while YStreamer is installed.
- **A USB-C to USB-C data cable** for the goggles, or a USB camera.

Wi-Fi runs on 2.4 GHz only, on purpose: 5 GHz is where the goggles' video link
lives. See [What you need](https://ystreamer.yarosfpv.com/docs/getting-started/requirements)
for the details.

## Getting started

> 🇰🇷 **한국어 설치 가이드: [docs/INSTALL.ko.md](docs/INSTALL.ko.md)** — 부품, GPIO 전원 배선, 케이스 STL, SD카드 굽기, 첫 접속, 고글 연결, 문제 해결.

**On a blank SD card (recommended):**

1. [Download the image](https://github.com/devilcg/aerorush-cast/releases/latest) (`aerorush-cast-<version>.img.xz`)
   from the latest release.
2. Flash it with Raspberry Pi Imager ("Use custom") or balenaEtcher.
3. Boot the Pi, join the `AeroRush-Cast` Wi-Fi network (password `ystreamer`) and
   open `http://10.0.0.1`. An HDMI screen shows the details and a QR code too.

**On Raspberry Pi OS Lite (64-bit, Trixie)** that's already set up:

```sh
curl -fsSL https://github.com/devilcg/aerorush-cast/releases/latest/download/install.sh | sudo sh
```

The script checks the device, shows what it will change and asks before
installing.

See the [full documentation](https://ystreamer.yarosfpv.com/docs) for the first
boot, every output, guides for OBS, VLC and ground stations, and common issues.

## Building from source

Tasks run through [mise](https://mise.jdx.dev), which also installs the
toolchains (Rust, Node, pnpm):

```sh
# The web interface and the backend, for development
mise run frontend:dev
mise run backend:run        # as root: the hardware and port 80 need it

# Checks
mise run lint
mise run backend:test

# What ships
mise run device:package     # build and sign the .deb
mise run image:full         # .deb plus the SD card image (needs Docker)
```

On Debian or Raspberry Pi OS, `mise run backend:deps` installs the GStreamer
headers the backend builds against, and the plugins and FFmpeg it runs with. `mise tasks` lists everything else.

Planning to contribute? See [CONTRIBUTING.md](CONTRIBUTING.md) for the dev setup
and how to submit changes.

## Repository layout

| Path                | What's inside                                                       |
| ------------------- | ------------------------------------------------------------------- |
| `docs/INSTALL.ko.md` | Korean install guide (AeroRush Cast) |
| `hardware/case/`    | 3D-printable Pi 4 case with a panel USB-C power socket (STL + OpenSCAD) |
| `branding/`         | AERORUSH FPV logo and HDMI splash preview |
| `device/backend/`   | The AeroRush Cast service (YStreamer's, Rust, GStreamer): video, outputs, web server |
| `device/frontend/`  | The web interface (Svelte), compiled into the backend               |
| `device/packaging/` | The Debian package, install script and update signing               |
| `image/`            | The ready-made SD card image (pi-gen)                               |
| `site/`             | The website and documentation (Astro)                               |

## Acknowledgements

**Inspiration**

- [**CosmoStreamer**](https://cosmostreamer.com): the commercial streaming box that inspired YStreamer.
- [**SquirrelCast**](https://xnuclearsquirrel.github.io/SquirrelCast-Public): a paid Android app that does something similar, and the push to start this project.

**DJI protocol documentation**

- [**samuelsadok/dji_protocol**](https://github.com/samuelsadok/dji_protocol): documentation of the DJI DUML protocol.
- [**wllm-rbnt/third-eye**](https://github.com/wllm-rbnt/third-eye): detailed documentation of the Goggles 3 USB link.

**Built with**

- [**GStreamer**](https://gstreamer.freedesktop.org) and its [Rust bindings](https://gitlab.freedesktop.org/gstreamer/gstreamer-rs): the video handling.
- [**FFmpeg**](https://ffmpeg.org), Raspberry Pi's build: converting H.265 to H.264 in hardware.
- [**webrtc-rs**](https://github.com/webrtc-rs/webrtc): the low-latency browser view.
- [**Tokio**](https://tokio.rs) and [**Axum**](https://github.com/tokio-rs/axum): the web server.
- [**Svelte**](https://svelte.dev), [**Tailwind CSS**](https://tailwindcss.com) and [**Lucide**](https://lucide.dev): the web interface.
- [**xterm.js**](https://xtermjs.org): the in-browser terminal.
- [**pi-gen**](https://github.com/RPi-Distro/pi-gen): building the SD card image on Raspberry Pi OS.

## License

AeroRush Cast is free software, licensed under the **GNU General Public License
v3.0**, like the YStreamer it is built on. See [`LICENSE`](LICENSE) for the full text.

Copyright © 2026 YarosFPV (YStreamer)
Modifications copyright © 2026 AERORUSH FPV. The AERORUSH FPV name and logo
(`branding/`, `logo.svg`) belong to AERORUSH FPV.
