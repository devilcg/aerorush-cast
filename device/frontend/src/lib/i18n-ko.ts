// AeroRush Cast: Korean for the web interface (see i18n.ts).
// Keys are the English text exactly as the app shows it, spaces collapsed.
// Product and protocol names (RTSP, WebRTC, YouTube, WireGuard…) stay English.

export const KO: Record<string, string> = {
  // ---------------------------------------------------------------- navigation
  Watch: "보기",
  Input: "입력",
  Display: "화면 출력",
  Streaming: "송출",
  Recording: "녹화",
  Recordings: "녹화 목록",
  Network: "네트워크",
  System: "시스템",
  Performance: "성능",
  Logs: "로그",
  Terminal: "터미널",
  Settings: "설정",
  General: "일반",
  About: "정보",
  Updates: "업데이트",
  Developer: "개발자",
  Diagnostics: "진단",
  Maintenance: "유지 관리",
  Access: "접근",
  Hardware: "하드웨어",
  "Open menu": "메뉴 열기",
  "Close menu": "메뉴 닫기",
  "Log in": "로그인",
  "Log out": "로그아웃",
  "Logged out": "로그아웃했습니다",
  "Needs a login": "로그인 필요",
  "by AERORUSH FPV": "by AERORUSH FPV",

  // ---------------------------------------------------------------- common
  Save: "저장",
  Cancel: "취소",
  Close: "닫기",
  Continue: "계속",
  Delete: "삭제",
  Remove: "제거",
  "Remove…": "제거…",
  Reset: "초기화",
  Discard: "버리기",
  Dismiss: "닫기",
  Change: "변경",
  "Change…": "변경…",
  Clear: "지우기",
  Copy: "복사",
  Copied: "복사했습니다",
  Copying: "복사 중",
  "Copying…": "복사 중…",
  Move: "이동",
  Moved: "이동했습니다",
  Moving: "이동 중",
  Open: "열기",
  Send: "보내기",
  "Sending…": "보내는 중…",
  "Saving…": "저장 중…",
  "Loading…": "불러오는 중…",
  "Loading settings…": "설정을 불러오는 중…",
  "Working…": "처리 중…",
  "Checking…": "확인 중…",
  "Looking…": "찾는 중…",
  "Uploading…": "올리는 중…",
  "Downloading…": "내려받는 중…",
  "Installing…": "설치 중…",
  "Connecting…": "연결 중…",
  "Scanning…": "검색 중…",
  "Ejecting…": "꺼내는 중…",
  Refresh: "새로고침",
  Retry: "다시 시도",
  "Retry now": "지금 다시 시도",
  "Try again": "다시 시도",
  Set: "설정",
  "Set up": "설정하기",
  Enabled: "켜짐",
  On: "켜짐",
  Off: "꺼짐",
  Auto: "자동",
  Automatic: "자동",
  Manual: "수동",
  Normal: "보통",
  Never: "안 함",
  New: "새로 만들기",
  Name: "이름",
  Type: "종류",
  Mode: "모드",
  Status: "상태",
  Source: "소스",
  Size: "크기",
  Total: "합계",
  Version: "버전",
  Device: "기기",
  Devices: "기기",
  Address: "주소",
  Port: "포트",
  Path: "경로",
  Folder: "폴더",
  Files: "파일",
  Format: "형식",
  Video: "영상",
  Camera: "카메라",
  Storage: "저장 공간",
  Memory: "메모리",
  Processor: "프로세서",
  Temperature: "온도",
  Clock: "클럭",
  Power: "전원",
  Signal: "신호",
  Rate: "속도",
  Live: "실시간",
  Offline: "오프라인",
  Connected: "연결됨",
  Connecting: "연결 중",
  "Connection failed": "연결 실패",
  Connect: "연결",
  Disconnect: "연결 끊기",
  Reconnect: "다시 연결",
  Reconnecting: "다시 연결 중",
  Install: "설치",
  Installing: "설치 중",
  Export: "내보내기",
  Import: "가져오기",
  "Import…": "가져오기…",
  Download: "내려받기",
  Check: "확인",
  Scan: "검색",
  Eject: "꺼내기",
  Play: "재생",
  Restart: "다시 시작",
  Reboot: "재부팅",
  Pin: "핀",
  Switch: "스위치",
  Static: "고정",
  Full: "가득 참",
  Fill: "채우기",
  Fit: "맞추기",
  Mirror: "좌우 반전",
  Main: "기본",
  Internal: "내부",
  Fallback: "대체",
  Unlimited: "제한 없음",
  "Not set": "설정 안 됨",
  "Not set up": "설정 안 됨",
  "In use": "사용 중",
  "In use by": "사용 중:",
  "Use default": "기본값 사용",
  "Somewhere else": "다른 곳",
  "Somewhere else…": "다른 곳…",
  "Unsaved changes": "저장 안 된 변경",
  "You have unsaved changes": "저장하지 않은 변경 사항이 있어요",
  "Settings saved": "설정을 저장했습니다",
  "Couldn't load settings": "설정을 불러오지 못했습니다",
  "Couldn't": "실패:",
  "Remembered in this browser.": "이 브라우저에 기억됩니다.",
  Light: "밝게",
  Dark: "어둡게",
  Theme: "테마",
  "Show password": "비밀번호 보기",
  "Hide password": "비밀번호 숨기기",

  // ---------------------------------------------------------------- startup / connection
  "Can't reach the device": "기기에 연결할 수 없어요",
  "Can't reach AeroRush Cast": "AeroRush Cast에 연결할 수 없어요",
  "The device may be starting up or restarting. Trying again every few seconds.":
    "기기가 켜지거나 다시 시작하는 중일 수 있어요. 몇 초마다 다시 연결합니다.",

  // ---------------------------------------------------------------- watch page / player
  "Turn on Live to start watching.": "실시간을 켜면 영상이 보입니다.",
  "Waiting for video": "영상을 기다리는 중",
  "Preview not available yet": "아직 미리보기가 없어요",
  "Viewer limit reached": "시청자 수 제한에 도달했어요",
  "Show stats (S)": "통계 보기 (S)",
  "Hide stats (S)": "통계 숨기기 (S)",
  "Hide stats": "통계 숨기기",
  Stats: "통계",
  "Full screen (F)": "전체 화면 (F)",
  "Exit full screen (F)": "전체 화면 끝내기 (F)",
  "Exit picture in picture (P)": "PIP 끝내기 (P)",
  "Theater mode (T)": "넓게 보기 (T)",
  "Default view (T)": "기본 보기 (T)",
  "Start recording": "녹화 시작",
  "Start recording (Shift+R)": "녹화 시작 (Shift+R)",
  "Stop recording": "녹화 중지",
  "Stop recording (Shift+R)": "녹화 중지 (Shift+R)",
  "Not recording": "녹화 안 함",
  "Recording saved": "녹화를 저장했습니다",
  'To turn off OSD in the video feed, turn off "Camera View Recording" in Settings → Camera → Advanced Camera Settings':
    '영상에서 OSD를 빼려면 고글의 Settings → Camera → Advanced Camera Settings에서 "Camera View Recording"을 끄세요',
  "No aircraft linked": "연결된 기체 없음",
  Buffer: "버퍼",
  Loss: "손실",
  "Packet loss": "패킷 손실",
  Res: "해상도",

  // ---------------------------------------------------------------- input
  "Video source": "영상 소스",
  "DJI goggles / RC-N": "DJI 고글 / RC-N",
  "DJI Goggles 2, Integra, 3 or N3, or an RC-N2 / RC-N3 remote, connected to the USB-C port.":
    "USB-C 포트에 연결한 DJI Goggles 2, Integra, 3, N3 또는 RC-N2 / RC-N3 조종기.",
  "FPV Goggles": "FPV 고글",
  "FPV Goggles V1/V2": "FPV 고글 V1/V2",
  "DJI FPV Goggles V1/V2": "DJI FPV 고글 V1/V2",
  "The first DJI FPV Goggles, V1 or V2, in one of the USB-A ports. Video only: no camera settings, battery or link quality.":
    "USB-A 포트에 꽂은 초기 DJI FPV 고글(V1, V2). 영상만 나오고 카메라 설정, 배터리, 링크 품질은 없습니다.",
  "Experimental: not tried on real hardware by maintainers":
    "실험적: 개발자가 실제 장비로 시험하지 않음",
  "USB camera": "USB 카메라",
  "An analog receiver, HDMI capture stick or webcam in one of the USB-A ports. Its video is encoded to H.264 by the Pi's hardware encoder.":
    "USB-A 포트에 꽂은 아날로그 수신기, HDMI 캡처보드, 웹캠. 영상은 파이의 하드웨어 인코더로 H.264로 압축합니다.",
  "RTMP stream": "RTMP 스트림",
  "A stream pushed over the network by OBS, a phone app or DJI Fly's live streaming. H.264 up to 1080p; the app's sound is left out.":
    "OBS, 휴대폰 앱, DJI Fly 라이브 방송이 네트워크로 보내는 스트림. H.264 최대 1080p, 소리는 빠집니다.",
  "No goggles": "고글 없음",
  "No goggles or remote": "고글·조종기 없음",
  "goggles or remote": "고글 또는 조종기",
  "No goggles found. Plug them into a USB-A port.":
    "고글이 없어요. USB-A 포트에 꽂으세요.",
  "Goggles found, no video yet. Power the aircraft and wait for the picture in the goggles.":
    "고글은 찾았지만 아직 영상이 없어요. 기체 전원을 켜고 고글에 화면이 나올 때까지 기다리세요.",
  "Receiving video.": "영상 수신 중.",
  "Goggles error": "고글 오류",
  "DJI device": "DJI 기기",
  "DJI device found, connecting": "DJI 기기를 찾아 연결하는 중",
  "FPV Goggles, no video": "FPV 고글, 영상 없음",
  "No USB camera": "USB 카메라 없음",
  "No USB camera found. Plug one into a USB-A port.":
    "USB 카메라가 없어요. USB-A 포트에 꽂으세요.",
  "Camera error": "카메라 오류",
  "First one found": "처음 찾은 것",
  "First found": "처음 찾은 것",
  "Best available": "가장 좋은 설정",
  Resolution: "해상도",
  Bitrate: "비트레이트",
  "Keyframe every (s)": "키프레임 간격 (초)",
  "About 6000 for 1080p, 2500 for an analog receiver.":
    "1080p는 약 6000, 아날로그 수신기는 약 2500.",
  "This device sends H.264 itself, so its own bitrate applies.":
    "이 기기는 직접 H.264로 보내서 기기 자체 비트레이트가 적용돼요.",
  "H.264, passed on as it is.": "H.264, 그대로 전달.",
  "H.265, starting the conversion…": "H.265, 변환을 시작하는 중…",
  "Passed through": "그대로 전달",
  "No RTMP stream": "RTMP 스트림 없음",
  "RTMP app": "RTMP 앱",
  "RTMP app, no video": "RTMP 앱, 영상 없음",
  "RTMP input error": "RTMP 입력 오류",
  "Waiting for a stream.": "스트림을 기다리는 중.",
  "Save to start listening. The address to stream to shows here.":
    "저장하면 수신을 시작합니다. 보낼 주소가 여기에 나와요.",
  "Put this in the app's server or URL field and the key below in its stream key field.":
    "앱의 서버(URL) 칸에 이 주소를, 스트림 키 칸에 아래 키를 넣으세요.",
  "at the end: some apps, like DJI Fly, add the key straight after it.":
    "를 지우지 마세요. DJI Fly 같은 일부 앱은 그 바로 뒤에 키를 붙입니다.",
  "Keep the": "주소 끝의",
  "Stream key": "스트림 키",
  "At least 10 characters.": "10자 이상.",
  "Only from": "허용 주소",
  "IP addresses allowed to stream, comma separated. Empty: any device that has the key.":
    "송출을 허용할 IP 주소, 쉼표로 구분. 비우면 키를 가진 모든 기기 허용.",
  "1935 is what apps expect when the URL has none.":
    "주소에 포트가 없으면 앱은 1935를 씁니다.",
  "The stream has B-frames, which add delay. Set B-frames to 0 in the app or encoder for the lowest delay.":
    "스트림에 B-프레임이 있어 지연이 늘어요. 지연을 최소로 하려면 앱이나 인코더에서 B-프레임을 0으로 하세요.",
  "DJI Fly passthrough": "DJI Fly 같이 쓰기",
  "Keep using DJI Fly on an Android phone in a USB-A port while AeroRush Cast streams. iPhone isn't supported.":
    "USB-A 포트에 꽂은 안드로이드 폰에서 DJI Fly를 그대로 쓰면서 AeroRush Cast로 송출합니다. 아이폰은 안 됩니다.",
  "DJI Fly is connected.": "DJI Fly가 연결됐어요.",
  "No phone. Plug an Android phone with DJI Fly into a USB-A port.":
    "폰이 없어요. DJI Fly가 있는 안드로이드 폰을 USB-A 포트에 꽂으세요.",
  "Phone connected, waiting for DJI Fly. Open it, or allow it in the dialog on the phone.":
    "폰이 연결됐고 DJI Fly를 기다리는 중이에요. 앱을 열거나 폰에 뜬 창에서 허용하세요.",
  "Since the service started. Dropped is what the phone was too slow to take, lost what the goggles had no room for.":
    "서비스 시작 이후 기준. '버림'은 폰이 늦어 못 받은 것, '손실'은 고글 쪽에 여유가 없던 것입니다.",
  "iPhones need usbmuxd, which isn't installed. Run":
    "아이폰은 usbmuxd가 필요한데 설치돼 있지 않아요. 실행:",
  "Input button": "입력 전환 버튼",
  "Swap between two inputs with a button or switch. Wire it between the chosen pin and any ground pin.":
    "버튼이나 스위치로 두 입력을 오가며 바꿉니다. 고른 핀과 아무 GND 핀 사이에 연결하세요.",
  "First input": "첫 번째 입력",
  "Second input": "두 번째 입력",
  "Air unit": "에어유닛",
  "Capture the raw stream": "원본 스트림 캡처",
  "Saves the next 8 MB exactly as the goggles send them.":
    "고글이 보내는 다음 8MB를 그대로 저장합니다.",

  // ---------------------------------------------------------------- camera settings
  Exposure: "노출",
  "Exposure compensation": "노출 보정",
  "Metered exposure": "측광 노출",
  Shutter: "셔터",
  "White balance": "화이트 밸런스",
  "Colour temperature": "색온도",
  "Color profile": "색 프로필",
  Sharpness: "선명도",
  "Noise reduction": "노이즈 감소",
  "Anti-flicker": "깜빡임 방지",
  "Aspect ratio": "화면비",
  "Frame rate": "프레임 레이트",
  "Picture size": "화면 크기",
  "Image processing": "영상 처리",
  "4:3 isn't available in 4K": "4K에서는 4:3을 쓸 수 없어요",
  "4:3 needs 60 fps or less": "4:3은 60fps 이하에서만 돼요",
  "Rotate 180°": "180° 회전",

  // ---------------------------------------------------------------- display / HDMI
  "HDMI output": "HDMI 출력",
  "Show video on HDMI": "HDMI에 영상 표시",
  "Screens can be plugged in and out at any time. With none connected, HDMI uses no decoder or CPU.":
    "화면은 언제든 꽂고 뺄 수 있어요. 연결된 화면이 없으면 HDMI는 디코더나 CPU를 쓰지 않습니다.",
  "Automatic picks the sharpest mode up to 1080p, as close to 60 Hz as the screen goes. 4K is limited to 30 Hz.":
    "자동은 화면이 지원하는 범위에서 1080p까지 가장 선명하고 60Hz에 가까운 모드를 고릅니다. 4K는 30Hz까지.",
  "Automatic (best for video)": "자동 (영상에 가장 좋음)",
  "Image scaling": "영상 크기 맞춤",
  Scaling: "크기 맞춤",
  "Freeze on last frame": "마지막 화면에서 멈춤",
  "Grayscale frozen frame": "멈춘 화면을 흑백으로",
  "Like the Fly app, so a frozen picture can't be mistaken for live video.":
    "Fly 앱처럼, 멈춘 화면을 실시간 영상으로 착각하지 않게 합니다.",
  "Splash screen": "시작 화면",
  "Splash screen preview": "시작 화면 미리보기",
  "Splash image updated": "시작 화면 이미지를 바꿨습니다",
  "Back to the default splash screen": "기본 시작 화면으로 되돌리기",
  "Show status over custom image": "내 이미지 위에 상태 표시",
  "Keeps the addresses and connection status visible along the bottom.":
    "화면 아래쪽에 주소와 연결 상태를 계속 보여 줍니다.",
  "Show access point password on screen": "화면에 AP 비밀번호 표시",
  "Upload image": "이미지 올리기",
  "Replace image": "이미지 바꾸기",
  "Drop an image here, or click to choose one":
    "이미지를 여기에 끌어 놓거나 눌러서 고르세요",
  "PNG, WebP or JPEG. Transparency is kept.":
    "PNG, WebP, JPEG. 투명 부분은 그대로 유지됩니다.",
  "That file isn't an image this browser can open":
    "이 브라우저가 열 수 있는 이미지 파일이 아니에요",
  "Couldn't process the image": "이미지를 처리하지 못했습니다",
  Logo: "로고",
  "Your logo": "내 로고",
  "Show logo": "로고 표시",
  "Replace logo": "로고 바꾸기",
  "Logo updated": "로고를 바꿨습니다",
  "Logo removed": "로고를 지웠습니다",
  "Upload a logo for it to appear.": "로고를 올리면 표시됩니다.",
  "Drag the logo to move it, and its corner to resize it.":
    "로고를 끌어 옮기고, 모서리를 끌어 크기를 바꾸세요.",
  "Logo position. Drag it, or use the arrow keys":
    "로고 위치. 끌거나 화살표 키로 옮기세요",
  Opacity: "투명도",
  "Not applied to the goggles' streams and recordings.":
    "고글 영상의 송출과 녹화에는 적용되지 않습니다.",
  "HDMI dropped": "HDMI 끊김",

  // ---------------------------------------------------------------- streaming
  "RTSP server": "RTSP 서버",
  "RTSP URL copied": "RTSP 주소를 복사했습니다",
  "SRT URL copied": "SRT 주소를 복사했습니다",
  "OMT address copied": "OMT 주소를 복사했습니다",
  "Couldn't copy; select the URL and copy it by hand":
    "복사하지 못했어요. 주소를 선택해 직접 복사하세요",
  "Couldn't copy; select the address and copy it by hand":
    "복사하지 못했어요. 주소를 선택해 직접 복사하세요",
  "Server URL": "서버 주소",
  Server: "서버",
  Service: "서비스",
  "Custom server": "직접 입력",
  "rtmp:// or rtmps://, without the stream key.":
    "rtmp:// 또는 rtmps://, 스트림 키는 빼고.",
  "Silent audio track": "무음 오디오 트랙",
  "The goggles and RC-N remotes send no sound, but some platforms refuse or flag streams without audio.":
    "고글과 RC-N 조종기는 소리를 보내지 않지만, 일부 플랫폼은 소리 없는 방송을 거부하거나 경고합니다.",
  "UDP destinations": "UDP 보낼 곳",
  Destinations: "보낼 곳",
  "host:port of each receiver, separated by commas. Up to 8.":
    "받는 곳마다 호스트:포트, 쉼표로 구분. 최대 8개.",
  Caller: "호출(Caller)",
  Listener: "수신 대기(Listener)",
  Passphrase: "암호",
  "Sent unencrypted.": "암호화 없이 보냅니다.",
  "10–79 characters, or empty for none.": "10–79자, 비우면 암호 없음.",
  "Stream ID": "스트림 ID",
  "Receiver address": "받는 곳 주소",
  "More latency, but survives lossy WiFi and firewalls.":
    "지연은 늘지만 불안정한 와이파이와 방화벽에도 잘 버팁니다.",
  "200 on a local network, 500–2000 over the internet.":
    "로컬 네트워크는 200, 인터넷은 500–2000.",
  "Waiting for a receiver": "받는 쪽을 기다리는 중",
  "Waiting for a receiver. Not announced on the network, so add it by address.":
    "받는 쪽을 기다리는 중. 네트워크에 알리지 않으니 주소로 추가하세요.",
  "Trying to reach the receiver…": "받는 쪽에 연결하는 중…",
  "Sending to": "보내는 곳:",
  "Source name": "소스 이름",
  "Shown as HOSTNAME (name) in the list of sources.":
    '소스 목록에 "호스트이름 (이름)"으로 표시됩니다.',
  "A source vMix, OBS (with DistroAV) and TriCaster find on the network.":
    "vMix, OBS(DistroAV), TriCaster가 네트워크에서 찾는 소스.",
  "Open Media Transport, an open alternative to NDI that vMix receives.":
    "Open Media Transport. vMix가 받는, NDI의 공개 대안입니다.",
  "Larger video is scaled down. Each picture is compressed again on the Pi, so bigger costs more processor.":
    "더 큰 영상은 줄입니다. 화면마다 파이에서 다시 압축하므로 클수록 프로세서를 더 씁니다.",
  "At most. 30 halves the work compared with 60.":
    "최대값. 30은 60보다 처리량이 절반입니다.",
  "NDI's runtime is NDI's own software under NDI's licence, so it doesn't come with AeroRush Cast. The device can download it from NDI for you; you'll see NDI's licence before anything is installed.":
    "NDI 런타임은 NDI 라이선스를 따르는 NDI의 소프트웨어라 AeroRush Cast에 들어 있지 않아요. 기기가 NDI에서 대신 내려받을 수 있고, 설치 전에 NDI 라이선스를 보여 줍니다.",
  "NDI's runtime is NDI's own software. Read its licence: nothing is installed unless you accept it, and declining deletes the download.":
    "NDI 런타임은 NDI의 소프트웨어예요. 라이선스를 읽어 보세요. 동의해야 설치되고, 거절하면 내려받은 파일을 지웁니다.",
  "Download from NDI": "NDI에서 내려받기",
  "Downloading from NDI…": "NDI에서 내려받는 중…",
  "Checking the download…": "내려받은 파일 확인 중…",
  "Read NDI's licence": "NDI 라이선스 읽기",
  "Accept and install": "동의하고 설치",
  Decline: "거절",
  "Without internet on the device, upload NDI SDK for Linux, downloaded from":
    "기기에 인터넷이 없으면 다음에서 받은 NDI SDK for Linux를 올리세요:",
  "More about installing it": "설치 방법 더 보기",
  "Viewers and outputs": "시청자와 출력",
  "Browser viewing": "브라우저 시청",
  "WebRTC: lowest latency. WebSocket: steadier frame rate.":
    "WebRTC: 지연이 가장 짧음. WebSocket: 프레임이 더 고름.",
  "Viewer limit": "시청자 수 제한",
  "Every viewer costs CPU. Capping them keeps HDMI output and RTSP smooth.":
    "시청자마다 CPU를 씁니다. 수를 제한하면 HDMI 출력과 RTSP가 부드럽게 유지돼요.",
  "Require password to watch": "시청에 비밀번호 필요",
  "Off: anyone on the network can watch the live view, but not change anything.":
    "꺼짐: 네트워크의 누구나 실시간 화면은 볼 수 있지만 설정은 바꿀 수 없어요.",
  Transport: "전송 방식",
  "TCP only": "TCP만",
  Username: "사용자 이름",
  Password: "비밀번호",

  // ---------------------------------------------------------------- recording
  "Record automatically": "자동 녹화",
  "Records here": "저장 위치",
  "Save to": "저장 위치",
  "SD card": "SD카드",
  "No SD card": "SD카드 없음",
  "File name prefix": "파일 이름 앞부분",
  "Video format": "영상 형식",
  "Both survive a power cut mid-file. MP4 plays anywhere; MPEG-TS is slightly bigger.":
    "둘 다 녹화 중 전원이 끊겨도 파일이 살아남아요. MP4는 어디서나 재생되고, MPEG-TS는 조금 더 큽니다.",
  "One long file": "긴 파일 하나",
  "Keep free": "남겨 둘 공간",
  "Applied to the next recording you start.": "다음 녹화부터 적용됩니다.",
  "Used for the date and time in recording names.":
    "녹화 파일 이름의 날짜와 시간에 씁니다.",
  "No recordings yet.": "아직 녹화가 없어요.",
  "Delete this recording?": "이 녹화를 지울까요?",
  "Copy everything new": "새 파일 모두 복사",
  "Copying recordings": "녹화 복사 중",
  "Grid view": "격자 보기",
  "List view": "목록 보기",
  "Finish writing so the drive can be unplugged":
    "쓰기를 마쳐 드라이브를 안전하게 뺄 수 있게 합니다",
  "The transfer failed.": "옮기기에 실패했어요.",
  "Can't write to": "쓸 수 없음:",
  ". Pick another folder under Settings.": ". 설정에서 다른 폴더를 고르세요.",
  "Record button": "녹화 버튼",
  "Recording light": "녹화 표시등",
  "Push button": "누름 버튼",
  "Use a button or switch": "버튼이나 스위치 사용",
  "Wire it between the chosen pin and any ground pin.":
    "고른 핀과 아무 GND 핀 사이에 연결하세요.",
  "Needs a resistor of about 330 Ω.": "약 330Ω 저항이 필요합니다.",
  "Listening. Press the button or flip the switch to see it register here.":
    "기다리는 중. 버튼을 누르거나 스위치를 바꾸면 여기에 표시됩니다.",
  "Switch closed": "스위치 닫힘",
  "Switch open": "스위치 열림",
  "No light": "표시등 없음",

  // ---------------------------------------------------------------- network
  Connectivity: "연결",
  Country: "국가",
  "Choose where the device is used, so the radio follows the local rules.":
    "기기를 쓰는 나라를 고르세요. 무선이 그 나라 규정을 따릅니다.",
  "Sets which channels and power the radio may use.":
    "무선이 쓸 수 있는 채널과 출력을 정합니다.",
  WiFi: "와이파이",
  "WiFi signal": "와이파이 신호",
  "Access point": "AP(자체 와이파이)",
  "Always broadcast AeroRush Cast's own 2.4 GHz network. Phones and laptops connect to it directly.":
    "AeroRush Cast 자체 2.4GHz 와이파이를 항상 켭니다. 휴대폰과 노트북이 바로 접속해요.",
  "Network name": "네트워크 이름",
  "WPA2, 8 to 63 characters.": "WPA2, 8–63자.",
  "Leave empty for an open network.": "비우면 비밀번호 없는 네트워크가 됩니다.",
  Channel: "채널",
  "2.4 GHz only: 5 GHz is where the goggles' video link runs.":
    "2.4GHz만: 5GHz는 고글 영상 링크가 쓰는 대역입니다.",
  "Join a network": "와이파이 접속",
  "No 2.4 GHz networks found.": "2.4GHz 와이파이를 찾지 못했어요.",
  "Off: WiFi doesn't join any network.": "꺼짐: 와이파이에 접속하지 않습니다.",
  "Off: WiFi is left to the system, using whatever the OS is set up with.":
    "꺼짐: 와이파이는 운영체제 설정을 그대로 씁니다.",
  "Turn the access point off to join a network instead.":
    "와이파이에 접속하려면 AP를 끄세요.",
  "The radio either broadcasts its own network or joins one, not both.":
    "무선은 자체 네트워크를 켜거나 다른 네트워크에 접속하거나, 둘 중 하나만 합니다.",
  "Change WiFi mode?": "와이파이 모드를 바꿀까요?",
  "If you're connected to this page over WiFi, you'll lose the connection. Reconnect using the new settings.":
    "이 페이지에 와이파이로 접속 중이면 연결이 끊겨요. 새 설정으로 다시 접속하세요.",
  "Start the access point if the network below can't be joined within a minute, so you can always reach this page.":
    "아래 네트워크에 1분 안에 접속하지 못하면 AP를 켜서, 언제든 이 페이지에 들어올 수 있게 합니다.",
  "Start the access point when there's no Ethernet or WiFi connection, e.g. unplugged in the field. It stops again once it's not needed.":
    "유선이나 와이파이 연결이 없을 때(예: 현장) AP를 켭니다. 필요 없어지면 다시 꺼져요.",
  "Only starts by itself when the fallback below is on.":
    "아래 대체 기능이 켜져 있을 때만 저절로 켜집니다.",
  "The fallback access point is on.": "대체 AP가 켜져 있어요.",
  "It stays on until the WiFi settings are saved again or the device restarts.":
    "와이파이 설정을 다시 저장하거나 기기를 다시 시작할 때까지 켜져 있습니다.",
  "Turn off the fallback?": "대체 AP를 끌까요?",
  "If Ethernet is unplugged and no WiFi network is joined, e.g. in the field, there will be no way to reach this page until you plug in Ethernet.":
    "유선이 빠져 있고 와이파이에도 접속하지 않으면(예: 현장) 유선을 꽂기 전까지 이 페이지에 들어올 방법이 없어요.",
  "Off: without Ethernet or a joined network, this page can't be reached.":
    "꺼짐: 유선이나 와이파이 연결이 없으면 이 페이지에 들어올 수 없어요.",
  Ethernet: "유선(이더넷)",
  "AeroRush Cast leaves Ethernet alone and uses whatever the OS is set up with.":
    "AeroRush Cast는 유선 설정을 건드리지 않고 운영체제 설정을 그대로 씁니다.",
  "Get an address from the network's router (DHCP).":
    "공유기에서 주소를 받습니다 (DHCP).",
  "Use a fixed address. If you're connected over Ethernet, make sure it's on your network, or you'll need WiFi to get back in.":
    "고정 주소를 씁니다. 유선으로 접속 중이면 내 네트워크 주소인지 확인하세요. 아니면 와이파이로 다시 들어와야 해요.",
  "With the network size, e.g. 192.168.1.50/24.":
    "네트워크 크기까지, 예: 192.168.1.50/24.",
  Gateway: "게이트웨이",
  "DNS servers": "DNS 서버",
  "Separated by commas. Leave empty for none.": "쉼표로 구분. 비우면 없음.",
  "Phone over USB": "USB 연결 폰",
  "Plug in a phone with USB tethering on; nothing to set here.":
    "USB 테더링을 켠 폰을 꽂으세요. 여기서 설정할 것은 없습니다.",
  "Internet through Ethernet": "유선으로 인터넷 연결",
  "Internet through WiFi": "와이파이로 인터넷 연결",
  "Internet through the phone over USB": "USB 폰으로 인터넷 연결",
  "No internet connection": "인터넷 연결 없음",
  "Remote access": "원격 접속",
  "No password is set, so everyone on your Tailscale network can change these settings. Set one under System → General.":
    "비밀번호가 없어서 내 Tailscale 네트워크의 누구나 설정을 바꿀 수 있어요. 시스템 → 일반에서 설정하세요.",
  "Tailscale isn't installed on this device. Over SSH, run:":
    "이 기기에 Tailscale이 설치돼 있지 않아요. SSH로 실행:",
  "Tailscale is installed, but its service isn't running. Over SSH, run:":
    "Tailscale은 설치돼 있지만 서비스가 꺼져 있어요. SSH로 실행:",
  "Then come back to this page.": "그다음 이 페이지로 돌아오세요.",
  "Open this link on any device and sign in. This page follows along by itself.":
    "아무 기기에서 이 링크를 열고 로그인하세요. 이 페이지는 저절로 따라갑니다.",
  "Waiting for you to sign in…": "로그인을 기다리는 중…",
  "Signed in. Waiting for an admin of your Tailscale network to approve this device.":
    "로그인했어요. Tailscale 네트워크 관리자가 이 기기를 승인하기를 기다리는 중입니다.",
  "Signed in, but disconnected": "로그인했지만 연결 끊김",
  "Sign out": "로그아웃",
  "Sign out of Tailscale?": "Tailscale에서 로그아웃할까요?",
  "This device leaves your Tailscale network. If you're reaching this page through Tailscale, you'll lose it, and setting it up again needs a connection from the local network.":
    "이 기기가 Tailscale 네트워크에서 빠집니다. Tailscale로 이 페이지에 접속 중이면 끊기고, 다시 설정하려면 로컬 네트워크에서 접속해야 해요.",
  "Upload configuration": "설정 파일 올리기",
  "Replace configuration": "설정 파일 바꾸기",
  "WireGuard configuration imported": "WireGuard 설정을 가져왔습니다",
  "WireGuard configuration removed": "WireGuard 설정을 지웠습니다",
  "Remove the WireGuard configuration?": "WireGuard 설정을 지울까요?",
  "The tunnel goes down and its keys are deleted from this device. If you're reaching this page through it, you'll lose it.":
    "터널이 내려가고 키가 이 기기에서 지워져요. 터널로 이 페이지에 접속 중이면 끊깁니다.",
  "This configuration sends all of the device's internet traffic through the tunnel, including RTMP and SRT streams it pushes out.":
    "이 설정은 RTMP·SRT 송출을 포함해 기기의 모든 인터넷 트래픽을 터널로 보냅니다.",
  "The configuration has no": "설정 파일에 다음이 없어요:",
  "On, but the server hasn't answered yet":
    "켜졌지만 서버가 아직 응답하지 않아요",
  "On, but the server has stopped answering": "켜졌지만 서버가 응답을 멈췄어요",
  Configuration: "설정 파일",

  // ---------------------------------------------------------------- system
  "Device name": "기기 이름",
  "The system is still called": "시스템 이름은 아직",
  ". Renaming it didn't work; the Logs page says why.":
    "입니다. 이름 바꾸기에 실패했어요. 로그 페이지에 이유가 있습니다.",
  Timezone: "시간대",
  "Require password": "비밀번호 사용",
  "Not set: anyone on the network can change settings.":
    "설정 안 됨: 네트워크의 누구나 설정을 바꿀 수 있어요.",
  "Set password…": "비밀번호 설정…",
  "Remove password": "비밀번호 제거",
  "Current password": "현재 비밀번호",
  "New password": "새 비밀번호",
  "Repeat new password": "새 비밀번호 다시 입력",
  "Passwords don't match": "비밀번호가 서로 달라요",
  "Save password": "비밀번호 저장",
  "Password set. Other browsers need to log in.":
    "비밀번호를 설정했어요. 다른 브라우저는 다시 로그인해야 합니다.",
  "Password changed. Other browsers are logged out.":
    "비밀번호를 바꿨어요. 다른 브라우저는 로그아웃됩니다.",
  "Password removed": "비밀번호를 제거했습니다",
  "Changing anything needs a login. Forgot it? Delete /etc/ystreamer/auth.json on the device.":
    "설정을 바꾸려면 로그인해야 해요. 잊었다면 기기에서 /etc/ystreamer/auth.json 을 지우세요.",
  "Set a password first.": "먼저 비밀번호를 설정하세요.",
  "Allow SSH": "SSH 허용",
  "SSH is on": "SSH 켜짐",
  "SSH is off": "SSH 꺼짐",
  "SSH didn't turn on": "SSH를 켜지 못했어요",
  "SSH didn't turn off": "SSH를 끄지 못했어요",
  "Turn SSH off?": "SSH를 끌까요?",
  "Sessions that are open now end. After that the only way back in is this page.":
    "지금 열린 세션은 끝나요. 그 뒤로는 이 페이지로만 다시 켤 수 있습니다.",
  "SSH password changed": "SSH 비밀번호를 바꿨습니다",
  "For SSH and the device's own login, not for this page.":
    "SSH와 기기 자체 로그인용이에요. 이 페이지용이 아닙니다.",
  "The password is still the one every AeroRush Cast ships with, so anyone on the network can log in. Change it below.":
    "비밀번호가 아직 모든 AeroRush Cast의 기본값이라 네트워크의 누구나 로그인할 수 있어요. 아래에서 바꾸세요.",
  "Restart AeroRush Cast": "AeroRush Cast 다시 시작",
  "Restart AeroRush Cast?": "AeroRush Cast를 다시 시작할까요?",
  "Restarting AeroRush Cast…": "AeroRush Cast를 다시 시작하는 중…",
  "Video stops for a few seconds while the service restarts.":
    "서비스가 다시 시작하는 동안 몇 초간 영상이 멈춰요.",
  "AeroRush Cast isn't running under systemd, so it can't restart itself. Install":
    "AeroRush Cast가 systemd로 실행되지 않아 스스로 다시 시작할 수 없어요. 설치:",
  "to enable restarts and logs.": "(다시 시작과 로그를 쓰려면)",
  "Restart USB link": "USB 연결 다시 시작",
  "Restart the USB link?": "USB 연결을 다시 시작할까요?",
  "Restarting the USB link…": "USB 연결을 다시 시작하는 중…",
  "The goggles link drops and reconnects. Video stops for a few seconds.":
    "고글 연결이 끊겼다가 다시 연결돼요. 몇 초간 영상이 멈춥니다.",
  "Reboot device": "기기 재부팅",
  "Reboot the device?": "기기를 재부팅할까요?",
  "Everything stops for about a minute while it boots.":
    "부팅하는 약 1분 동안 모든 것이 멈춥니다.",
  "Rebooting. This page reconnects when it's back.":
    "재부팅 중. 돌아오면 이 페이지가 다시 연결돼요.",
  "Power off": "전원 끄기",
  "Power off device": "기기 전원 끄기",
  "Power off the device?": "기기 전원을 끌까요?",
  "You'll need physical access to turn it back on.":
    "다시 켜려면 기기에 직접 가야 해요.",
  "Powering off. Wait for the green LED to stop before unplugging.":
    "전원을 끄는 중. 초록 LED가 멈춘 뒤에 전원을 뽑으세요.",
  "Reset all settings?": "모든 설정을 초기화할까요?",
  "Reset to defaults": "기본값으로 초기화",
  "Everything goes back to defaults, including WiFi and RTSP. Camera settings live on the goggles and aren't affected.":
    "와이파이와 RTSP를 포함해 모두 기본값으로 돌아가요. 카메라 설정은 고글에 있어 영향받지 않습니다.",
  "Settings reset": "설정을 초기화했습니다",
  "Export settings": "설정 내보내기",
  "Import settings": "설정 가져오기",
  "Import settings?": "설정을 가져올까요?",
  "All current settings are replaced. If WiFi settings differ, the device may drop off your network.":
    "지금 설정이 모두 바뀌어요. 와이파이 설정이 다르면 기기가 네트워크에서 끊길 수 있습니다.",
  "Settings imported": "설정을 가져왔습니다",
  "Imported, but switched off": "가져왔지만 꺼 둠",
  "That file isn't valid JSON": "올바른 JSON 파일이 아니에요",
  "Developer mode": "개발자 모드",
  "Developer mode on. Find the tools under System → Developer.":
    "개발자 모드를 켰어요. 도구는 시스템 → 개발자에 있습니다.",
  "Developer mode is already on": "개발자 모드가 이미 켜져 있어요",
  "Turn it back on by tapping the AeroRush Cast version in System → About 7 times.":
    "시스템 → 정보에서 AeroRush Cast 버전을 7번 누르면 다시 켜집니다.",
  "Verbose logging": "자세한 로그",
  "Found a problem?": "문제가 있나요?",
  "Report an issue": "문제 보고",
  "Other feedback": "다른 의견",
  "Copy logs": "로그 복사",
  "Logs copied. Paste them into the report's Logs box.":
    "로그를 복사했어요. 보고서의 Logs 칸에 붙여 넣으세요.",
  Website: "웹사이트",
  "Source code": "소스 코드",
  Board: "보드",
  Kernel: "커널",
  Serial: "시리얼",
  Uptime: "가동 시간",
  "CPU temperature": "CPU 온도",
  "Installed from": "설치 방법",

  // ---------------------------------------------------------------- updates
  "Check for updates": "업데이트 확인",
  "Check automatically": "자동으로 확인",
  "Asks the update server about twice a day. Nothing is downloaded or installed without you.":
    "하루 두 번쯤 업데이트 서버에 물어봅니다. 허락 없이 내려받거나 설치하지 않아요.",
  "This is the latest version.": "최신 버전입니다.",
  "This is the version already installed.": "이미 설치된 버전입니다.",
  "Installed version": "설치된 버전",
  "Previous version": "이전 버전",
  "Ready to install": "설치 준비됨",
  "Roll back": "되돌리기",
  "Install from files": "파일로 설치",
  "Choose files…": "파일 고르기…",
  "Choose a release's .deb file together with its .sig file.":
    "릴리스의 .deb 파일을 .sig 파일과 함께 고르세요.",
  "Choose both the .deb file and its .sig file":
    ".deb 파일과 .sig 파일을 모두 고르세요",
  "Upload file…": "파일 올리기…",
  "Video, streams and any recording stop while AeroRush Cast restarts. Don't unplug the device until it's back.":
    "AeroRush Cast가 다시 시작하는 동안 영상, 송출, 녹화가 멈춰요. 돌아올 때까지 기기를 뽑지 마세요.",
  "… Video stops while AeroRush Cast restarts, and this page reloads when it's done.":
    "… AeroRush Cast가 다시 시작하는 동안 영상이 멈추고, 끝나면 이 페이지가 새로고침됩니다.",

  // ---------------------------------------------------------------- performance / logs / terminal
  "Recorded every second since the service started; the last half hour is kept.":
    "서비스 시작 이후 1초마다 기록하고, 최근 30분을 보관합니다.",
  "Memory used": "사용 중인 메모리",
  "Processor clock": "프로세서 클럭",
  "Processor cores": "프로세서 코어",
  "Network received": "네트워크 받음",
  "Network sent": "네트워크 보냄",
  "Storage free": "남은 저장 공간",
  "Throttled now": "지금 성능 제한 중",
  "Throttled since boot": "부팅 후 성능 제한 있었음",
  "Under-voltage now": "지금 전압 부족",
  "Under-voltage since boot": "부팅 후 전압 부족 있었음",
  "The power supply dipped below what the Pi needs during this period. That causes glitches and USB drop-outs; use a stronger supply or a shorter cable.":
    "이 기간에 전원이 파이에 필요한 수준 아래로 떨어졌어요. 화면 깨짐과 USB 끊김의 원인이 됩니다. 더 센 전원이나 짧은 케이블을 쓰세요.",
  "The latest lines from the AeroRush Cast service.":
    "AeroRush Cast 서비스의 최근 로그.",
  "Logs need AeroRush Cast to run under systemd.":
    "로그를 보려면 AeroRush Cast가 systemd로 실행돼야 해요.",
  "No log lines yet.": "아직 로그가 없어요.",
  "Auto-refresh": "자동 새로고침",
  "1 min": "1분",
  "5 min": "5분",
  "15 min": "15분",
  "30 min": "30분",
  "A shell on this device in the browser, as root.":
    "브라우저에서 쓰는 이 기기의 셸 (root 권한).",
  "A shell on this device in the browser, as root. Set a password under System → General first.":
    "브라우저에서 쓰는 이 기기의 셸 (root 권한). 먼저 시스템 → 일반에서 비밀번호를 설정하세요.",
  "The terminal is a developer tool. Turn on developer mode first.":
    "터미널은 개발자 도구예요. 먼저 개발자 모드를 켜세요.",
  "New shell": "새 셸",
  "The shell has ended.": "셸이 끝났습니다.",
  ". Leaving the page closes it and stops what it was running.":
    ". 페이지를 떠나면 셸이 닫히고 실행 중이던 것도 멈춥니다.",
  "No frames yet.": "아직 프레임이 없어요.",
  Mark: "표시",
  "Marked. Rows that change from here are highlighted.":
    "표시했어요. 이제부터 바뀌는 줄이 강조됩니다.",
  "Nothing changed since the mark.": "표시 이후 바뀐 것이 없어요.",
  "Changed since mark": "표시 이후 바뀜",
  "Sent. A reply shows up as a response row.":
    "보냈어요. 응답은 response 줄에 나옵니다.",
  "Every control frame the goggles send, latest payload per kind. Mark, change something (arm, switch modes), then look for highlighted rows.":
    "고글이 보내는 모든 제어 프레임과 종류별 최신 내용. 표시한 뒤 무언가 바꾸고(시동, 모드 변경) 강조된 줄을 찾으세요.",
  // ---------------------------------------------------------------- found in the running app
  "Connect the goggles or RC-N remote to change camera settings.":
    "카메라 설정을 바꾸려면 고글이나 RC-N 조종기를 연결하세요.",
  "Each one is removed from SD card once its copy is complete. Nothing is removed if the copy fails.":
    "복사가 끝난 파일부터 SD카드에서 지웁니다. 복사에 실패하면 아무것도 지우지 않아요.",
  "will be removed from SD card. This can't be undone.":
    "SD카드에서 지워집니다. 되돌릴 수 없어요.",
  "Other files": "다른 파일",
  Recorder: "녹화기",
  "Save and apply": "저장하고 적용",
  "The API's toggle also swaps between DJI goggles / RC-N and USB camera.":
    "API 전환 명령으로도 DJI 고글 / RC-N과 USB 카메라를 오갈 수 있어요.",
  "This browser is on": "이 브라우저의 시간대:",
  "Video bitrate": "영상 비트레이트",
  Browser: "브라우저",
  Browsers: "브라우저",
  CHZZK: "치지직 (CHZZK)",
  SOOP: "SOOP (숲)",
  "· on this device": "· 이 기기",
  // ------------------------------------------------- race & class (0.2.0)
  "Race clock": "레이스 시계",
  "Record each race": "레이스마다 자동 녹화",
  "Starts when the race stages, stops 5 seconds after it ends. A QR code shows on HDMI after each.":
    "출발 대기에 녹화를 시작하고 레이스가 끝나고 5초 뒤에 멈춥니다. 끝날 때마다 HDMI에 QR 코드가 뜹니다.",
  "Best lap clips": "베스트 랩 클립",
  "Saves this seat's best lap of each heat into the recordings folder. Laps longer than the replay length are cut short.":
    "히트마다 이 좌석의 최고 랩을 녹화 폴더에 클립으로 저장합니다. 리플레이 보관 시간보다 긴 랩은 앞부분이 잘립니다.",
  "Use name": "적용",
  "Race & class": "대회·교육",
  Multiview: "멀티뷰",
  Pilot: "파일럿",
  "Shown on the video and used in recording names.":
    "영상에 표시되고 녹화 파일 이름에도 들어갑니다.",
  "Who's flying": "지금 비행하는 사람",
  "Pilot set": "파일럿을 바꿨어요",
  "From the timer's heat:": "타이머의 히트에서:",
  "Following the RotorHazard timer.": "RotorHazard 타이머를 따릅니다.",
  "A stopwatch you start and stop here.":
    "여기서 시작·정지하는 스톱워치입니다.",
  Racing: "레이스 중",
  Staging: "출발 대기",
  "Race over": "레이스 종료",
  Ready: "준비",
  Stop: "정지",
  Start: "시작",
  "Not connected to RotorHazard": "RotorHazard에 연결되지 않음",
  "Instant replay": "인스턴트 리플레이",
  "The last seconds of video, kept in memory.":
    "최근 몇 초의 영상을 메모리에 보관합니다.",
  "Show again": "다시 보기",
  "Plays on HDMI, the browsers and the streams, then goes back to live.":
    "HDMI·브라우저·송출에 재생한 뒤 라이브로 돌아갑니다.",
  Replay: "리플레이",
  "Replaying…": "리플레이 중…",
  "Save as a clip": "클립으로 저장",
  "Into the recordings folder, with a QR code to download it.":
    "녹화 폴더에 저장하고, 받을 수 있는 QR 코드를 만듭니다.",
  "Save clip": "클립 저장",
  "Clip saved": "클립을 저장했어요",
  "After each recording, a QR code shows on HDMI for 45 seconds. Phones on the same network can scan it.":
    "녹화가 끝날 때마다 HDMI 화면에 QR 코드가 45초 동안 뜹니다. 같은 네트워크의 휴대폰으로 찍으면 받을 수 있어요.",
  "QR code": "QR 코드",
  "The link works for an hour.": "링크는 1시간 동안 유효합니다.",
  "The box has no network address yet.": "박스에 아직 네트워크 주소가 없어요.",
  "Nothing recorded yet.": "아직 녹화한 것이 없어요.",
  "Text on the video": "영상 위 글자",
  "Drawn into the picture itself, so HDMI, browsers, streams and recordings all have it.":
    "화면 자체에 그려 넣어서 HDMI·브라우저·송출·녹화 모두에 나옵니다.",
  "Draw text": "글자 넣기",
  "Takes a decode and an encode on the Pi and adds a little delay. Not for USB cameras.":
    "라즈베리파이에서 디코딩·인코딩을 한 번 더 해서 지연이 조금 늘어요. USB 카메라 입력에는 적용되지 않습니다.",
  "Pilot's name": "파일럿 이름",
  Laps: "랩",
  "From RotorHazard.": "RotorHazard에서 가져옵니다.",
  "Text size": "글자 크기",
  "No font for the text on this device. Install fonts-nanum.":
    "이 장치에 글꼴이 없어요. fonts-nanum을 설치하세요.",
  "Laps and the race clock from a RotorHazard timer on the network.":
    "네트워크의 RotorHazard 타이머에서 랩과 레이스 시계를 받아옵니다.",
  "Timer address": "타이머 주소",
  "e.g. 192.168.4.20 or rotorhazard.local:5000":
    "예: 192.168.4.20 또는 rotorhazard.local:5000",
  Seat: "좌석",
  "The node this box's pilot flies on.":
    "이 박스의 파일럿이 쓰는 노드(좌석)입니다.",
  "Pilot from the heat": "히트의 파일럿 사용",
  "Uses the callsign in the current heat instead of the name typed in.":
    "입력한 이름 대신 현재 히트의 콜사인을 씁니다.",
  Keep: "보관 시간",
  "Kept in memory; longer takes more of it.":
    "메모리에 보관하므로 길수록 메모리를 더 씁니다.",
  "Other boxes to show side by side on the Multiview tab.":
    "멀티뷰 탭에 나란히 보여줄 다른 박스들입니다.",
  "Each box needs viewing without a password, or a login in its own tab first.":
    "각 박스는 비밀번호 없이 보기가 허용돼 있거나, 먼저 그 박스 탭에서 로그인해야 합니다.",
  "Add the other boxes' addresses on the Settings tab.":
    "설정 탭에서 다른 박스 주소를 추가하세요.",
  "Telemetry capture": "텔레메트리 수집",
  "Records every DUML frame with the time, for working out where altitude and speed are. Fly something known, mark it, then compare the frames on a computer.":
    "모든 DUML 프레임을 시간과 함께 기록해 고도·속도 위치를 찾는 도구입니다. 정해진 동작으로 비행하면서 표시를 남기고, 컴퓨터에서 프레임을 비교하세요.",
  Capturing: "수집 중",
  Capture: "수집",
  "Kept in memory until downloaded.": "내려받을 때까지 메모리에 보관합니다.",
  "Stop and download": "정지하고 내려받기",
  Ground: "지상",
  Hover: "호버링",
  Climb: "상승",
  Descend: "하강",
  "Full speed": "최고 속도",
  Land: "착륙",
  Note: "메모",
  "No capture running": "수집 중이 아니에요",
  "Nothing to replay yet": "아직 리플레이할 영상이 없어요",
  "Already replaying": "이미 리플레이 중이에요",
  "Nothing to save yet": "아직 저장할 영상이 없어요",
  "No download to show": "보여줄 다운로드가 없어요",
  "The RotorHazard seat must be 1-8": "RotorHazard 좌석은 1-8이어야 해요",
  "Text size must be 2-15% of the picture height":
    "글자 크기는 화면 높이의 2-15%여야 해요",
  "The replay can keep 10-60 seconds":
    "리플레이는 10-60초까지 보관할 수 있어요",
};

/** Text with values in it. Tried in order after the exact matches */
export const KO_PATTERNS: [RegExp, (...m: string[]) => string][] = [
  [/^Version (.+) available$/, (v) => `새 버전 ${v}`],
  [/^Showing (\S+) of (\S+)$/, (a, b) => `${b}개 중 ${a}개 표시`],
  [
    /^Showing the first (.+) of (.+) bytes$/,
    (a, b) => `${b}바이트 중 처음 ${a}바이트 표시`,
  ],
  [/^Everything is already on (.+)\.$/, (d) => `모두 이미 ${d}에 있어요.`],
  [
    /^Stopped after (.+)\. The rest is untouched\.$/,
    (n) => `${n} 뒤에 멈췄어요. 나머지는 그대로입니다.`,
  ],
  [/^Copy (\d+) selected$/, (n) => `선택한 ${n}개 복사`],
  [/^Move (\d+) selected$/, (n) => `선택한 ${n}개 이동`],
  [
    /^Waiting for a receiver\. Look for "(.+)" in the list of NDI sources\.$/,
    (n) => `받는 쪽을 기다리는 중. NDI 소스 목록에서 "${n}"을 찾으세요.`,
  ],
  [
    /^Waiting for a receiver\. Look for "(.+)" in the list of OMT sources\.$/,
    (n) => `받는 쪽을 기다리는 중. OMT 소스 목록에서 "${n}"을 찾으세요.`,
  ],
  [
    /^NDI's runtime (.+) is downloaded and waits for you to accept or decline NDI's licence\.$/,
    (v) =>
      `NDI 런타임 ${v}을 내려받았어요. NDI 라이선스에 동의하거나 거절하세요.`,
  ],
  [/^NDI's licence \(runtime (.+)\)$/, (v) => `NDI 라이선스 (런타임 ${v})`],
  [/^Sending to (.+)$/, (d) => `보내는 중: ${d}`],
  [/^(.+)\. Retrying…$/, (e) => `${e}. 다시 시도하는 중…`],
  [/^Use at least (\d+) characters$/, (n) => `${n}자 이상 입력하세요`],
  [
    /^Installing (.+?)… Video stops while AeroRush Cast restarts, and this page reloads when it's done\.$/,
    (v) =>
      `${v} 설치 중… AeroRush Cast가 다시 시작하는 동안 영상이 멈추고, 끝나면 이 페이지가 새로고침됩니다.`,
  ],
  [
    /^Version (.+) didn't start, so the device went back to (.+)\.$/,
    (a, b) => `${a} 버전이 켜지지 않아 기기가 ${b} 버전으로 돌아갔어요.`,
  ],
  [
    /^Installing (.+) failed\.(.*)$/,
    (v, rest) => `${v} 설치에 실패했어요.${rest}`,
  ],
  [
    /^([\d.,]+ ?[KMGT]?i?B) free of ([\d.,]+ ?[KMGT]?i?B)$/,
    (a, b) => `${b} 중 ${a} 남음`,
  ],
  [/^([\d.,]+ ?[KMGT]?i?B) free$/, (a) => `${a} 남음`],
  [/^Receiving video from (.+)\.$/, (s) => `${s}에서 영상 수신 중.`],
  [/^Waiting for a stream\. (.+)$/, (s) => `스트림을 기다리는 중. ${s}`],
  [/^Right now: (.+)$/, (s) => `지금: ${s}`],
  [
    /^Not set \(the system uses (.+)\)$/,
    (s) => `설정 안 됨 (시스템은 ${s} 사용)`,
  ],
  [/^Scan failed: (.+)$/, (s) => `검색 실패: ${s}`],
  [/^Internet through (.+)$/, (s) => `인터넷 연결: ${s}`],
  [/^Recordings (.+)$/, (n) => `녹화 목록 ${n}`],
  [
    /^(Move|Copy) (\d+) recordings? to (.+)\?$/,
    (op, n, d) =>
      `녹화 ${n}개를 ${d}(으)로 ${op === "Move" ? "옮길" : "복사할"}까요?`,
  ],
  [/^Roll back to (.+)\?$/, (v) => `${v} 버전으로 되돌릴까요?`],
  [/^Use ([A-Z][A-Za-z_]+\/[A-Za-z_/-]+)$/, (z) => `${z} 사용`],
  [/^Also the network name: (.+)$/, (u) => `네트워크 이름으로도 접속: ${u}`],
  [
    /^(.+) \(not offered by this screen\)$/,
    (m) => `${m} (이 화면은 지원 안 함)`,
  ],
  [/^Core (\d+)$/, (n) => `코어 ${n}`],
  [
    /^The camera didn't take the new (.+)$/,
    (s) => `카메라가 새 ${s} 설정을 받지 않았어요`,
  ],
  [
    /^(\S+) to the phone · (\S+) back · (\S+) dropped · (\S+) lost$/,
    (a, b, c, d) => `폰으로 ${a} · 돌아옴 ${b} · 버림 ${c} · 손실 ${d}`,
  ],
  [/^Request failed \((.+)\)$/, (s) => `요청 실패 (${s})`],
  [/^Rec (.+)$/, (t) => `녹화 ${t}`],
  [/^Seat (\d)$/, (n) => `좌석 ${n}`],
  [/^Box (\d)$/, (n) => `박스 ${n}`],
  [/^Marked: (.+)$/, (m) => `표시함: ${m}`],
  [/^(\d+) s$/, (n) => `${n}초`],
  [
    /^(\d+) frames, (\d+) s(, (\d+) dropped)?$/,
    (f, t, _d, n) => `프레임 ${f}개, ${t}초${n ? `, ${n}개 버림` : ""}`,
  ],
  [/^RotorHazard: (.+)$/, (e) => `RotorHazard: ${e}`],
  [
    /^Not connected to RotorHazard: (.+)$/,
    (e) => `RotorHazard에 연결되지 않음: ${e}`,
  ],
];
