# AeroRush Cast 설치 가이드 (한국어)

DJI 고글 영상을 라즈베리파이 4로 받아서 **TV(HDMI)·브라우저·OBS·유튜브**로 보내는 박스를 만드는 방법입니다.
AeroRush Cast는 [YStreamer](https://github.com/YLabs-FPV/YStreamer)(YarosFPV, GPL-3.0)를 AERORUSH FPV가 이름과 로고를 바꿔 배포하는 버전이라, 기능과 설정 화면은 YStreamer와 같습니다.

순서: [1. 준비물](#1-준비물) → [2. 전원 배선](#2-전원-배선) → [3. 케이스 출력](#3-케이스-출력-선택) → [4. SD카드 굽기](#4-sd카드-굽기) → [5. 첫 부팅과 접속](#5-첫-부팅과-접속) → [6. 고글 연결](#6-고글-연결) → [7. 활용](#7-활용) → [문제 해결](#문제-해결)

---

## 1. 준비물

| 부품 | 내용 |
|---|---|
| **라즈베리파이 4 Model B** | 2GB면 충분합니다. 지원되는 보드는 파이 4뿐입니다 (파이 5·3·Zero 안 됨). |
| **microSD 카드** | 16GB 이상, A1/A2 등급. 녹화를 많이 하면 **고내구성(블랙박스용)** 카드 추천. 시스템이 8GB를 쓰고 나머지는 설정·녹화용입니다. |
| **5V 3A 전원** | 파이의 USB-C 포트는 고글 전용이라 **GPIO로 전원**을 넣습니다 (아래 2번). |
| **USB-C ↔ USB-C 데이터 케이블** | 고글 ↔ 파이. 충전 전용 케이블은 안 됩니다. |
| **Micro HDMI → HDMI 케이블** | TV·모니터 연결용 (선택). |
| 판넬 끼움형 USB-C 전원 소켓 (2선) | 케이스에 충전기 꽂는 구멍을 만들 때 (선택, 3번). |
| 녹화 버튼, USB 메모리 | 선택. 오래 녹화하면 파란색 USB 3 포트에 exFAT USB 메모리. |

**지원 영상 소스:** DJI Goggles 2 · Goggles Integra · Goggles 3 · Goggles N3 (USB-C), RC-N2/N3 조종기 (실험적), FPV Goggles V1/V2 (실험적, USB-A), USB 카메라·캡처보드·아날로그 수신기 (USB-A).

> ⚠️ **2019년 초기 파이 4 (Rev 1.1)** 는 USB-C 배선 결함이 있어 C to C로 고글이 안 잡힐 수 있습니다.
> 접속 후 **System → About → Board** 에서 확인하세요. Rev 1.1이면 **고글 쪽에** OTG 젠더(USB-C 수 → USB-A 암)를 꽂고, A to C 케이블로 파이 USB-C에 연결합니다.

---

## 2. 전원 배선

파이 4는 원래 USB-C로 전원을 받지만, AeroRush Cast는 그 포트를 **고글 데이터용**으로 씁니다. 그래서 전원은 **GPIO 핀**으로 넣습니다.

| 전원 선 | GPIO 핀 |
|---|---|
| **+5V (빨강)** | **2번 핀** (또는 4번) |
| **GND (검정)** | **6번 핀** |

![GPIO 전원 배선](../site/public/images/docs/diagrams/light/rpi-4b-power.svg)

- **5.1V, 3A 이상** 전원을 쓰세요. 전원이 약하면 영상이 끊기고 고글 연결이 떨어집니다. **Performance** 페이지에 전압 저하 경고가 뜹니다.
- GPIO 전원은 파이의 보호 퓨즈를 거치지 않습니다. **+/− 를 바꿔 꽂으면 보드가 망가지니** 꽂기 전에 멀티미터로 꼭 확인하세요.
- 다른 방법: PoE HAT (랜선으로 전원), 또는 USB-C 전원·데이터 분배기 (동작하지만 비추천).

**판넬 소켓을 쓸 때:** 소켓에 USB-C 충전기를 꽂고 멀티미터로 **빨강-검정 사이가 약 5V인지** 먼저 확인합니다. 2선 소켓 중에는 CC 저항(5.1kΩ)이 없어 USB-C 충전기에서 전원이 안 나오는 제품이 있습니다. 전선 끝은 듀폰 암 단자를 압착하거나, 암-암 점퍼선에 납땜 후 수축튜브로 마감해 GPIO에 꽂습니다.

---

## 3. 케이스 출력 (선택)

[`hardware/case/`](../hardware/case) 에 라즈베리파이 4용 케이스가 있습니다.

| 파일 | 내용 |
|---|---|
| `base.stl` | 바닥. 뒷벽에 판넬 USB-C 전원 소켓 구멍(5V IN), 앞면 GOGGLES(USB-C)·HDMI·오디오, 옆면 USB/이더넷, microSD 슬롯 |
| `lid.stl` | 뚜껑. 30mm 팬 그릴(나사 간격 24mm), 7mm 녹화 버튼 구멍(REC) |
| `usbc_fit_test.stl` | 전원 소켓 구멍 크기 시험판 (12.0×6.4 / 12.4×6.6 / 12.8×7.0) |
| `pi4_goggles_case.scad` | OpenSCAD 원본. 치수 수정용 |

![케이스](../hardware/case/preview-assembly.png)

1. **`usbc_fit_test.stl` 먼저 출력** → 소켓이 딸깍 걸리는 구멍을 고릅니다. 12.4×6.6이 아니면 `.scad`의 `PM_HOLE_W`, `PM_HOLE_H` 를 바꾸고 OpenSCAD에서 `PART = "base"` 로 STL을 다시 뽑습니다.
2. PLA/PETG, 레이어 0.2mm, **서포트 없이**. 바닥은 그대로, 뚜껑은 윗면을 베드에 대고 출력합니다.
3. 파이는 위에서 내려 넣고 M2.5 셀프태핑 나사 4개로 고정합니다. 뚜껑은 끼움식 (헐거우면 `FIT` 값을 0.15로).

---

## 4. SD카드 굽기

> ⚠️ 굽기는 SD카드의 모든 내용을 지웁니다. 새 버전으로 올릴 때는 다시 굽지 말고 [웹 화면에서 업데이트](#업데이트)하세요. 설정과 녹화가 유지됩니다.

1. [최신 릴리스](https://github.com/devilcg/aerorush-cast/releases/latest)에서 **`aerorush-cast-<버전>.img.xz`** 를 받습니다. 압축은 풀지 않아도 됩니다.
2. **Raspberry Pi Imager**:
   1. 장치(Device): **Raspberry Pi 4**
   2. 운영체제(OS): 맨 아래 **Use custom** → 받은 `.img.xz` 선택
   3. SD카드를 고르고 쓰기. (커스텀 이미지라 Imager의 사용자·와이파이 설정 옵션은 쓰지 않습니다. 설정은 부팅 후 웹 화면에서 합니다.)

   **balenaEtcher**를 쓰면: **Flash from file** → `.img.xz` → SD카드 → Flash.
3. SD카드를 파이에 꽂고, 고글(USB-C)·HDMI를 연결한 뒤 전원을 켭니다.

**이미 Raspberry Pi OS Lite (64-bit, Trixie)를 쓰는 파이에 설치하려면:**

```sh
curl -fsSL https://github.com/devilcg/aerorush-cast/releases/latest/download/install.sh | sudo sh
```

스크립트가 기기를 확인하고, 바꿀 내용을 보여 준 뒤 물어보고 설치합니다. 데스크톱 버전 OS는 HDMI를 데스크톱이 차지해서 지원하지 않습니다.

---

## 5. 첫 부팅과 접속

> 첫 부팅은 SD카드에 설정·녹화용 공간을 만드느라 **몇 분** 걸립니다. 다음부터는 빠릅니다.

HDMI가 연결돼 있으면 아래 화면이 뜹니다. 와이파이 이름·비밀번호, 접속용 QR코드, 접속 주소가 다 나옵니다.

![HDMI 시작 화면](../branding/hdmi-splash.png)

**접속 방법 (둘 중 하나)**

- **파이 자체 와이파이** (현장용, 아무것도 없어도 됨)
  - 와이파이: **`AeroRush-Cast`**
  - 비밀번호: **`ystreamer`**
  - 접속 후 브라우저에서 **http://10.0.0.1** (또는 http://aerorush-cast.local)
- **랜선** (집·사무실): 공유기에 연결하면 같은 네트워크의 휴대폰·PC에서 **http://aerorush-cast.local**. 안 열리면 HDMI 화면이나 공유기에 나온 IP 주소로 접속.

> 안드로이드 휴대폰은 `.local` 주소를 못 찾는 경우가 많습니다. 그럴 땐 **10.0.0.1** (자체 와이파이) 또는 IP 주소를 쓰세요.

**처음에 꼭 할 일**

1. **비밀번호 설정** — 처음엔 웹 화면에 비밀번호가 없어 접속한 누구나 설정을 바꿀 수 있습니다. **System → General → Access → Set password…**
2. **와이파이 국가** — **Network → Connectivity** 에서 **South Korea** 선택.
3. **집 와이파이 연결 (선택)** — **Network → Join a network** 를 켜고 **Scan** → 내 와이파이 선택 → 비밀번호 → **Save**. **2.4GHz만** 보입니다 (5GHz는 고글 영상 링크가 쓰는 대역이라 일부러 안 씁니다). 1분 안에 연결이 안 되면 파이가 자체 와이파이를 다시 켭니다.

---

## 6. 고글 연결

1. 고글을 **USB-C ↔ USB-C 데이터 케이블**로 파이의 **USB-C 포트**에 꽂습니다.
2. 드론(에어유닛)을 켜서 **고글에 카메라 영상이 나오게** 합니다. 고글은 실제 카메라 영상이 있을 때만 USB로 영상을 내보냅니다.
3. 웹 화면 **Watch** 페이지와 HDMI에 영상이 나옵니다. 고글 배터리·링크 품질, 카메라 설정도 웹에서 볼 수 있습니다.

- **영상에 OSD(비행 정보)를 빼려면:** 고글 설정 → Camera → Advanced Camera Settings → **Camera View Recording** 끄기.
- **H.265로 오는 링크**는 파이가 H.264로 바꿔서 내보냅니다 (최대 30fps). **Input → Video source** 에 어떤 코덱이 들어왔는지 나옵니다.
- **DJI Fly 같이 쓰기:** 안드로이드 폰을 파이의 **USB-A** 포트에 꽂고, 앱 선택에서 **DJI Fly** 를 고르면 DJI Fly도 그대로 쓰면서 송출·녹화할 수 있습니다 (아이폰 불가).
- **다른 영상 소스** (FPV Goggles V1/V2, USB 카메라, 아날로그 수신기, RTMP): **Input → Video source** 에서 먼저 바꾸고, USB-A 포트에 꽂습니다.

---

## 7. 활용

| 하고 싶은 것 | 어디서 |
|---|---|
| TV에 띄우기, 로고 얹기 | **Display → HDMI** (시작 화면·로고 업로드도 Display 페이지) |
| 휴대폰·노트북으로 보기 | **Watch** 페이지 (WebRTC, 지연 짧음) |
| OBS·VLC로 받기 | RTSP 서버 또는 SRT / UDP |
| 유튜브·트위치·페이스북 생방송 | RTMP 송출 |
| vMix·OBS 자동 인식 | NDI / OMT (NDI 런타임은 처음 켤 때 기기가 받아옴) |
| 녹화 | MP4·MPEG-TS, SD카드나 USB 메모리, 수동·영상 들어오면 자동·버튼 |
| 원격 접속 | WireGuard (이미지에 포함), Tailscale (SSH로 직접 설치) |

각 기능의 자세한 설정은 동작이 같은 [YStreamer 문서](https://ystreamer.yarosfpv.com/docs) (영어)를 참고하세요. 화면의 이름만 AeroRush Cast로 바뀌어 있습니다.

### 업데이트

새 버전이 나오면 웹 화면 **System → Updates** 에 뜹니다. AeroRush Cast는 **이 저장소의 릴리스**에서 업데이트를 받고, **AERORUSH 서명이 맞는 것만** 설치합니다. 새 버전이 제대로 안 켜지면 자동으로 이전 버전으로 되돌아갑니다.

---

## 문제 해결

| 증상 | 확인할 것 |
|---|---|
| HDMI에 아무것도 안 나옴 | micro HDMI 두 포트 중 화면이 연결된 첫 포트를 씁니다. 케이블·TV 입력 확인, 첫 부팅이면 몇 분 기다리기. 설정은 **Display → HDMI** |
| 고글을 꽂아도 영상 없음 | 데이터 케이블인지, 드론이 켜져 고글에 영상이 나오는지, 파이가 **Rev 1.1** 인지 (1번 경고 참고) |
| 영상이 끊기거나 고글 연결이 떨어짐 | 전원이 **5V 3A 이상**인지, **Performance** 페이지에 전압 경고가 있는지 |
| `aerorush-cast.local` 이 안 열림 | 자체 와이파이면 **10.0.0.1**, 랜선이면 HDMI·공유기에 나온 IP로 접속 |
| 집 와이파이가 목록에 없음 | **2.4GHz** 와이파이인지 (5GHz는 안 보임) |
| 웹 비밀번호를 잊음 | SD카드의 `/etc/ystreamer/auth.json` 을 지우면 비밀번호가 없어집니다 |

문제가 계속되면 웹 화면 **System → About → Found a problem?** 에서 기기 정보가 채워진 이슈를 올릴 수 있습니다.

---

AeroRush Cast는 [YStreamer](https://github.com/YLabs-FPV/YStreamer) (© 2026 YarosFPV) 를 GPL-3.0에 따라 수정한 버전입니다. AERORUSH FPV 이름과 로고는 AERORUSH FPV의 것입니다. YarosFPV·DJI와 무관합니다.
