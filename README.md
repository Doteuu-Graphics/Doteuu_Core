# Doteuu Core

**dot.** 제품군(도트 서버 엔진 · 도트 퍼블리셔 · 도트 런처)이 서로 대화할 때 쓰는 **공통 약속(파일 형식)** 을 모아 둔 저장소예요.
프로그램이 아니라 "이런 모양의 파일을 이렇게 읽고 쓴다"는 설명서 · 검사 규칙 · 예시가 들어 있어요.

> 🙋 서버를 운영하거나 플레이만 하실 거라면 이 저장소는 몰라도 돼요. 아래 세 프로그램 저장소부터 보세요.
> 다른 런처나 서버 도구에서 dot. 형식을 읽고 싶은 **개발자**를 위한 곳이에요.

| 제품 | 누구를 위해 | 저장소 |
| --- | --- | --- |
| 도트 서버 엔진 | 서버 관리자 — 서버 설치·구동·관리·백업 | [Doteuu_ServerEngine](https://github.com/Doteuu-Graphics/Doteuu_ServerEngine) |
| 도트 퍼블리셔 | 서버 관리자 — 모드·플러그인·설정·공지를 한 번에 정해 배포 | [Doteuu_Publisher](https://github.com/Doteuu-Graphics/Doteuu_Publisher) |
| 도트 런처 | 플레이어 — 서버에 맞게 게임을 자동으로 맞추고 실행 | [Doteuu_Launcher](https://github.com/Doteuu-Graphics/Doteuu_Launcher) |
| **도트 코어 (여기)** | 개발자 — 세 제품이 함께 쓰는 공개 파일 형식 | — |

---

## 1. 세 제품은 어떻게 연결되나요?

세 프로그램은 서로의 코드를 직접 부르지 않아요. **이 저장소에 정해 둔 파일 몇 개**를 주고받을 뿐이에요.
그래서 하나만 써도 되고, 셋을 함께 쓰면 서버와 모든 플레이어의 환경이 자동으로 같아져요.

```mermaid
flowchart LR
  P["도트 퍼블리셔<br/>모드·설정·공지를 정한다"] -->|게시| D[("배포 폴더<br/>GitHub Pages 등<br/>distribution.json")]
  D -->|"배포 연결"| E["도트 서버 엔진<br/>서버에 플러그인·설정 적용"]
  D -->|"서버 목록 주소"| L["도트 런처<br/>플레이어 게임에 모드·설정 맞춤"]
  E -->|구동| S(("마인크래프트 서버"))
  L -->|접속| S
```

1. 서버 관리자가 **퍼블리셔**에서 "이 서버에는 이 모드와 이 설정"을 정하고 **게시**해요.
   → 배포 폴더(`distribution.json`과 명세 파일들)가 만들어져 GitHub 같은 웹에 올라가요.
2. **서버 엔진**은 그 주소를 "배포 연결"로 읽어, 서버 폴더에 플러그인과 설정 파일을 맞춰 넣어요.
3. **런처**는 같은 주소를 서버 목록으로 읽어, 플레이어의 게임에 같은 모드·설정을 맞추고 그 서버에 접속시켜요.

## 2. 파일 형식 한눈에 보기

| 파일 | 누가 만들고 누가 읽나 | 무엇이 들어 있나 |
| --- | --- | --- |
| `distribution.json` | 퍼블리셔 → 런처·엔진 | 런처에 보일 **서버 목록**: 서버 이름·접속 주소·아이콘·배경, 채널(안정·테스트), 각 명세 파일의 위치, 공지 위치 |
| `client-manifest.json` | 퍼블리셔 → 런처 | **플레이어 PC**에 놓을 파일: 게임 버전, 모드 로더(Fabric 등), 모드·리소스팩·설정 파일 |
| `server-manifest.json` | 퍼블리셔 → 엔진 | **서버**에 놓을 파일: 서버 프로그램 종류·버전, 플러그인·설정 파일 |
| `notices.json` | 퍼블리셔 → 런처 | 런처 오른쪽에 보일 **공지** 목록(제목·썸네일·날짜·본문 주소) |

아주 작은 `distribution.json`은 이렇게 생겼어요(실제 예시는 [`examples/v1/`](examples/v1/)):

```json
{
  "format": "dot.distribution",
  "schemaVersion": 1,
  "id": "example-network",
  "name": "예시 서버",
  "servers": [
    {
      "id": "lobby",
      "name": "예시 서버",
      "edition": "java",
      "address": { "host": "play.example.com" },
      "channels": [
        { "id": "stable", "manifest": { "url": "client-….json", "size": 1234, "hashes": { "sha256": "…" } } }
      ]
    }
  ]
}
```

### 꼭 알아 둘 규칙
- **받는 파일은 모두 해시로 확인해요.** 명세에 적힌 크기와 `sha256`(또는 `sha512`)이 맞지 않으면 그 파일은 쓰지 않아요. 그래서 중간에 파일이 바뀌어도 플레이어 PC나 서버에 들어가지 않아요.
- **주소는 `https://`만, 또는 같은 폴더 기준의 상대 주소.** `..`로 위 폴더를 가리킬 수 없어요.
- **경로 규칙이 엄격해요.** 절대 경로, 역슬래시, 드라이브 문자, 대소문자만 다른 중복, `saves/`·`server.properties` 같은 보호 경로는 모두 거부돼요(거부돼야 하는 예시: [`examples/v1/invalid/`](examples/v1/invalid/)).
- **모르는 필드는 무시해요.** 그래서 필드를 더해도 예전 프로그램이 깨지지 않아요. 예전 프로그램이 읽을 수 없게 바뀔 때만 `schemaVersion`을 올려요.
- **공지와 꾸미기 이미지는 해시로 고정하지 않아요.** 자주 바뀌는 정보라서, 같은 주소의 내용을 바꾸면 런처에 바로 반영돼요.

자세한 규칙은 명세 문서에 있어요:

| 문서 | 내용 |
| --- | --- |
| [`docs/specs/MANIFEST_V1.md`](docs/specs/MANIFEST_V1.md) | 배포 명세 v1 — 세 파일 형식, 경로·해시 규칙, 크로스 플레이(§7.6), 네트워크 대상(§7.7), 꾸미기 이미지(§7.8), 공지(§7.5) |
| [`docs/specs/HOSTING.md`](docs/specs/HOSTING.md) | 배포 폴더 구조와 올리는 방법(웹 폴더 · GitHub 저장소 + Releases · 공유 링크) |
| [`docs/ECOSYSTEM.md`](docs/ECOSYSTEM.md) | 세 제품의 원칙과 책임, 연동 결정 기록 |
| [`schemas/v1/`](schemas/v1/) | 각 파일의 JSON 스키마(Draft 2020-12) |

## 3. 예시 검사해 보기 (Step by Step)

명세 예시가 규칙에 맞는지(그리고 잘못된 예시는 제대로 거부되는지) 직접 확인할 수 있어요.

1. **Python 3.10 이상**을 설치해요 (<https://www.python.org/downloads/>). 설치 화면에서 "Add python.exe to PATH"를 켜 두세요.
2. 이 저장소를 받아요. Git이 없으면 GitHub 화면 위쪽 **Code → Download ZIP**으로 받아 압축을 풀어도 돼요.
   ```powershell
   git clone https://github.com/Doteuu-Graphics/Doteuu_Core.git
   cd Doteuu_Core
   ```
3. 검사에 필요한 패키지를 설치해요.
   ```powershell
   python -m pip install "jsonschema>=4.18"
   ```
4. 검사를 실행해요.
   ```powershell
   python -I scripts/check_manifests.py
   ```
   마지막 줄에 `56/56 as expected`처럼 나오면 모든 예시가 기대대로 통과·거부된 거예요.

내가 만든 `distribution.json`도 [`schemas/v1/`](schemas/v1/)의 스키마로 검사할 수 있어요(편집기의 JSON 스키마 검사 기능이나 `jsonschema` 라이브러리 사용).

## 4. 다른 도구에서 dot. 형식을 쓰려면
- 명세와 스키마는 **MIT 라이선스**라 다른 런처·서버 도구가 자유롭게 따라 구현할 수 있어요.
- 구현할 때는 ① 해시 확인 ② 경로 규칙 ③ 모르는 필드 무시 ④ 더 높은 `schemaVersion`은 정중히 거부 — 이 넷을 꼭 지켜 주세요.
- 공통 Rust 크레이트(`crates/`)는 두 번째 제품이 실제로 같은 코드를 쓰게 될 때 이곳으로 옮겨 와요.

### 공통 크레이트
| 크레이트 | 하는 일 |
| --- | --- |
| [`crates/dot-update`](crates/dot-update) | 세 프로그램의 자체 업데이트: GitHub 릴리스(공개·비공개 저장소) 읽기, 판 비교, 설치 방식(설치 파일·포터블)에 맞는 파일 고르기, SHA-256 확인, 앱이 끝난 뒤 설치하고 다시 띄우는 도우미. HTTP 클라이언트는 넣지 않았어요(각 제품이 이미 가진 것을 써요) |
| [`crates/dot-manifest`](crates/dot-manifest) | 명세 규칙: 경로(§2.4)와 경로 패턴(§2.5), 서버 명세가 쓸 수 없는 경로(§5.3), 비밀 파일 이름(§5.5), 런처가 지키는 경로(§6.3), 묶음 파일 검사(§3.2). 퍼블리셔가 통과시킨 명세를 엔진·런처도 받아들이도록 세 프로그램이 같은 코드로 검사해요 |
| [`crates/dot-loader`](crates/dot-loader) | 모드 로더(Fabric·NeoForge·Forge) 판: 게임 버전에 맞는 판 목록, 아무도 정하지 않았을 때 고를 판, 공식 설치 파일 주소. 퍼블리셔가 새 프로젝트에 채우는 판과 엔진·런처가 설치하는 판이 같은 규칙을 따라요. 이것도 HTTP 클라이언트는 없어요 |

제품은 이 저장소의 태그로 의존해요: `dot-update = { git = "https://github.com/Doteuu-Graphics/Doteuu_Core", tag = "v0.2.0" }`

## 라이선스

[MIT](LICENSE). 명세·스키마·예시·공통 코드는 다른 런처나 서버 도구도 자유롭게 따르고 쓸 수 있어요.
"dot.", "Dot. Core", "Doteuu" 이름과 로고의 사용권은 포함하지 않아요.

Designed and developed by Doteuu. Not an official Minecraft product. Not affiliated with Mojang or Microsoft.
