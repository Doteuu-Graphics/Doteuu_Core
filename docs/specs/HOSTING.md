# 배포 폴더와 호스팅 (v1 초안)

> 문서 종류: 명세·결정 · 상태: **초안** · 최종 수정: 2026-11-28
> 짝 문서: [`MANIFEST_V1.md`](MANIFEST_V1.md) (파일 형식) · 생태계: [`../ECOSYSTEM.md`](../ECOSYSTEM.md)
> 외부 사실 확인(2026-11-28): GitHub 공식 문서(파일 크기·LFS·Releases·Pages·이용 정책), Google Drive API 문서, Dropbox 도움말, Microsoft Graph 문서. 출처 §7.

이 문서는 **관리자가 만든 배포 파일을 어디에 어떻게 올리고, 런처·서버 엔진이 어떻게 찾아 받는지**를 정한다. 목표는 비개발자도 앱 등록이나 API 키 없이 배포할 수 있는 것이다.

---

## 1. 무엇을 올려야 하나 — 생각보다 적다

| 파일 | 누가 호스팅하나 |
| --- | --- |
| 공개 모드·리소스팩·쉐이더 (Modrinth 등) | **올리지 않는다.** 명세에 원본 주소(예: `cdn.modrinth.com`)와 해시만 적는다 (MANIFEST_V1 §2.8) |
| 관리자가 직접 만든 파일 (설정 파일, 서버 전용 리소스팩, Bedrock 팩, 배너 이미지) | 관리자의 배포 폴더 |
| 명세 JSON (`distribution.json`, 클라이언트·서버 명세) | 관리자의 배포 폴더 |

그래서 대부분의 배포는 **수십 MB 이하**다. 큰 것은 직접 만든 리소스팩 정도다.

## 2. 배포 폴더 구조 (H-001)

Dot Publisher가 만드는 "내보내기 폴더"이자, 손으로 만들 때도 따르는 표준 구조다.

```
<배포 폴더>/
├─ distribution.json              ← 유일하게 내용이 바뀌는 파일. 런처가 이 주소를 안다
├─ client-<sha256>.json           ← 클라이언트 명세 (내용의 SHA-256이 이름) — 바뀌지 않음
├─ server-<sha256>.json           ← 서버 명세 (같은 방식) — 바뀌지 않음
└─ objects/
   └─ <sha256 앞 2자>/<sha256>    ← 직접 만든 파일. 이름이 곧 해시 — 바뀌지 않음
```

- **distribution.json만 바뀐다.** 새 버전을 배포하면 새 명세 파일과 새 객체가 추가되고, `distribution.json`이 새 명세를 가리키도록 바뀐다. 옛 파일은 남겨 두면 롤백이 "distribution.json을 예전 것으로 되돌리기"로 끝난다.
- 이름이 해시라서 **웹 캐시(CDN)가 옛 내용을 줄 걱정이 없다.** 캐시 때문에 `distribution.json`만 잠깐 옛것이 보일 수는 있는데, 그래도 그것이 가리키는 명세·객체는 모두 그대로 있으므로 일관된 옛 버전이 받아진다.
- 명세는 폴더 맨 위에 둔다. 명세 안의 상대 주소는 명세 위치 기준이고 `..`를 쓸 수 없으므로(MANIFEST_V1 §2.8), 맨 위에 있어야 `objects/…`를 가리킬 수 있다.
- 같은 내용은 한 번만 저장된다(채널·버전·서버 사이에서 공유).
- `objects/` 안의 파일은 원래 이름이 아니라 해시 이름이다. 어디에 놓을지는 명세의 `path`가 정한다. 손으로 확인할 때는 명세의 `meta.name`을 본다.

## 3. 호스팅 방식 (H-002)

명세의 `sources`는 여러 개를 적을 수 있고, 런처는 차례로 시도한다(MANIFEST_V1 §2.8). 그래서 아래 방식을 섞어 미러로 쓸 수도 있다.

### 방식 A — 웹 폴더 (상대 주소) · 가장 단순
배포 폴더를 **경로 그대로** 공개하는 정적 웹 호스트면 무엇이든 된다. 명세는 상대 주소만 쓰면 되고, 런처에는 `https://…/distribution.json` 하나만 알려 주면 된다.

| 호스트 | 비용·한도 | 난이도 | 메모 |
| --- | --- | --- | --- |
| 지금 쓰는 방식: 개인 리눅스 서버(예: 오라클 프리 티어) + 웹 서버/리버스 프록시 | 서버 사양만큼 | 중 | 그대로 사용 가능. 폴더를 업로드하면 끝 |
| **GitHub Pages** (공개 저장소) | 사이트 1GB, 월 100GB 소프트 한도, git으로 올리는 파일은 100MiB 미만 | 하~중 | 브라우저로 올리면 파일당 25MiB·한 번에 100개. LFS 파일은 Pages에서 못 씀 |
| Cloudflare R2·S3 등 공개 버킷 | 서비스 요금제 | 중 | 계정·버킷 설정 필요 |
| (나중) **도트 서버 엔진**이 배포 폴더를 직접 공개 | 집 회선 | 하 | 엔진 M4(원격 접속)·HTTPS 이후. "함께 쓰면 더" 기능 |

### 방식 B — GitHub 저장소 + Releases · **비개발자 추천 (Publisher 자동)**
- 작은 파일(`distribution.json`, 명세)은 **공개 저장소**에 두고 GitHub Pages로 공개한다.
- 객체(직접 만든 파일)는 **Release 자산**으로 올린다: 파일당 2GiB 미만, 릴리스당 자산 1000개, 문서상 총 용량·대역폭 제한 없음(단 이용 정책의 "과도한 대역폭" 조항은 적용).
- Release 자산은 상대 주소로 가리킬 수 없으므로, 명세의 `sources`에 **절대 주소**를 적는다. Publisher가 올리면서 채운다.
- **사용자가 할 일은 GitHub 계정으로 로그인하는 것뿐**이다. Publisher는 Doteuu가 한 번 등록한 GitHub App으로 기기 인증(Device Flow)을 쓰므로 사용자는 앱 등록·키가 필요 없다(서버 엔진 D-055와 같은 방식). 권한은 배포 저장소 하나의 Contents 쓰기만.
- 손으로 할 때: 저장소에 `distribution.json`과 명세를 웹으로 올리고, 25MiB가 넘는 파일은 Release를 만들어 끌어다 놓는다.

### 방식 C — 파일별 공유 링크 · 고급·임시
- Dropbox처럼 **파일마다 공개 직접 다운로드 링크**를 주는 곳은 `sources`에 절대 주소로 넣으면 쓸 수 있다. Dropbox는 링크 끝을 `dl=1`로 바꾸면 바로 받아지고, 무료(Basic) 계정은 **하루 20GB·다운로드 10만 회**를 넘으면 공유가 24시간 멈춘다.
- 파일마다 링크를 손으로 복사해야 하므로 Publisher 자동화 없이는 불편하다. 미러 용도로만 권한다.

### 지원하지 않음 — Google Drive를 다운로드 원본으로 쓰기 (H-003)
- 공개 폴더 안 파일을 **경로로 찾을 수 없다**(Drive는 ID 기반). 폴더 목록을 보려면 공식적으로 **API 키나 OAuth가 필요**하다.
- 키 없이 받는 `uc?export=download` 같은 주소, 큰 파일의 바이러스 검사 확인 페이지, "다운로드 할당량 초과"는 **공식 문서에 없는 동작**이라 언제든 바뀔 수 있다.
- 그래서 런처의 다운로드 원본으로는 쓰지 않는다. Google Drive는 서버 엔진의 **백업 저장소**로만 쓴다.
- OneDrive 개인 공유도 공식 문서상 Shares API에 인증이 필요해 같은 이유로 제외한다.

### 추천 요약
| 관리자 | 추천 |
| --- | --- |
| 서버를 이미 운영(리눅스·리버스 프록시) | **A** — 지금 방식 그대로, 폴더만 올리면 됨 |
| 비개발자, 무료로 쉽게 | **B** — Publisher에서 GitHub 로그인 → "배포" 버튼 |
| 안정성을 더 원함 | A + B 미러 (`sources` 두 개) |

### 공지 (H-006)
- 공지(`notices.json`과 마크다운·HTML 본문, MANIFEST_V1 §7.5)는 **배포 폴더와 따로 둘 수 있다.** 자주 바뀌므로 해시로 고정하지 않고, `distribution.json`에는 주소만 적는다.
- 가장 쉬운 방법은 **GitHub 공개 저장소에 `notices.json`과 `.md` 파일을 두고**, 웹에서 바로 고치는 것이다(웹 편집기로 마크다운 작성 → 저장하면 끝). 런처에는 `https://raw.githubusercontent.com/<계정>/<저장소>/<브랜치>/notices.json` 같은 원본 주소를 적는다. raw 주소의 캐시 시간은 공식 문서에서 확인하지 못했다(바로 반영되지 않을 수 있음).
- 웹 폴더(방식 A)에 함께 두어도 된다.

## 4. 런처가 찾는 방법 (H-004)

1. 런처는 관리자가 정한 **`distribution.json` 주소 하나**만 안다: 실행 파일 옆 `launcher.json`의 `{ "distribution": "https://…" }`(또는 빌드 때 넣은 값). Publisher가 설치 파일·압축본에 넣어 준다. 플레이어는 주소를 입력하지 않는다.
2. `distribution.json` → 서버 항목의 채널 → `manifest` 참조(상대·절대 주소 + 크기·해시) → 클라이언트 명세 → 파일 항목의 `sources`.
3. 모든 파일은 **크기·해시를 확인**하고, 런처의 해시 캐시에 저장한다. 같은 해시는 다시 받지 않는다.
4. `distribution.json`은 런처를 켤 때와 "다시 불러오기" 때마다 새로 받고, 실패하면 마지막으로 받은 것을 쓴다.
5. 주소 규칙(https만, 상대 주소에 `..` 금지, 리디렉션 최대 5번 https만)은 MANIFEST_V1 §2.8을 따른다.

## 5. 서버 엔진이 찾는 방법 (H-005)

- 1단계(가져오기): 관리자가 엔진 화면에서 `server-<sha256>.json` 파일을 고르거나 **배포 주소(`distribution.json`) + 서버 id**를 넣는다. 엔진이 서버 명세를 찾아 받고 적용한다(MANIFEST_V1 §4·§5).
- 엔진은 서버 명세 위치를 `distribution.json`의 서버 항목에서 찾는다: 서버 항목 채널의 `serverManifest` 참조(MANIFEST_V1 §7.2), 네트워크면 채널 `targets[]`에서 자기 대상 `id`의 `serverManifest`(§7.7). 그래서 런처와 엔진이 **같은 배포 폴더 하나**를 본다.

## 6. 결정 기록

| 번호 | 결정 |
| --- | --- |
| H-001 | 배포 폴더 표준 구조: `distribution.json`만 바뀌고, 명세는 `client-<sha256>.json`·`server-<sha256>.json`, 직접 만든 파일은 `objects/<2>/<sha256>` (내용 주소, 불변) |
| H-002 | 호스팅은 A(웹 폴더, 상대 주소)·B(GitHub 저장소+Releases, Publisher 자동, 절대 주소)·C(파일별 공유 링크, 미러용) 세 가지. 비개발자 기본 추천은 B |
| H-003 | Google Drive·OneDrive 공유 폴더는 다운로드 원본으로 지원하지 않음(키 없이 경로 접근 불가, 비공식 동작 의존) |
| H-004 | 런처는 관리자가 `launcher.json`으로 정한 `distribution.json` 하나만 따라간다 |
| H-005 | 서버 엔진도 같은 `distribution.json`에서 서버 명세(`serverManifest`)를 찾는다 |
| H-006 | 공지는 해시로 고정하지 않는 별도 위치(`notices`)에 두며, GitHub 저장소의 마크다운이 가장 쉬운 방법 |

## 7. 출처 (2026-11-28)
- GitHub: About large files (파일 50MiB 경고·100MiB 차단, 브라우저 업로드 25MiB), Adding a file (한 번에 100개), About Git LFS / LFS 요금(무료 월 10GiB 대역폭·저장, 초과 시 차단, Pages에서 LFS 불가), About releases (자산 2GiB 미만·1000개, 총 용량·대역폭 제한 없음), GitHub Pages limits (1GB, 월 100GB 소프트, 시간당 10회 빌드), Acceptable Use Policies §9 과도한 대역폭 — docs.github.com
- Google Drive API: Search files(공개 폴더 목록에 API 키 또는 OAuth), Manage downloads, Usage limits — developers.google.com/workspace/drive
- Dropbox 도움말: Force download(`dl=1`), Banned links(Basic 하루 20GB·10만 회, 24시간 정지) — help.dropbox.com
- Microsoft Graph: shares-get(인증 필요) — learn.microsoft.com
- 확인 못 함: raw.githubusercontent.com의 사용 한도·캐시 시간, Release 다운로드 주소가 다른 호스트로 넘어가는지, Dropbox 공유 폴더 안 파일을 하위 경로로 받기
