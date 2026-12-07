<div align="center">

**한국어** · [English](README.en.md)

<img src="branding/aerorush-logo-full.svg" alt="AERORUSH FPV" width="180" />

# AeroRush Cast

**드론 고글 영상을 모든 화면으로.** &nbsp;·&nbsp; **AERORUSH FPV** (천안 · 아산)

DJI 고글이나 USB 카메라의 실시간 영상을 라즈베리파이 4로 받아서
**TV(HDMI), 브라우저, 생방송(RTSP·SRT·RTMP·UDP), 녹화**로 한 번에 보내는 박스입니다.
설정은 전부 웹 화면에서 합니다.

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-2563eb.svg?style=flat-square)](LICENSE)
[![Raspberry Pi 4](https://img.shields.io/badge/Raspberry%20Pi-4%20Model%20B-c51a4a?style=flat-square&logo=raspberrypi&logoColor=white)](https://www.raspberrypi.com/products/raspberry-pi-4-model-b/)
[![Tested](https://img.shields.io/badge/tested-Raspberry%20Pi%204%20%C2%B7%20Goggles%202%20%C2%B7%20v0.2.0-2ea44f?style=flat-square)](docs/RACE.ko.md#테스트-현황)
[![Based on YStreamer](https://img.shields.io/badge/based%20on-YStreamer-3d8bff?style=flat-square)](https://github.com/YLabs-FPV/YStreamer)

[**⬇️ 다운로드**](https://github.com/devilcg/aerorush-cast/releases/latest) &nbsp;·&nbsp;
[**📖 사용 설명서**](docs/MANUAL.ko.md) &nbsp;·&nbsp;
[**📘 설치 가이드**](docs/INSTALL.ko.md) &nbsp;·&nbsp;
[**🧰 케이스 (STL)**](hardware/case) &nbsp;·&nbsp;
[**🏁 대회·교육 기능**](docs/RACE.ko.md)

</div>

> **AeroRush Cast는 YarosFPV의 [YStreamer](https://github.com/YLabs-FPV/YStreamer)를 GNU GPL v3에 따라 수정한 버전입니다.**
> AERORUSH FPV가 바꾼 것 (2026-12): 이름과 로고, 와이파이 이름 `AeroRush-Cast`, 접속 주소 `aerorush-cast.local`,
> 자체 업데이트 채널 (이 저장소의 릴리스, AERORUSH 키로 서명), 한국어 화면·설치 가이드, 케이스 STL,
> 그리고 대회·교육 기능 (영상 위 글자, RotorHazard, 리플레이, QR 다운로드, 멀티뷰).
> 영상 처리, 출력, 웹 화면은 YStreamer의 작업입니다. 모든 변경은 [CHANGELOG.md](CHANGELOG.md)와 커밋 기록에 있습니다.
> YarosFPV, DJI와 무관합니다.

---

## 🆕 새 기능 — 대회·교육용 (v0.2.0)

> ✅ **테스트 완료 (2026-12):** 라즈베리파이 4 + DJI 고글 2, v0.2.0 SD 이미지에서 기본 기능(HDMI·브라우저·송출·녹화)과 대회·교육 기능 전체(영상 위 글자, RotorHazard, 리플레이, QR 다운로드, 멀티뷰)를 확인했습니다.

FPV 대회와 드론 수업에 맞춘 기능입니다. 웹 화면 왼쪽 메뉴 **대회·교육**에 모여 있어요.

| 기능 | 설명 |
| --- | --- |
| 🏷️ **영상 위 글자** | 파일럿 이름·레이스 시계·랩을 영상에 직접 그려 넣어 TV·생방송·녹화 파일에 모두 남습니다 (한글 지원) |
| ⏱️ **RotorHazard 연동** | 랩 타이머에 연결해 레이스 시계, 랩 기록, 히트의 파일럿 이름을 자동으로 받아옵니다. 박스마다 좌석만 고르면 끝 |
| 🎬 **레이스 자동 녹화** <sup>0.3.0</sup> | 출발 대기에 녹화 시작, 레이스 끝나면 자동 정지 + QR. 진행자가 버튼을 누를 필요가 없어요 |
| 🏆 **베스트 랩 클립** <sup>0.3.0</sup> | 히트마다 내 최고 랩만 잘라서 자동 저장 |
| ⏪ **인스턴트 리플레이** | 방금 지나간 30초(10–60초)를 버튼 하나로 TV·생방송에 다시 보여주거나 클립으로 저장 |
| 🎓 **학생별 녹화 + QR** | 녹화 파일 이름에 학생 이름이 들어가고, 녹화가 끝나면 TV에 QR이 떠서 학생이 휴대폰으로 바로 내려받습니다 |
| 🖥️ **멀티뷰** | 박스 여러 대(최대 4대)의 영상을 한 화면에 2×2로 |
| 📡 **텔레메트리 수집** | 고도·속도 해석을 위한 연구 도구 (개발자 모드) |

<table>
  <tr>
    <td width="50%"><img src="docs/images/race-overlay.png" alt="파일럿 이름, 레이스 시계, 랩이 들어간 녹화 영상" width="100%" /><br /><sub><b>녹화 파일에 그대로 남는 이름·시계·랩</b></sub></td>
    <td width="50%"><img src="docs/images/race-page.png" alt="대회·교육 화면" width="100%" /><br /><sub><b>대회·교육 화면: 파일럿, 시계, 리플레이, 다운로드 QR</b></sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/race-settings.png" alt="대회·교육 설정 화면" width="100%" /><br /><sub><b>설정: 영상 위 글자, RotorHazard 좌석, 리플레이 시간, 멀티뷰</b></sub></td>
    <td width="50%"></td>
  </tr>
</table>

👉 **사용법:** [docs/RACE.ko.md](docs/RACE.ko.md) &nbsp;·&nbsp; 바뀐 점: [CHANGELOG.md](CHANGELOG.md)

## 하는 일

고글을 라즈베리파이 4에 꽂으면 내가 보는 화면을 모두가 같이 봅니다. USB-C 케이블 하나로, 모든 출력이 동시에:

- **HDMI** — TV·모니터·프로젝터에 영상을 띄우고, 위에 우리 로고를 얹을 수 있습니다.
- **브라우저** — 휴대폰·노트북에서 실시간으로 보기 (WebRTC / WebSocket).
- **송출** — RTSP 서버, SRT, RTMP (유튜브·트위치·페이스북), UDP. OBS, VLC, QGroundControl, Mission Planner에서 받을 수 있습니다.
- **방송 믹서** — vMix, OBS, TriCaster가 같은 네트워크에서 알아서 찾는 NDI·OMT 소스.
- **녹화** — MP4 또는 MPEG-TS를 SD카드나 USB 메모리에. 수동, 영상이 들어오면 자동, 또는 버튼으로.

그 밖에 브라우저에서 **에어유닛 카메라 설정** 변경, **고글 배터리와 링크 품질** 표시,
안드로이드 폰의 **DJI Fly 같이 쓰기**, Tailscale·WireGuard **원격 접속**,
그리고 새 버전이 안 켜지면 되돌리는 **서명된 자동 업데이트**를 지원합니다.

모든 설정은 **한국어 웹 화면** `http://aerorush-cast.local` (또는 `http://10.0.0.1`)에서 합니다 (English 전환 가능). 터미널이 필요 없습니다.
생방송은 **유튜브, 치지직, SOOP(숲)**, 트위치, 페이스북을 목록에서 고르고 스트림 키만 넣으면 됩니다.

## 화면

<table>
  <tr>
    <td align="center" width="50%">
      <img src="branding/hdmi-splash.png" alt="HDMI 시작 화면" width="100%" />
      <br /><sub><b>HDMI 시작 화면 (고글 연결 전)</b></sub>
    </td>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="site/public/images/docs/ystreamer-ui/dark/watch-page.webp" />
        <img src="site/public/images/docs/ystreamer-ui/light/watch-page.webp" alt="실시간 영상과 카메라 설정" width="100%" />
      </picture>
      <br /><sub><b>실시간 영상과 카메라 설정</b></sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="site/public/images/docs/ystreamer-ui/dark/recordings-card.webp" />
        <img src="site/public/images/docs/ystreamer-ui/light/recordings-card.webp" alt="기기에 저장된 녹화" width="100%" />
      </picture>
      <br /><sub><b>녹화 목록</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="site/public/images/docs/other-software/obs.webp" alt="SRT로 OBS에 들어온 영상" width="100%" />
      <br /><sub><b>SRT로 OBS에 연결</b></sub>
    </td>
  </tr>
</table>

<sub>웹 화면 캡처는 YStreamer 원본 화면입니다. AeroRush Cast에서는 로고와 이름만 다릅니다.</sub>

## 지원 영상 소스

| 소스 | 포트 | 영상 | 카메라 설정 | 배터리·링크 |
| --- | :---: | :---: | :---: | :---: |
| DJI Goggles 2, Integra, Goggles 3, Goggles N3 | USB-C | ✅ | ✅ | ✅ |
| DJI RC-N2 / RC-N3 조종기 _(실험적)_ | USB-C | ✅ | ❔ | ❔ |
| DJI FPV Goggles V1 / V2 _(실험적)_ | USB-A | ✅ | ❌ | ❌ |
| USB 카메라, 캡처보드, 아날로그 수신기 | USB-A | ✅ | - | - |
| OBS·휴대폰 앱·DJI Fly의 RTMP 스트림 | LAN | ✅ | - | - |

_바꿀 수 있는 카메라 설정은 에어유닛(O3, O4, O4 Pro)에 따라 다릅니다. RC-N 조종기의 카메라 설정과 배터리 표시는 아직 시험되지 않았습니다._

> [!NOTE]
> AeroRush Cast는 (YStreamer와 마찬가지로) 독립 프로젝트이며 DJI와 제휴, 보증, 후원 관계가 없습니다.

## 준비물

- **라즈베리파이 4 Model B** — 지원되는 유일한 보드입니다. 2GB면 충분합니다.
- **microSD 카드** 16GB 이상.
- **GPIO 핀 또는 PoE HAT으로 전원** — USB-C 포트는 고글 전용입니다. 5V 3A 이상.
- 고글용 **USB-C ↔ USB-C 데이터 케이블**, 또는 USB 카메라.

와이파이는 일부러 2.4GHz만 씁니다. 5GHz는 고글 영상 링크가 쓰는 대역입니다.
부품 목록, 전원 배선, 케이스는 [설치 가이드](docs/INSTALL.ko.md)에 있습니다.

## 시작하기

> 📘 **자세한 내용은 [한국어 설치 가이드](docs/INSTALL.ko.md)** — 부품, GPIO 전원 배선, 케이스 STL, SD카드 굽기, 첫 접속, 고글 연결, 문제 해결.

**빈 SD카드에 설치 (추천):**

1. [최신 릴리스](https://github.com/devilcg/aerorush-cast/releases/latest)에서 `aerorush-cast-<버전>.img.xz` 를 받습니다.
2. Raspberry Pi Imager ("Use custom") 또는 balenaEtcher로 SD카드에 굽습니다.
3. 파이를 켜고 와이파이 **`AeroRush-Cast`** (비밀번호 `ystreamer`)에 접속한 뒤 `http://10.0.0.1` 을 엽니다. HDMI 화면에도 접속 정보와 QR코드가 나옵니다.

**이미 설치된 Raspberry Pi OS Lite (64-bit, Trixie)에:**

```sh
curl -fsSL https://github.com/devilcg/aerorush-cast/releases/latest/download/install.sh | sudo sh
```

스크립트가 기기를 확인하고, 바꿀 내용을 보여 준 뒤 물어보고 설치합니다.

출력별 자세한 설정(OBS, VLC, 지상국 등)은 동작이 같은 [YStreamer 문서](https://ystreamer.yarosfpv.com/docs)(영어)를 참고하세요.

## 소스에서 빌드하기

작업은 [mise](https://mise.jdx.dev)로 실행합니다. mise가 Rust, Node, pnpm도 설치합니다.

```sh
# 개발용 웹 화면과 백엔드
mise run frontend:dev
mise run backend:run        # root 권한 필요 (하드웨어, 80번 포트)

# 검사
mise run lint
mise run backend:test

# 배포물
mise run device:package     # .deb 빌드와 서명
mise run image:full         # .deb + SD카드 이미지 (Docker 필요)
```

Debian이나 Raspberry Pi OS에서는 `mise run backend:deps` 가 백엔드 빌드에 필요한 GStreamer 헤더와 실행에 필요한 플러그인·FFmpeg를 설치합니다. 전체 작업 목록은 `mise tasks`.

**릴리스:** GitHub **Actions → Release → Run workflow** 에 새 태그(예: `v0.1.2`)를 넣으면 태그 생성, 빌드, AERORUSH 키 서명, SD카드 이미지까지 만들어 릴리스에 올립니다. 버전은 `device/backend/Cargo.toml` 과 `CHANGELOG.md` 에 먼저 올려 두세요. 서명 키는 저장소 시크릿 `UPDATE_SIGNING_KEY` 에 있습니다.

## 저장소 구성

| 경로 | 내용 |
| --- | --- |
| `docs/INSTALL.ko.md` | 한국어 설치 가이드 |
| `hardware/case/` | 판넬 USB-C 전원 소켓을 단 파이 4 케이스 (STL + OpenSCAD) |
| `branding/` | AERORUSH FPV 로고, HDMI 시작 화면 미리보기 |
| `device/backend/` | AeroRush Cast 서비스 (YStreamer, Rust·GStreamer): 영상, 출력, 웹 서버 |
| `device/frontend/` | 웹 화면 (Svelte), 백엔드에 포함되어 빌드 |
| `device/packaging/` | Debian 패키지, 설치 스크립트, 업데이트 서명 |
| `image/` | SD카드 이미지 빌드 (pi-gen) |
| `site/` | YStreamer 원본 웹사이트와 문서 (Astro) |

## 감사의 말

**AeroRush Cast의 바탕**

- [**YStreamer**](https://github.com/YLabs-FPV/YStreamer) by YarosFPV — 이 프로젝트의 모든 기능.

**YStreamer에 영감을 준 것**

- [**CosmoStreamer**](https://cosmostreamer.com): YStreamer에 영감을 준 상용 송출 박스.
- [**SquirrelCast**](https://xnuclearsquirrel.github.io/SquirrelCast-Public): 비슷한 일을 하는 유료 안드로이드 앱.

**DJI 프로토콜 문서**

- [**samuelsadok/dji_protocol**](https://github.com/samuelsadok/dji_protocol): DJI DUML 프로토콜 문서.
- [**wllm-rbnt/third-eye**](https://github.com/wllm-rbnt/third-eye): Goggles 3 USB 링크 상세 문서.

**사용한 기술**

[GStreamer](https://gstreamer.freedesktop.org)와 [Rust 바인딩](https://gitlab.freedesktop.org/gstreamer/gstreamer-rs) (영상 처리),
[FFmpeg](https://ffmpeg.org) (하드웨어 H.265→H.264 변환), [webrtc-rs](https://github.com/webrtc-rs/webrtc) (저지연 브라우저 보기),
[Tokio](https://tokio.rs)·[Axum](https://github.com/tokio-rs/axum) (웹 서버), [Svelte](https://svelte.dev)·[Tailwind CSS](https://tailwindcss.com)·[Lucide](https://lucide.dev) (웹 화면),
[xterm.js](https://xtermjs.org) (브라우저 터미널), [pi-gen](https://github.com/RPi-Distro/pi-gen) (SD카드 이미지).

## 라이선스

AeroRush Cast는 바탕이 된 YStreamer와 같이 **GNU General Public License v3.0** 자유 소프트웨어입니다. 전문은 [`LICENSE`](LICENSE)를 보세요.

Copyright © 2026 YarosFPV (YStreamer)
수정 부분 Copyright © 2026 AERORUSH FPV. AERORUSH FPV 이름과 로고(`branding/`, `logo.svg`)는 AERORUSH FPV의 것입니다.
