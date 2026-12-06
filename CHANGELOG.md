# Changelog

## 0.3.0

RotorHazard 자동화 / RotorHazard automation (대회·교육 → 설정 → RotorHazard)

- 레이스마다 자동 녹화: 출발 대기에 시작, 레이스 끝나고 5초 뒤 정지, 끝나면 HDMI에 다운로드 QR
  / Record each race: starts at staging, stops 5 s after the end, then the download QR code
- 베스트 랩 클립: 히트마다 이 좌석의 최고 랩(앞 2초·뒤 1초 포함)을 녹화 폴더에 저장, 더 빠른 랩이 나오면 교체
  / Best lap clips: this seat's best lap of each heat, replaced when a faster one comes

## 0.2.0

대회·교육 기능 / Race & classroom tools (메뉴 "대회·교육")

- 영상 위 글자: 파일럿 이름·레이스 시계·랩을 화면에 그려 넣어 HDMI·브라우저·송출·녹화 모두에 표시 (한글 글꼴 fonts-nanum)
  / Pilot name, race clock and laps drawn into the video itself, so streams and recordings carry them
- RotorHazard 연동: 좌석(노드)을 고르면 레이스 상태·시계·랩·히트의 파일럿을 받아옴 (읽기 전용)
  / RotorHazard timer: race state, clock, laps and the heat's pilot for a chosen seat (read only)
- 인스턴트 리플레이: 최근 10–60초를 메모리에 보관, 모든 출력에 다시 재생하거나 클립으로 저장
  / Instant replay of the last 10–60 s on every output, or saved as a clip
- 학생별 녹화: 파일 이름에 파일럿 이름(한글 가능), 녹화가 끝나면 HDMI에 45초간 다운로드 QR (링크 1시간 유효)
  / Recordings named after the pilot; a download QR code on HDMI after each recording
- 멀티뷰: 다른 박스 최대 4대를 2×2로 한 화면에 / Multiview of up to four other boxes
- 텔레메트리 수집(개발자 도구): 모든 DUML 프레임을 시간·표시와 함께 기록해 내려받기
  / Telemetry capture (developer tools): every DUML frame with times and marks, for finding altitude and speed
- 녹화 파일 기본 접두어 "aerorush" / Default recording prefix "aerorush"
- ✅ 라즈베리파이 4 + 고글 2에서 전체 기능 테스트 완료 / Tested on a Raspberry Pi 4 with Goggles 2

## 0.1.2

- 한국어 웹 화면: 처음엔 한국어로 열리고, 왼쪽 아래 버튼으로 English와 바꿀 수 있어요 (이 브라우저에 기억)
- Korean web interface, switchable to English from the sidebar (remembered per browser)
- RTMP 송출 서비스에 치지직(CHZZK), SOOP(숲) 추가 / CHZZK and SOOP presets for RTMP

## 0.1.1

- AeroRush Cast: AERORUSH FPV name and logo, Wi-Fi "AeroRush-Cast", hostname aerorush-cast.local
- Updates come from github.com/devilcg/aerorush-cast, signed with the AERORUSH key
- Based on YStreamer 0.1.0 by YarosFPV (GPL-3.0)

## 0.1.0

- First release
