# Dot 생태계 — 원칙과 연동 계약

> 문서 종류: 생태계 기준 문서 · 최종 수정: 2026-12-07 (§4·§6·§7 현재 상태) · 이 문서가 세 제품 사이의 **단일 기준**이다.
> 출처: 사용자와 ChatGPT의 기획 대화(2026-11-28)와 도트 서버 엔진의 실제 구현을 합쳐 정리했다. 대화 속 외부 사실(Mojang 허용 목록 사례, 라이선스 해석 등)은 아직 검증하지 않았다.

## 1. 브랜드

| 구분 | 이름 |
| --- | --- |
| 개발 주체 (마스터 브랜드) | **Doteuu** (발음: 도트), GitHub 오가니제이션 `Doteuu-Graphics` |
| 제품군 브랜드 | **dot.** — Dot Server Engine / Dot Publisher / Dot Launcher |
| 한국어 제품명 | 도트 서버 엔진 / 도트 퍼블리셔 / 도트 런처 |
| 슬로건 (후보) | Everything starts with a dot. |

사용자에게 보이는 곳은 "Dot …", 기술적으로 고유해야 하는 곳(크레이트·앱 ID·저장소)은 "Doteuu"를 쓴다.

## 2. 제품과 책임

| 제품 | 사용자 | 책임 | 저장소 |
| --- | --- | --- | --- |
| Dot Server Engine | 서버 관리자 | 서버 설치·구동·운영·백업 | `Doteuu-Graphics/Doteuu_ServerEngine` |
| Dot Publisher | 서버 관리자 | 서버·클라이언트 구성을 한 번 정의하고 양쪽 배포 명세를 만든다 | `Doteuu-Graphics/Doteuu_Publisher` |
| Dot Launcher | 플레이어 | 클라이언트 설치·동기화·실행 | `Doteuu-Graphics/Doteuu_Launcher` |
| Dot Core | 개발자 | 공유 계약(명세·스키마)과 공통 크레이트 | `Doteuu-Graphics/Doteuu_Core` |

비유: Publisher = 빌드·배포 도구, Server Engine = 서버 런타임, Launcher = 클라이언트 런타임·패키지 관리자, 매니페스트 = 패키지 명세·잠금 파일.

## 3. 절대 원칙 — 따로 써도, 함께 쓰면 더

1. **각 제품은 단독으로 완전하다.** 다른 제품이 설치돼 있지 않아도 핵심 기능이 동작해야 한다. 다른 제품의 존재를 가정하는 코드 경로는 "있으면 쓴다(optional)"로만 둔다.
2. **제품끼리는 공개 계약으로만 연결한다.** 연결 수단은 두 가지뿐이다.
   - **파일 계약**: 버전이 붙은 JSON 명세(§5). 사람이 손으로 써도 되고 다른 도구가 만들어도 된다.
   - **API 계약**: 각 제품이 이미 가진 HTTP API(도트 서버 엔진의 `/api/v1`)를 인증된 연동 토큰으로 호출한다. 엔진의 권한 검사(Principal)를 우회하는 별도 통로를 만들지 않는다.
3. **공유 코드는 Core에만 둔다.** 한 제품 저장소의 코드를 다른 제품이 직접 가져다 쓰지 않는다. 공통으로 필요해지면 Core로 옮기고 버전 태그로 받는다.
4. **명세는 공개 표준처럼 다룬다.** `schemaVersion`을 올리는 변경은 Core에서 먼저 결정·기록하고, 읽는 쪽은 모르는 필드를 무시하며, 이전 버전 읽기를 유지한다.
5. **특정 호스팅에 묶지 않는다.** 저장소(로컬, Google Drive, S3/R2, SFTP, WebDAV, GitHub Releases)는 추상화한다.
6. **공식 릴리스를 그대로 쓸 수 있다.** 서버 관리자가 소스를 고치거나 다시 빌드하지 않아도 세 제품 모두 자기 서버에 쓸 수 있어야 한다. 서버 엔진·퍼블리셔는 받은 그대로 쓰고, 런처는 설정에 서버 목록 주소 한 줄(또는 실행 파일 옆 `launcher.json`)이면 된다. 이름·색은 `distribution.json`의 `branding`으로 바꾼다. 고쳐서 빌드하는 것은 선택이며, 고칠 곳을 한곳에 모으고 가이드를 둔다.
7. **각 제품의 기존 원칙을 지킨다.** 서버 엔진의 성능·보안 원칙(유휴 폴링 금지, 공식 출처만 자동 다운로드, EULA 자동 동의 금지, 비밀값 보호)은 연동 기능에도 그대로 적용된다.

## 4. 연동 단계 (Publisher ↔ Server Engine)

| 단계 | 방식 | 필요한 것 | 상태 (2026-12-07) |
| --- | --- | --- | --- |
| 1. 가져오기 | 엔진이 `server-manifest.json`(파일 또는 URL)을 읽어 서버에 적용 | 파일 계약만 | ✅ 엔진 M7-1 (자바 서버, `distribution.json`의 서버·네트워크 대상에 연결 → 미리 보기 → 적용). 2026-11-29 GitHub에 게시한 배포를 실제 네트워크 서버 4개에 적용·런처로 접속까지 확인 |
| 2. 같은 PC 연동 | Publisher가 엔진의 로컬 API로 인스턴스 목록을 보고 배포 대상 선택 | 엔진의 연동 토큰(권한 제한) | ⬜ |
| 3. 원격 배포 | Publisher가 배포를 요청하면 **엔진이** 백업 → 정지 → 교체 → 시작 → 정상 확인 | 엔진 M4(원격 인증)·M5(토큰 권한) | ⬜ |

배포 실패 시 클라이언트 새 버전 활성화를 보류하고 서버는 엔진의 백업으로 되돌린다.

## 5. 파일 계약 (초안, Core에서 확정)

> 상세 명세: [`specs/MANIFEST_V1.md`](specs/MANIFEST_V1.md) (v1 초안, 2026-11-28) · 스키마 `schemas/v1/` · 예시 `examples/v1/`
> 배포 폴더·호스팅: [`specs/HOSTING.md`](specs/HOSTING.md) (v1 초안, 2026-11-28)

| 파일 | 만드는 쪽 | 읽는 쪽 | 내용 |
| --- | --- | --- | --- |
| `dot-project.json` | Publisher | Publisher | 프로젝트 원본: 마인크래프트 버전, 로더, 모드(출처·버전·서버/클라이언트 대상). **공개 계약 아님** — Publisher 저장소에서 정한다(E-007) |
| `server-manifest.json` | Publisher (또는 사람) | Server Engine | 서버에 깔 파일: 경로·크기·SHA-256·다운로드 주소·동기화 정책 |
| `client-manifest.json` | Publisher (또는 사람) | Launcher | 클라이언트에 깔 파일과 동기화 정책 |
| `distribution.json` | Publisher | Launcher | 런처에 보일 서버 목록과 배포 채널·버전 |

- 공개 모드는 원본 주소(예: Modrinth CDN)와 해시만 기록하고, 직접 만든 파일만 관리자 저장소에 올린다.
- 동기화 정책 예: 강제 동기화(`mods/*.jar`), 처음만(`options.txt`), 선택 설치(`shaderpacks/*`), 사용자 관리(`screenshots/*`).
- 모드 설치 대상 판단 순서: 관리자의 명시 설정 → Modrinth 버전별 `environment` → JAR 메타데이터 → Publisher 규칙 → 관리자에게 묻기.
- 명세 서명(관리자 키, 런처가 검증)은 2단계 이후.

## 6. 에디션별 현실

- **Bedrock**: 도트 서버 엔진이 처음부터 지원한 에디션이다. BDS는 서버의 리소스·행동 팩을 **접속한 클라이언트에 자동으로 내려보내므로**, Bedrock은 Publisher → Server Engine 연동만으로 배포가 끝난다(런처 불필요). 공식 데스크톱 Bedrock은 Windows 전용이라 런처가 직접 실행·관리하기 어렵다.
- **Java**: 모드·모드팩 배포의 주 무대다. Launcher는 Java부터 시작한다. 도트 서버 엔진은 자바 바닐라·Paper·Velocity, 모드 서버 Fabric·NeoForge·Forge(2026-12-06, 각 로더의 공식 설치 파일)와 네트워크(프록시 + 백엔드, Geyser·Floodgate)를 지원하고(엔진 M6), Publisher가 게시한 서버 명세를 적용한다(엔진 M7-1). 모드 서버의 서버 명세는 `software` 없이 `loader`만 적는다(MANIFEST_V1 §5.1). Launcher는 Fabric·NeoForge·Forge 클라이언트를 설치한다(NeoForge·Forge는 공식 설치 파일, 2026-12-07).
- **Launcher 인증**: Microsoft 계정 로그인(OAuth + PKCE, Client Secret 없음) → Xbox Live → XSTS → Minecraft Services. Minecraft API는 **Mojang의 앱 ID 승인(허용 목록)**이 필요하다(승인 전에는 마지막 단계에서 403이 나는 것을 2026-11-28 실제로 확인, 도트 런처의 앱은 2026-12-01 승인). 공식 빌드의 Client ID는 저장소에 넣지 않고 빌드 시 주입(`.env` → `build.rs`)해 포크가 무심코 재사용하지 않게 한다.

## 7. 공통 부품 (Core 크레이트)과 후보

| 크레이트 | 지금 있는 곳 | 쓰는 제품 |
| --- | --- | --- |
| ✅ `dot-update` (자체 업데이트: GitHub 릴리스 읽기·판 비교·받을 파일·SHA-256 확인·설치 도우미, E-020) | Core `crates/dot-update` (2026-12-01) | 엔진, Publisher, Launcher |
| ✅ `dot-loader` (모드 로더 판: Fabric meta, NeoForge 게임↔판 매핑, Forge promotions, 권하는 판 고르기, 공식 설치 파일 주소, E-021) | Core `crates/dot-loader` (2026-12-07) | 엔진, Publisher, Launcher |
| ✅ `dot-manifest` (명세 규칙: 경로 §2.4·패턴 §2.5·서버 예약 경로 §5.3·비밀 파일 이름 §5.5·클라이언트 보호 경로 §6.3·묶음 파일 §3.2, E-022) | Core `crates/dot-manifest` (2026-12-07). 문서를 읽는 코드(필드·해시·받을 곳)는 각 제품에 그대로 둔다 | 엔진, Publisher, Launcher |
| `dot-storage` (Google Drive 등 저장소 추상화) | 서버 엔진 `cloud/google.rs` (`drive.file`, 재개 가능 업로드) | 엔진, Publisher |
| `dot-crypto` (SHA-256, `DSEENC1` 암호화, 명세 서명) | 서버 엔진 `crypto.rs`, `backup.rs` | 엔진, Publisher, Launcher |
| `dot-minecraft` (공식 버전 조회·다운로드) | 서버 엔진 `provision/bedrock.rs` | 엔진, Launcher |
| `dot-transfer` (병렬 다운로드·이어받기·캐시) | 없음 | Launcher, Publisher |

옮기는 시점은 두 번째 제품이 실제로 그 기능을 쓸 때다(미리 옮기지 않는다).

## 8. 라이선스·출처 표기 (공개 전 결정)

- 저장소는 비공개로 시작해 **2026-11-30 공개**했다. 라이선스: 앱 3종(서버 엔진·런처·퍼블리셔)은 **GPL-3.0-only + 7조 추가 조항(`NOTICE`)**, Core(명세·스키마·공통 코드)는 **MIT**. 개발 문서는 공개 저장소에 넣지 않는다.
- Helios Launcher·Nebula(Daniel D. Scalzi)는 코드를 쓰지 않고 설계에서 영감만 받으므로 "Inspired by"로 표기한다.
- 소스 공개와 브랜드 사용은 분리한다(앱 3종 `NOTICE`의 "Names and trademarks" — 7조 e항: dot.·Doteuu 이름·로고 사용 권리는 주지 않는다). "Not an official Minecraft product. Not affiliated with Mojang or Microsoft."

## 9. 작업 공간

```
doteuu/                  ← 작업 공간 폴더 (저장소 아님)
├─ .cargo/config.toml     ← 이 폴더에서 빌드할 때만 Core를 로컬 경로로 연결
├─ Doteuu_Core/
├─ DoteuuServerEngine/
├─ Doteuu_Launcher/
└─ Doteuu_Publisher/
```

- 각 폴더는 독립된 git 저장소다. 커밋·브랜치·푸시는 저장소별로 한다.
- 제품은 Core를 git 태그로 의존한다(`git = "https://github.com/Doteuu-Graphics/Doteuu_Core", tag = "vX.Y.Z"`). 작업 공간 안에서는 상위 `.cargo/config.toml`의 `[patch]`가 로컬 Core를 쓰게 한다. 저장소를 따로 내려받으면 태그 버전으로 빌드된다.

## 10. 결정 기록

| 번호 | 날짜 | 결정 |
| --- | --- | --- |
| E-001 | 2026-11-28 | 브랜드는 Doteuu(개발 주체) + dot.(제품군). 제품은 Server Engine / Publisher / Launcher |
| E-002 | 2026-11-28 | 제품끼리는 파일 계약과 인증된 HTTP API로만 연결, 각 제품 단독 동작 보장 |
| E-003 | 2026-11-28 | 공유 코드·명세는 `Doteuu_Core` 저장소에 두고 git 태그로 의존, 작업 공간에서는 `[patch]`로 로컬 연결 |
| E-004 | 2026-11-28 | 네 저장소를 한 작업 공간 폴더 아래에 두고 함께 개발(모노레포·서브모듈은 쓰지 않음) |
| E-005 | 2026-11-28 | 명세의 파일 해시는 `sha256`·`sha512` 중 하나 이상(읽는 쪽은 둘 다 지원, 있는 것은 모두 검증). `sha1`은 참고용. Modrinth가 sha1·sha512만 주므로 공개 모드는 내려받지 않고 명세를 만들 수 있게 한다 (MANIFEST_V1 §2.6) |
| E-006 | 2026-11-28 | 서버 프로그램·모드 로더·Java·게임 본체는 명세로 나르지 않는다. 명세는 `minecraft.version`·`loader`로 원하는 것만 적고 읽는 쪽이 공식 출처에서 받는다. 월드·권한·`server.properties`·`eula.txt`는 예약 경로 (MANIFEST_V1 §1, §5.3) |
| E-007 | 2026-11-28 | `dot-project.json`은 Publisher 내부 형식으로 두고 v1 공개 계약에서 뺀다. 공개 계약은 `server-manifest`·`client-manifest`·`distribution` 세 개 (MANIFEST_V1 §9) |
| E-008 | 2026-11-28 | 모르는 필드는 무시하고(`x-` 접두사는 도구 전용), 모르는 열거값은 그 항목을 처리하지 않는다(명세는 전체 거부, 배포 목록은 그 서버만 뺌). 그래서 열거값 추가는 `schemaVersion`을 올리지 않는다 (MANIFEST_V1 §2.3) |
| E-009 | 2026-11-28 | 배포 폴더는 `distribution.json`만 바뀌고 명세·객체는 내용 해시 이름(불변). 호스팅은 웹 폴더(상대 주소)·GitHub 저장소+Releases(Publisher가 GitHub 로그인만으로 자동)·파일별 공유 링크(미러). Google Drive·OneDrive 공유 폴더는 키 없이 경로 접근이 안 돼 다운로드 원본으로 쓰지 않음 (HOSTING H-001~H-005) |
| E-010 | 2026-11-28 | 클라이언트 명세에 Bedrock 추가(`resource_packs/`만, 행동 팩은 서버가 보냄), 파일 `meta`, 서버 `banner`, 채널 `serverManifest`, `branding` 추가 — 하위 호환이라 `schemaVersion` 1 유지 (MANIFEST_V1 §3.4·§6.4·§7) |
| E-011 | 2026-11-28 | C-1 크로스 플레이 서버 항목(`servers[].bedrock`: Bedrock 주소·지원 버전), C-2 서버 프로그램 `software`(vanilla·paper·purpur·velocity·fabric), C-3 비밀 파일(프록시 비밀값·Floodgate `key.pem`·인증서·`.env`)은 명세로 나르지 않고 엔진이 만들어 보관 (MANIFEST_V1 §5.3~§5.5·§7.6) |
| E-017 | 2026-11-30 | 꾸미기 이미지(아이콘·배경)는 PNG·JPEG·WebP·GIF, WebP·GIF는 움직여도 된다. 동영상은 Publisher가 움직이는 WebP로 바꿔 넣고, Launcher는 WebP·GIF만 재생(보이지 않을 때·게임 중·움직임 줄이기 때 멈춤). 읽는 쪽은 지난 `meta`와 비교해 바뀐 것(추가·업데이트 v1 → v2·제거)을 보여 준다. 필드 추가 없음, `schemaVersion` 1 (MANIFEST_V1 §3.4·§7.8) |
| E-016 | 2026-11-30 | 플레이어 런처는 고른 배포의 명세에 적힌 다운로드 호스트를 따로 묻지 않는다(배포를 고른 것이 확인). 모든 파일은 크기·해시로 확인. 서버 엔진은 지금처럼 처음 보는 호스트를 사람에게 확인 (MANIFEST_V1 §2.8) |
| E-020 | 2026-12-01 | 세 프로그램의 자체 업데이트는 **빌드 때 정한 GitHub 저장소의 릴리스**를 본다(`DSE_`/`DP_`/`DL_UPDATE_REPO`, 비우면 Cargo.toml의 `repository`; 워크플로는 `github.repository`를 넣어 포크는 자기 릴리스를 본다). 비공개 저장소는 읽기 전용 토큰(빌드에 넣거나 사용자가 넣음, OS 보호 저장소). 릴리스 파일 이름 `*_x64-setup.exe`·`*_x64_portable.zip`, 해시는 GitHub `digest` 또는 `SHA256SUMS.txt` — 없으면 설치하지 않는다. 설치는 앱이 끝나기를 기다린 도우미가 조용한 설치 또는 포터블 덮어쓰기(`data` 폴더 유지) 뒤 다시 띄운다. 공통 코드는 Core `dot-update` |
| E-021 | 2026-12-07 | 모드 로더 판을 고르는 규칙은 Core `dot-loader` 하나다: Fabric은 meta가 `stable`로 표시한 판(베타 제외), NeoForge는 게임 버전에 맞는 가장 새 정식판(정식판이 없을 때만 가장 새 베타, 알파·스냅숏 제외), Forge는 `promotions_slim.json`의 recommended → latest이고 Minecraft 1.17부터. 판 문자열은 1~64자의 영숫자와 `.-_+`만. 퍼블리셔가 새 프로젝트에 채우는 판과 엔진·런처가 설치하는 판이 같다 |
| E-022 | 2026-12-07 | 명세 규칙 중 세 제품이 똑같이 검사하는 것(경로·패턴·예약 경로·비밀 파일 이름·보호 경로·묶음 파일)은 Core `dot-manifest` 하나로 검사한다. 서버 명세의 예약 경로는 엔진이 실제로 거부하는 전체(§5.3 + 엔진 자신의 `dse-*`·`cache`·`.fabric`·`plugins/.paper-remapped`·모드 로더 시작 파일)이고, 퍼블리셔도 같은 목록으로 막는다. 문서 자체를 읽는 코드는 제품마다 쓰는 필드가 달라 각 제품에 둔다 |
| E-019 | 2026-11-30 | C-5 게임 옵션: `client-manifest`의 선택 필드 `options`(`enforce` 늘 맞춤, `initial` 없을 때만). 런처는 `options.txt`의 다른 줄을 지키며 키 단위로 합친다. 필드 추가라 `schemaVersion` 1 유지 (MANIFEST_V1 §6.6) |
| E-018 | 2026-11-30 | C-4 인게임 서버 목록: `client-manifest`의 선택 필드 `serverList`(이름·주소·리소스팩). 런처는 `servers.dat`를 덮지 않고 맨 앞에 합치며, 자기가 넣은 항목만 바꾸거나 지운다. 필드 추가라 `schemaVersion` 1 유지 (MANIFEST_V1 §6.5) |
| E-015 | 2026-11-29 | C-8 공지 썸네일: `notices.json` 항목의 선택 필드 `image`(주소, 해시 고정 없음). 런처는 오른쪽 목록 카드에 썸네일·제목을 보여 준다. 필드 추가라 `schemaVersion` 1 유지 (MANIFEST_V1 §7.5) |
| E-014 | 2026-11-29 | C-7 꾸미기 이미지(서버 아이콘·배경 슬라이드)는 배포 폴더의 해시 고정 참조나 해시 없는 링크(이미지 호스팅 등) 둘 다 쓸 수 있다. 링크는 꾸미기에만 (MANIFEST_V1 §7.8) |
| E-013 | 2026-11-29 | 세 제품 모두 공식 릴리스를 고치지 않고 쓸 수 있게 한다. 런처는 관리자가 주소를 정하지 않았으면 플레이어가 설정에 서버 목록 주소를 넣고(런처 D-L13), 꾸미기는 `branding`, 고쳐 빌드할 곳은 한 파일 + `.env` (원칙 §3-6) |
| E-012 | 2026-11-29 | C-6 네트워크 대상: 채널 `targets[]`(`id`·`name`·`role`·`serverManifest`)로 프록시·백엔드마다 서버 명세를 하나씩 적는다. `serverManifest`와 함께 쓰지 않음, 필드 추가라 `schemaVersion` 1 유지 (MANIFEST_V1 §7.7) |
