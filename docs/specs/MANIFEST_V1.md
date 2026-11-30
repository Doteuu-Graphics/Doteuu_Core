# 배포 명세 v1 (초안)

> 문서 종류: 파일 계약 명세 · 상태: **초안** (태그 전, 바뀔 수 있음) · 최종 수정: 2026-11-28
> 생태계 기준: [`ECOSYSTEM.md`](../ECOSYSTEM.md) §5 · 호스팅·배포 폴더: [`HOSTING.md`](HOSTING.md) · 스키마: [`schemas/v1/`](../../schemas/v1/) · 예시: [`examples/v1/`](../../examples/v1/)
> 외부 사실 확인(2026-11-28): Modrinth 모드팩 형식(`.mrpack`)·API v2 Version·Project 객체, Microsoft Learn의 팩 `manifest.json`·BDS 시작하기·`server.properties` 문서. 출처는 §10.

이 문서는 dot. 생태계의 세 가지 공개 파일 계약을 정한다.

| 파일 | `format` 값 | 만드는 쪽 | 읽는 쪽 | 무엇 |
| --- | --- | --- | --- | --- |
| `server-manifest.json` | `dot.server-manifest` | Publisher, 사람 | Server Engine | 서버 폴더에 깔 파일과 팩 |
| `client-manifest.json` | `dot.client-manifest` | Publisher, 사람 | Launcher | 게임(인스턴스) 폴더에 깔 파일 |
| `distribution.json` | `dot.distribution` | Publisher, 사람 | Launcher | 런처에 보일 서버 목록과 채널별 명세 위치 |

`dot-project.json`(Publisher의 프로젝트 원본)은 v1 공개 계약에 넣지 않는다 (§9).

문서 속 "반드시(MUST)", "해야 한다(SHOULD)", "해도 된다(MAY)"는 RFC 2119의 뜻으로 쓴다.

---

## 1. 설계 원칙

1. **사람이 손으로 쓸 수 있다.** 필수 필드를 적게 두고, 기본값이 있는 필드는 생략해도 된다. 다른 도구가 만들어도 된다.
2. **읽는 쪽이 안전을 책임진다.** 명세는 믿을 수 없는 입력으로 다룬다. 경로·해시·크기·주소 규칙을 읽는 쪽이 모두 검사하고, 하나라도 어기면 **적용하지 않는다**(일부만 적용하지 않는다).
3. **게임 본체는 명세로 나르지 않는다.** 서버 프로그램(BDS·서버 JAR)·모드 로더·Java 런타임·마인크래프트 클라이언트는 명세에 파일로 넣지 않는다. 명세는 `minecraft.version`·`loader`로 **무엇을 원하는지**만 적고, 읽는 쪽이 공식 출처에서 직접 받는다 (서버 엔진의 "공식 출처만 자동 다운로드" 원칙, E-006).
4. **사람이 관리하는 데이터는 건드리지 않는다.** 월드, 서버 설정, 허용 목록, 스크린샷 같은 것은 명세로 바꿀 수 없다 (§5.3, §6.3). EULA 동의 파일도 명세로 쓸 수 없다.
5. **바뀐 것만 받는다.** 같은 내용인지는 해시로 판단한다. 명세의 `version`은 사람에게 보여 주는 표시일 뿐 비교하지 않는다.

## 2. 공통 규칙

### 2.1 인코딩과 크기
- JSON(RFC 8259), UTF-8. 읽는 쪽은 앞의 BOM을 무시해야 한다(SHOULD).
- 읽는 쪽은 16MiB가 넘는 명세 파일을 거부해도 된다(MAY).

### 2.2 공통 머리 필드
| 필드 | 형식 | 필수 | 설명 |
| --- | --- | --- | --- |
| `format` | 문자열 | ✅ | 파일 종류. 위 표의 값 중 하나 |
| `schemaVersion` | 정수 | ✅ | 이 문서는 `1` |
| `id` | 문자열 | ✅ | 이 배포의 고정 식별자. `^[a-z0-9][a-z0-9._-]{0,63}$`. 같은 서버(또는 배포)의 버전이 바뀌어도 그대로 둔다 |
| `name` | 문자열 | | 사람에게 보일 이름 (1~100자) |
| `version` | 문자열 | ✅(명세) / 선택(`distribution`) | 배포 버전 표시 (1~64자, 형식 자유). 비교하지 않는다 |
| `createdAt` | 문자열 | | 만든 시각, RFC 3339 (`2026-11-28T12:00:00+09:00`) |
| `generator` | 객체 | | 만든 도구 `{ "name": "Dot Publisher", "version": "0.1.0" }` |

- `$schema` 필드는 써도 되고 읽는 쪽은 무시한다.

### 2.3 버전과 호환 (`schemaVersion`)
- **모르는 필드는 무시한다.** 필드를 더하는 변경은 `schemaVersion`을 올리지 않는다.
- 도구가 자기만의 필드를 넣을 때는 `x-` 접두사를 쓴다(`x-publisher-notes`). 앞으로 정식 필드와 겹치지 않는다.
- 읽는 쪽이 아는 것보다 큰 `schemaVersion`을 만나면 **적용하지 않고** "프로그램을 업데이트하라"고 알린다.
- 하위 호환을 깨는 변경(필드 뜻·기본값 변경, 필수 필드 추가)만 `schemaVersion`을 올린다. 읽는 쪽은 이전 버전 읽기를 유지한다.
- **모르는 열거값**(예: 새 `sync` 값)을 만나면 그 값을 가진 항목을 처리할 수 없는 것으로 본다. 명세의 파일·팩 항목이면 명세 전체를 적용하지 않고, `distribution`의 서버 항목이면 그 서버만 목록에서 뺀다. 그래서 열거값 추가는 `schemaVersion`을 올리지 않아도 오래된 읽는 쪽이 안전하게 멈춘다.
- 예약 필드: `signatures`(명세 서명, 2단계 이후). 지금은 쓰지 않는다.

### 2.4 경로 (`path`)
명세 안의 모든 경로는 **기준 폴더**(서버 명세는 서버 폴더, 클라이언트 명세는 게임 폴더)에 대한 상대 경로다. 읽는 쪽은 다음을 모두 검사해야 한다(MUST). 하나라도 어기면 명세 전체를 거부한다.

- 구분자는 `/`만. `\`는 쓸 수 없다.
- `/`·드라이브 이름(`C:`)으로 시작하지 않는다. `:`는 어디에도 쓸 수 없다(드라이브, NTFS 대체 스트림).
- 빈 조각(`a//b`), `.`, `..` 조각이 없다.
- 제어 문자(U+0000~U+001F)와 `* ? " < > |`가 없다.
- 조각이 공백이나 `.`으로 끝나지 않는다.
- 조각이 Windows 예약 이름이 아니다: `CON PRN AUX NUL COM1~COM9 LPT1~LPT9` (대소문자 무시, 확장자가 붙어도 예약 이름이다: `nul.txt`).
- 조각은 255바이트, 전체는 1024바이트 이하.
- 한 명세 안에서 **대소문자를 무시하고 같은 경로가 두 번** 나오지 않는다. 한 경로가 다른 경로의 상위 폴더여도 안 된다(`mods/a.jar`와 `mods/a.jar/b`).
- 적용할 때 실제 경로가 기준 폴더 밖으로 나가지 않는지 다시 확인한다(심볼릭 링크·정션을 따라가지 않는다).

Modrinth `.mrpack`의 경로 규칙(`..` 금지, 드라이브·`/`·`\`로 시작 금지)을 포함하고 Windows 규칙을 더했다.

### 2.5 경로 패턴 (`protectedPaths`)
- §2.4 규칙에 `*`(한 조각 안의 아무 글자)와 `**`(여러 조각)만 더한다. 대소문자를 무시한다.
- 폴더 이름만 쓰면(`screenshots`) 그 폴더와 아래 전체(`screenshots/**`)를 뜻한다.

### 2.6 해시 (`hashes`)
| 키 | 길이 | 쓰임 |
| --- | --- | --- |
| `sha256` | 소문자 16진수 64자 | 검증용 (Publisher가 직접 만든 파일의 기본) |
| `sha512` | 소문자 16진수 128자 | 검증용 (Modrinth가 제공하므로 내려받지 않고 명세를 만들 수 있다) |
| `sha1` | 소문자 16진수 40자 | 참고용. 검증 근거로 쓰지 않는다 |

- `sha256`과 `sha512` 중 **하나 이상**이 반드시 있다 (E-005).
- 읽는 쪽은 `sha256`·`sha512`를 모두 지원해야 하고(MUST), 있는 것은 **모두** 맞아야 한다.
- 모르는 해시 키는 무시한다.

### 2.7 크기 (`size`)
- 바이트 단위 정수, 필수. 읽는 쪽은 받는 중에 `size`를 넘으면 즉시 끊고 거부한다. 다 받은 뒤 크기가 다르면 거부한다.

### 2.8 받을 곳 (`sources`)
```json
"sources": [
  { "url": "https://cdn.modrinth.com/data/AANobbMI/versions/u1OEbNKx/sodium-fabric-0.6.0+mc1.21.1.jar" },
  { "url": "files/sodium-fabric-0.6.0+mc1.21.1.jar" }
]
```
- 1개 이상, 적힌 순서대로 시도한다. 하나가 실패하거나 해시가 틀리면 다음으로 넘어간다.
- `url`은 `https:` 절대 주소이거나 **상대 주소**다. 상대 주소는 명세 파일의 위치를 기준으로 푼다(RFC 3986). 명세를 로컬 파일로 열었다면 명세 파일이 있는 폴더 기준이다.
- 상대 주소에는 `..` 조각을 쓸 수 없고 `//`로 시작할 수 없다. 그래서 상대 주소는 늘 명세 파일이 있는 폴더 아래를 가리킨다.
- `http:`, `file:` 등 다른 스킴은 거부한다. 리디렉션은 최대 5번, `https:`로만 따라간다.
- 주소는 RFC 3986에 맞게 인코딩한다(인코딩하지 않은 공백 금지).
- Publisher가 직접 만든 파일은 관리자의 저장소(로컬 폴더·Google Drive·S3 등)에 올리고, 공개 모드는 원본 주소만 적는다 (ECOSYSTEM §5).
- **처음 보는 호스트**가 명세에 있으면 읽는 쪽은 적용 전에 사람에게 호스트 목록을 보여 주고 확인을 받아야 한다(SHOULD). 확인한 호스트는 그 배포(`id`)에 대해 기억해도 된다. 단 플레이어 런처처럼 사람이 그 배포를 직접 고른(또는 관리자가 빌드에 넣은) 경우에는, 배포를 고른 것을 그 배포가 적은 호스트에 대한 확인으로 보고 따로 묻지 않아도 된다(MAY, E-016). 크기·해시 확인은 그대로 한다.
- 소스 객체의 다른 종류(예: 저장소 연결로 받기)는 나중에 필드를 더해 넣는다. 지금 `url`이 없는 소스는 건너뛴다.

## 3. 파일 항목 (`files[]`)

두 명세가 같은 파일 항목을 쓴다.

| 필드 | 형식 | 필수 | 기본 | 설명 |
| --- | --- | --- | --- | --- |
| `path` | 경로 | ✅ | | 놓을 곳 (§2.4) |
| `type` | `file` \| `archive` | | `file` | `archive`면 받은 ZIP을 `path` **폴더**에 푼다 (§3.2) |
| `size` | 정수 | ✅ | | 받는 파일의 크기 (§2.7) |
| `hashes` | 객체 | ✅ | | 받는 파일의 해시 (§2.6) |
| `sources` | 배열 | ✅ | | 받을 곳 (§2.8) |
| `sync` | `enforce` \| `initial` | | `enforce` | 동기화 정책 (§3.1) |
| `group` | 문자열 | | | 선택 설치 묶음 id. **클라이언트 명세만** (§6.2) |
| `unpackedSize` | 정수 | | | `archive`를 푼 전체 크기. 있으면 넘을 때 거부 |
| `origin` | 객체 | | | 출처 정보, 적용에 쓰지 않음 (§3.3) |
| `meta` | 객체 | | | 화면 표시용 정보, 적용에 쓰지 않음 (§3.4) |

### 3.1 동기화 정책 (`sync`)
| 값 | 뜻 | 예 |
| --- | --- | --- |
| `enforce` | 동기화할 때마다 명세와 같게 만든다. 해시가 다르면 바꾼다 | `mods/*.jar`, 서버 팩 |
| `initial` | 없을 때만 놓는다. 그 뒤로는 사용자가 바꿔도 그대로 둔다 | `options.txt`, 기본 설정 파일 |

ECOSYSTEM §5의 나머지 두 정책은 다른 장치로 표현한다.
- **선택 설치**(`shaderpacks/*`) → 클라이언트 명세의 `group` + `optionalGroups` (§6.2)
- **사용자 관리**(`screenshots/*`) → `protectedPaths`와 기본 보호 경로 (§5.3, §6.3)

### 3.2 묶음 파일 (`type: "archive"`)
- 받은 파일은 ZIP이다. `path`는 **폴더**이고 ZIP의 내용을 그 폴더에 푼다. Bedrock 팩(`.mcpack`)이나 설정 폴더 묶음에 쓴다.
- `enforce`면 그 폴더를 ZIP 내용과 **똑같이** 만든다(ZIP에 없는 파일은 치운다, §4.3).
- ZIP 안의 각 항목 경로도 §2.4 규칙으로 검사한다(Zip Slip 방지). 심볼릭 링크 항목은 거부한다.
- 풀어낸 전체 크기가 `unpackedSize`(있으면) 또는 읽는 쪽의 상한(권장 2GiB)을 넘으면 거부한다.
- ZIP 맨 위에 폴더가 하나뿐이고 그 안에 내용이 있어도 그 폴더를 벗기지 않는다. 만드는 쪽이 맞춰서 묶는다.

### 3.3 출처 (`origin`)
적용에는 쓰지 않는 참고 정보다. Publisher가 업데이트 확인·화면 표시에 쓴다.
```json
"origin": { "provider": "modrinth", "projectId": "AANobbMI", "versionId": "u1OEbNKx" }
```
`provider` 값: `modrinth`, `curseforge`, `url`, `local` (모르는 값은 무시 — 이 필드는 §2.3의 열거값 규칙에서 뺀다).

### 3.4 화면 표시 정보 (`meta`)
런처가 "이 서버의 모드 목록"을 보여 줄 때 쓴다. 적용에는 쓰지 않는다. 모든 필드 선택.
```json
"meta": { "name": "Sodium", "version": "0.6.0", "description": "렌더링 최적화", "url": "https://modrinth.com/mod/sodium" }
```
- `name`(1~100자), `version`(1~64자), `description`(1000자 이하), `url`(https 주소, 런처는 사용자가 누를 때만 브라우저로 연다).
- 배포 폴더의 `objects/`는 해시 이름이라(HOSTING H-001), 사람이 볼 이름은 `meta.name`이 대신한다.
- 읽는 쪽은 지난번에 적용한 `meta`를 기억해 두었다가 "Sodium 0.6.0 → 0.6.1"처럼 **무엇이 바뀌었는지 보여 주는 데** 써도 된다(MAY, E-017). 같은 `path`의 해시가 바뀌면 업데이트, 없던 `path`는 추가, 사라진 `path`는 제거로 본다. `meta.version`이 없으면 해시가 바뀐 것만 알린다.
- 모드 jar는 파일 이름에 판이 들어가서 판이 바뀌면 `path`도 바뀌는 일이 많다. 이때 읽는 쪽은 `origin.projectId`(있을 때)가 같으면 제거·추가가 아니라 같은 항목의 업데이트로 본다.

## 4. 적용 절차 (읽는 쪽 공통)

명세의 결과는 "이 파일들이 이 상태여야 한다"이다. 어떻게 맞추는지는 제품이 정하되, 다음을 지킨다.

### 4.1 순서
1. **검사**: `format`·`schemaVersion`, 스키마, §2.4 경로, 예약·보호 경로, 중복, 참조(`group`, 팩 경로). 실패하면 아무것도 바꾸지 않는다.
2. **계획**: 지금 상태와 비교해 받을 것·바꿀 것·치울 것을 정한다. 해시가 같은 파일은 받지 않는다. 사람에게 요약을 보여 줄 수 있어야 한다.
3. **받기**: 같은 드라이브의 임시 폴더에 받고 크기·해시를 확인한다. 받은 파일은 해시로 캐시해 다음에 다시 쓴다(SHOULD).
4. **바꾸기**: 바뀌는 파일의 원래 내용을 옆에 옮겨 두고 바꾼다. 중간에 실패하면 옮겨 둔 것으로 되돌린다.
5. **기록**: 읽는 쪽 자신의 상태 기록(§4.2)을 마지막에 쓴다.

### 4.2 상태 기록
- 읽는 쪽은 자기가 놓은 파일의 경로·해시·정책을 따로 기록한다(형식은 제품이 정함, 공개 계약 아님).
- 이 기록으로 "명세에서 빠진 파일"을 안다.

### 4.3 빠진 파일 치우기
- 이전 명세로 **읽는 쪽이 놓았고** 새 명세에 없는 `enforce` 파일은 치운다. 단 지금 해시가 놓을 때와 다르면(사람이 고쳤으면) 치우지 않고 알린다.
- `initial` 파일은 명세에서 빠져도 치우지 않는다.
- `managedDirectories`에 적힌 폴더는 명세에 없는 파일을 **모두** 치운다(사람이 넣은 모드가 서버와 어긋나는 것을 막는다). 보호 경로는 예외다.
- "치운다"는 지우는 것이 아니라 읽는 쪽의 보관 폴더로 **옮기는 것**이다(SHOULD). 되돌릴 수 있어야 한다.

## 5. `server-manifest.json`

기준 폴더: **서버 폴더** — Bedrock은 `bedrock_server(.exe)`가 있는 폴더, Java는 서버 JAR가 있는 폴더. 도트 서버 엔진에서는 인스턴스의 `server/` 폴더다.

### 5.1 필드
| 필드 | 형식 | 필수 | 설명 |
| --- | --- | --- | --- |
| 공통 머리 (§2.2) | | ✅ | `format: "dot.server-manifest"` |
| `minecraft` | 객체 | ✅ | `{ "edition": "bedrock" \| "java", "version": "1.21.40" }` — 이 버전의 공식 서버가 필요하다는 뜻 |
| `software` | 객체 | | 서버 프로그램 `{ "name": "paper", "version": "26.3", "build": "26.3" }` (§5.4). 없으면 Java는 바닐라(또는 `loader`), Bedrock은 BDS |
| `loader` | 객체 | | Java만. `{ "type": "fabric" \| "quilt" \| "forge" \| "neoforge", "version": "0.16.9" }`. 없으면 바닐라. Bedrock에 있으면 거부 |
| `files` | 배열 | ✅ | 파일 항목 (§3). 비어도 된다. `group`은 쓸 수 없다 |
| `managedDirectories` | 경로 배열 | | §4.3 |
| `protectedPaths` | 패턴 배열 | | 읽는 쪽이 절대 바꾸거나 치우지 않을 곳. 명세의 파일이 여기에 걸리면 거부 |
| `bedrock` | 객체 | | Bedrock만 (§5.2) |

- 읽는 쪽은 `minecraft.version`과 지금 서버 버전이 다르면 적용 전에 알려야 한다. 버전을 맞추는 것(엔진의 서버 업데이트)은 사람이 정한다.

### 5.2 Bedrock 팩 (`bedrock`)
```json
"bedrock": {
  "packs": [
    { "type": "behavior", "uuid": "1f6a9c2e-...", "path": "behavior_packs/dot_example_bp" },
    { "type": "resource", "uuid": "8b3d0e47-...", "path": "resource_packs/dot_example_rp" }
  ],
  "requireClientPacks": true
}
```
| 필드 | 형식 | 설명 |
| --- | --- | --- |
| `packs[].type` | `behavior` \| `resource` | 팩 종류 |
| `packs[].uuid` | UUID | 팩 `manifest.json`의 `header.uuid`. 풀어낸 팩과 다르면 거부 |
| `packs[].version` | 문자열 | 있으면 `header.version`과 맞는지 확인 (`"1.0.0"`). 배열 `[1,0,0]` 형식의 팩도 같은 값이면 맞다 |
| `packs[].path` | 경로 | 팩 폴더. `files`에 같은 경로의 `archive` 항목이 있어야 한다 |
| `requireClientPacks` | 불리언 | 있으면 `server.properties`의 `texturepack-required`를 이 값으로 둔다 |

- 팩 폴더는 서버 맨 위의 `behavior_packs/`·`resource_packs/` 아래에 둔다. Microsoft 문서에 따르면 이곳의 팩은 서버의 어느 월드에서나 쓸 수 있다(월드 폴더 안의 팩은 그 월드에서만). 월드 폴더(`worlds/**`)는 예약 경로라 명세로 쓸 수 없다.
- 읽는 쪽은 지금 월드(`level-name`)의 `world_behavior_packs.json`·`world_resource_packs.json`에 `packs`를 켠다(`pack_id`·`version`). 명세에서 빠진 팩은 이전에 자기가 켠 것만 끈다. 이 파일 형식은 Microsoft 시작하기 문서에 없어 서버 엔진의 기존 구현(수집 애드온, `collector.rs`)을 따른다.
- 실행 중인 서버에는 적용하지 않는다. 엔진은 정지 상태에서만 적용하거나(1단계), 백업 → 정지 → 적용 → 시작 → 확인을 스스로 한다(3단계, ECOSYSTEM §4).

### 5.3 예약 경로 (명세로 쓸 수 없음)
| 에디션 | 경로 | 이유 |
| --- | --- | --- |
| 공통 | `server.properties` | 포트·공개 설정은 엔진이 관리. 팩 강제 여부만 `requireClientPacks`로 |
| Bedrock | `bedrock_server`, `bedrock_server.exe`, `*.dll`(맨 위) | 서버 프로그램은 공식 출처에서 |
| Bedrock | `worlds/**`, `allowlist.json`, `permissions.json` | 월드·권한은 사람이 관리 |
| Java | `eula.txt` | **EULA 자동 동의 금지** |
| Java | `*.jar`(맨 위), `libraries/**`, `versions/**` | 서버·로더는 공식 출처에서 |
| Java | `world/**`, `world_nether/**`, `world_the_end/**`, `ops.json`, `whitelist.json`, `banned-players.json`, `banned-ips.json`, `usercache.json` | 월드·권한은 사람이 관리 (Java 목록은 엔진 M6에서 확정) |
| Paper | `config/paper-global.yml` | 프록시 연결 비밀값(`proxies.velocity.secret`)이 들어 있음 — 엔진이 관리 (C-3) |
| Velocity | `velocity.jar`, `velocity.toml`, `forwarding.secret` | 프록시 설정·비밀값은 엔진이 관리 (C-3) |
| 공통 (비밀) | 이름이 `*.pem`·`*.key`·`*.p12`·`*.pfx`·`*.jks`·`.env`·`.env.*`·`forwarding.secret`인 파일, `plugins/floodgate/key.pem` | **비밀 파일은 명세로 나르지 않는다**(§5.5) |

읽는 쪽은 자기만의 예약 경로를 더할 수 있다(예: 엔진의 수집 애드온 `behavior_packs/dse_collector`). 명세가 그 경로를 쓰면 거부하고 이유를 알린다.

### 5.4 서버 프로그램 (`software`)
| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `name` | ✅ | `vanilla` \| `paper` \| `purpur` \| `velocity` \| `fabric`. 모르는 값이면 명세 전체를 적용하지 않는다(§2.3) |
| `version` | ✅ | 프로그램 버전. Paper·Purpur·바닐라는 게임 버전(`26.3`), Velocity는 프록시 버전(`4.3.1`) |
| `build` | | 특정 빌드(예: Paper 빌드 이름). 없으면 읽는 쪽이 그 버전의 최신 안정 빌드를 고른다 |

- 서버 프로그램 파일 자체는 명세에 넣지 않는다(E-006). 엔진이 공식 출처(PaperMC `fill.papermc.io`, Mojang 등)에서 받는다.
- `velocity`는 프록시다. `minecraft.version`은 "이 네트워크가 목표로 하는 게임 버전"(예: `26.3`)으로 적는다. 월드가 없으므로 월드 예약 경로는 적용하지 않는다.
- `fabric`은 `loader`의 `fabric`과 같은 뜻이다. 둘 다 있으면 버전이 같아야 한다.
- 플러그인(`plugins/*.jar`)·설정 파일(`plugins/<이름>/…`, `config/…`)은 보통의 파일 항목으로 넣는다. `managedDirectories: ["plugins"]`로 두면 명세에 없는 플러그인 jar가 치워진다(폴더 안 설정 폴더는 `protectedPaths`로 지킬 수 있다).

### 5.5 비밀값 (C-3)
- 프록시 연결 비밀값(Velocity `forwarding.secret`, Paper `config/paper-global.yml`의 `proxies.velocity.secret`), Floodgate `key.pem`, 인증서·개인 키, `.env`는 **명세로 나르지 않는다.** 배포 폴더는 공개될 수 있기 때문이다(HOSTING).
- 이런 값은 **읽는 쪽(서버 엔진)이 만들고 자기 비밀 저장소에 둔다.** 같은 네트워크의 프록시와 백엔드에는 엔진이 같은 값을 넣는다.
- 읽는 쪽은 §5.3의 비밀 파일 이름·경로를 쓰는 명세를 거부해야 한다(MUST).

## 6. `client-manifest.json`

기준 폴더: Java는 **게임 폴더**(런처가 서버마다 관리하는 `.minecraft`에 해당하는 폴더), Bedrock은 **게임 사용자 데이터의 `com.mojang` 폴더**(§6.4).

### 6.1 필드
| 필드 | 형식 | 필수 | 설명 |
| --- | --- | --- | --- |
| 공통 머리 (§2.2) | | ✅ | `format: "dot.client-manifest"` |
| `minecraft` | 객체 | ✅ | `{ "edition": "java" \| "bedrock", "version": "1.21.1" }`. Bedrock은 서버와 맞아야 하는 클라이언트 버전 |
| `loader` | 객체 | | §5.1과 같음. Java만 |
| `java` | 객체 | | `{ "majorVersion": 21 }` — 권장 Java. 없으면 런처가 공식 버전 정보로 정한다. Java만 |
| `bedrock` | 객체 | | Bedrock만 (§6.4) |
| `files` | 배열 | ✅ | 파일 항목 (§3) |
| `optionalGroups` | 배열 | | 선택 설치 묶음 (§6.2) |
| `managedDirectories` | 경로 배열 | | §4.3 (보통 `mods`) |
| `protectedPaths` | 패턴 배열 | | §5.1과 같은 뜻. 기본 보호 경로(§6.3)에 더한다 |
| `serverList` | 배열 | | 인게임 멀티플레이 목록에 넣을 서버 (§6.5, C-4). Java만 |
| `options` | 객체 | | `options.txt`에 합칠 게임 옵션 키 (§6.6, C-5). Java만 |

### 6.2 선택 설치 (`optionalGroups`)
```json
"optionalGroups": [
  { "id": "shaders", "name": "쉐이더", "description": "사양이 높은 PC 권장", "default": false }
]
```
- 파일의 `group`이 묶음 `id`를 가리킨다. 없는 `id`를 가리키면 거부. `group`이 없는 파일은 필수다.
- 플레이어의 선택은 런처가 기억한다. 처음에는 `default`를 따른다. 묶음을 끄면 그 묶음 파일을 §4.3처럼 치운다.
- 묶음 `id`는 `^[a-z0-9][a-z0-9._-]{0,63}$`.

### 6.3 기본 보호 경로 (런처가 늘 지킴)
`saves`, `screenshots`, `logs`, `crash-reports`, `servers.dat`. 명세가 이 경로에 파일을 두면 거부한다.

`resourcepacks`·`shaderpacks`에는 명세 파일을 둘 수 있다. 플레이어가 직접 넣은 파일은 그 폴더가 `managedDirectories`에 없는 한 건드리지 않는다(§4.3).

### 6.5 인게임 서버 목록 (`serverList`, C-4)
```json
"serverList": [
  { "name": "도트 네트워크", "address": "play.example.com", "resourcePack": "enabled" }
]
```
- 항목: `name`(1~64자, 필수), `address`(필수, `host` 또는 `host:port`. 공백·제어 문자 없음, 255자 이하), `resourcePack`(선택: `enabled` 서버 리소스팩 받기, `disabled` 받지 않기, 없거나 `prompt`면 게임이 물어봄). 최대 16개, 같은 `address`는 한 번만.
- 런처는 `servers.dat`(§6.3 보호 경로)를 **파일로 덮지 않고 합친다**:
  - 명세 항목은 목록 **맨 앞**에 명세 순서대로 둔다. 플레이어가 직접 넣은 항목은 순서·내용 그대로 남긴다.
  - 같은 `address`의 항목이 이미 있으면 새로 넣지 않고 그 항목의 이름·리소스팩 설정만 맞춘다(아이콘 등 다른 값은 지킨다).
  - 지난번에 런처가 넣었는데 이번 명세에 없는 항목은 지운다. 그래서 런처는 자기가 넣은 주소를 따로 기록한다.
  - `serverList`가 없으면 아무것도 바꾸지 않는다(빈 배열이면 런처가 넣었던 항목만 지운다).
- `servers.dat`는 압축하지 않은 NBT(빅엔디언)다. 읽을 수 없는 파일이면 옆에 보관하고 새로 만든다.
- 필드 추가라 `schemaVersion` 1을 유지한다. 모르는 런처는 무시한다.

### 6.6 게임 옵션 (`options`, C-5)
```json
"options": {
  "enforce": { "lang": "ko_kr" },
  "initial": { "key_key.drop": "key.keyboard.g", "renderDistance": "12" }
}
```
- `enforce`: 동기화할 때마다 그 값으로 맞춘다. `initial`: 플레이어의 `options.txt`에 그 키가 **없을 때만** 넣는다(처음 설치 때의 기본값).
- 키는 `^[A-Za-z0-9_.-]{1,128}$`(콜론 금지 — `options.txt`는 첫 콜론에서 키와 값을 나눈다). 값은 줄바꿈·제어 문자 없는 1024자 이하 문자열을 **게임이 쓰는 그대로** 적는다(예: `resourcePacks`는 `["vanilla"]`). 두 묶음 합쳐 200개 이하, 같은 키가 두 묶음에 함께 있으면 거부.
- 런처는 `options.txt`를 덮지 않는다: 명세에 없는 줄·순서는 그대로 두고, 있는 키는 그 줄의 값만 바꾸고, 없는 키는 끝에 붙인다. 파일이 없으면 이 키들만으로 만든다(나머지는 게임이 채운다).
- `options.txt`를 파일 항목(`sync: initial`)으로도 줄 수 있지만 둘을 함께 쓰면 파일이 먼저 놓이고 그 위에 `options`를 합친다.
- 필드 추가라 `schemaVersion` 1을 유지한다.

### 6.4 Bedrock 클라이언트 (`minecraft.edition: "bedrock"`)
Bedrock 서버의 **행동·리소스 팩은 BDS가 접속한 클라이언트에 보낸다**(ECOSYSTEM §6). 클라이언트 명세는 그 밖에 플레이어 쪽에 깔 것을 정한다: 서버가 보내지 않는 리소스팩(예: 고해상도·PBR 팩)과 필요한 게임 버전.

- 기준 폴더는 게임 사용자 데이터의 `com.mojang`이다. Windows GDK판은 `%APPDATA%\Minecraft Bedrock\Users\Shared\games\com.mojang`(Microsoft Learn "GDK Migration", 2026-11-28 확인). 런처가 실제 위치를 찾는다.
- `files`는 **`resource_packs/` 아래에만** 둘 수 있고, 팩은 `type: "archive"`로 푼다. 그 밖의 경로(월드 `minecraftWorlds/`, 설정 `minecraftpe/` 등)는 거부한다.
- `loader`·`java`는 쓸 수 없다. `optionalGroups`는 쓸 수 있다(예: "PBR 팩" 선택).
- `bedrock.packs`는 서버 명세 §5.2와 같은 모양이되 `type`은 `resource`만. `activate: true`(기본)면 런처가 그 팩을 **전역 리소스팩으로 켠다**. 켜는 파일 형식(`global_resource_packs.json`)은 L4 착수 때 실제 게임으로 확인한다.
- `minecraft.version`이 설치된 게임과 다르면 런처는 접속 전에 알린다(Bedrock은 서버와 버전이 맞아야 접속된다).
- 비공식 모드·쉐이더(실험 기능, 런처 D-L2)는 v1에 넣지 않는다. 필드 이름 `bedrock.experimental`을 예약한다.

```json
"bedrock": {
  "packs": [ { "type": "resource", "uuid": "…", "path": "resource_packs/dot_village_hd", "activate": true } ]
}
```

## 7. `distribution.json`

런처가 구독하는 목록. 서버마다 채널(Stable·Beta 등)과 그 채널의 클라이언트 명세 위치를 적는다.

### 7.1 필드
| 필드 | 형식 | 필수 | 설명 |
| --- | --- | --- | --- |
| 공통 머리 (§2.2) | | ✅ | `format: "dot.distribution"`, `version`은 선택 |
| `updatedAt` | 문자열 | | RFC 3339 |
| `branding` | 객체 | | 런처 화면 꾸미기 (§7.4) |
| `notices` | 객체 | | 모든 서버의 기본 공지 위치 `{ "url": … }` (§7.5). 서버 항목의 `notices`가 우선 |
| `servers` | 배열 | ✅ | §7.2 |

### 7.2 서버 항목 (`servers[]`)
| 필드 | 형식 | 필수 | 설명 |
| --- | --- | --- | --- |
| `id` | 식별자 | ✅ | 목록 안에서 고유 |
| `name` | 문자열 | ✅ | |
| `description` | 문자열 | | |
| `edition` | `java` \| `bedrock` | ✅ | 런처가 다루지 않는 에디션이면 그 서버를 목록에서 뺀다 |
| `bedrock` | 객체 | | **크로스 플레이**(C-1): Java 서버에 Bedrock으로도 들어올 수 있을 때. `{ "address": { "host": …, "port": 19132 }, "versions": { "min": "26.40", "max": "26.66" } }` (§7.6) |
| `address` | 객체 | ✅ | `{ "host": "play.example.com", "port": 25565 }`. `port`는 선택(에디션 기본값) |
| `icon` | 이미지 | | 서버 아이콘(PNG·JPEG·WebP·GIF, 움직이는 WebP·GIF 가능, 정사각형 권장). 참조 또는 링크 (§7.8) |
| `notices` | 객체 | | 이 서버의 공지 위치 `{ "url": "…/notices.json" }` (§7.5) |
| `banner` | 이미지 | | 서버 배경 이미지(PNG·JPEG·WebP·GIF, 움직이는 WebP·GIF 가능, 16:9 권장, 정지 이미지 2MB·움직이는 이미지 8MB 이하 권장). 런처 홈의 큰 배경. `banners`가 있으면 그 앞에 붙는 첫 장으로 본다 (§7.8) |
| `banners` | 이미지 배열 | | 배경 슬라이드(20장까지). 런처는 차례로 넘겨 보여 준다 (§7.8, C-7) |
| `slideSeconds` | 정수 | | 슬라이드 한 장을 보여 주는 시간(3~600초, 기본 8) |
| `channels` | 배열 | ✅ | `{ "id": "stable", "name": "안정", "manifest": 참조, "serverManifest": 참조 }`. 1개 이상, `id`는 서버 안에서 고유. `manifest`는 클라이언트 명세(런처), `serverManifest`(선택)는 서버 명세(서버 엔진이 가져올 때, HOSTING H-005). 네트워크(프록시 + 서버 여럿)는 `serverManifest` 대신 `targets`(§7.7) |
| `defaultChannel` | 문자열 | | 없으면 첫 채널 |

- 롤백은 채널의 `manifest`를 예전 명세로 다시 가리키는 것이다. 런처는 해시가 바뀌면 다시 맞춘다.

### 7.3 참조 객체
명세·아이콘처럼 다른 파일을 가리킬 때 쓴다. 파일 항목에서 `path`·`sync`를 뺀 모양이다.
```json
"manifest": {
  "url": "survival/stable/client-manifest.json",
  "size": 18234,
  "hashes": { "sha256": "…" }
}
```
- `url` 규칙은 §2.8과 같다(상대 주소는 `distribution.json` 위치 기준).
- 해시가 있으므로, `distribution.json`을 믿을 수 있으면 그 아래 명세와 파일도 모두 검증된다. `distribution.json` 자체의 신뢰(서명)는 2단계 이후(§2.3 `signatures`).
- 여러 주소(미러)를 줄 때는 `url`과 함께 `sources: [{ "url": … }]`를 더 쓸 수 있다(HOSTING §3). `url`을 먼저 시도한다.

### 7.4 꾸미기 (`branding`)
관리자가 런처를 자기 서버에 맞게 꾸민다. 모두 선택.

| 필드 | 형식 | 설명 |
| --- | --- | --- |
| `name` | 문자열 | 런처 위쪽에 보일 이름(없으면 배포의 `name`) |
| `logo` | 참조 | 로고 이미지(PNG, 가로형) |
| `background` | 참조 | 서버에 배너가 없을 때 쓸 기본 배경 |
| `accentColor` | 문자열 | 강조색 `#RRGGBB`. 런처는 읽기 쉬운 대비가 안 나오면 무시한다 |

### 7.6 크로스 플레이 (`servers[].bedrock`, C-1)
Velocity + Geyser처럼 Java와 Bedrock이 같은 서버에 들어오는 경우, 서버 항목 하나로 적는다.

```json
{
  "id": "dot-network", "name": "도트 네트워크", "edition": "java",
  "address": { "host": "play.example.com" },
  "bedrock": { "address": { "host": "play.example.com", "port": 19132 }, "versions": { "min": "26.40", "max": "26.66" } },
  "channels": [ … ]
}
```

- 런처는 Java 플레이어에게 `address`를, Bedrock 플레이어에게 `bedrock.address`와 접속 가능한 게임 버전 범위(`versions`, Geyser 지원 범위)를 보여 준다. Bedrock 게임 버전이 범위 밖이면 접속 전에 알린다.
- `versions`의 `min`·`max`는 선택이다. 비교는 점으로 나눈 숫자 단위로 한다(`26.40` < `26.66` < `26.100`).
- Bedrock 쪽 클라이언트 명세가 필요하면(리소스팩 등) 채널에 `bedrockManifest` 참조를 둘 수 있다(MANIFEST_V1 §6.4 형식).

### 7.7 네트워크 대상 (`channels[].targets`, C-6)
런처 목록의 서버 하나가 실제로는 프록시와 백엔드 서버 여러 개로 이루어질 때(Velocity + 로비·생활·야생), 채널에 **대상마다 서버 명세**를 하나씩 적는다.

```json
"channels": [{
  "id": "stable", "manifest": { … },
  "targets": [
    { "id": "proxy", "name": "프록시", "role": "proxy", "serverManifest": { "url": "server-….json", "size": 2048, "hashes": { "sha256": "…" } } },
    { "id": "lobby", "name": "로비", "role": "backend", "serverManifest": { … } }
  ]
}]
```

| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `id` | ✅ | 대상 식별자(채널 안에서 고유). 엔진은 "이 인스턴스 = 이 대상"을 이 값으로 묶는다. 채널이 달라도 같은 서버는 같은 `id`를 쓴다 |
| `name` | | 사람에게 보일 이름 |
| `role` | | `proxy` \| `backend`. 프록시는 채널에 하나까지. 모르는 값이면 그 대상만 처리하지 않는다 |
| `serverManifest` | ✅ | 그 대상의 서버 명세 참조(§7.3) |

- 한 채널에 `serverManifest`와 `targets`를 함께 쓸 수 없다. 단일 서버는 지금처럼 `serverManifest`를 쓴다.
- 런처는 `targets`를 읽지 않는다(클라이언트 명세는 채널에 하나). 필드 추가라 `schemaVersion` 1을 유지한다(§2.3).

### 7.8 꾸미기 이미지 (`icon`·`banner`·`banners`, C-7)
꾸미기 이미지는 두 가지로 적을 수 있다.

```json
"icon": { "url": "objects/ab/ab12….png", "size": 9120, "hashes": { "sha256": "…" } },
"banners": [
  { "url": "objects/cd/cd34…", "size": 182334, "hashes": { "sha256": "…" } },
  { "url": "https://i.imgur.com/AbCdEf1.jpg" }
],
"slideSeconds": 8
```

| 모양 | 뜻 | 읽는 쪽 |
| --- | --- | --- |
| **참조** (`url`·`size`·`hashes`) | 배포 폴더에 함께 올린 이미지. 내용이 고정된다 | 크기·해시를 확인하고 해시로 캐시한다 |
| **링크** (`url`만) | 다른 곳에 올린 이미지(이미지 호스팅 등). 관리자가 그 주소의 이미지를 바꾸면 그대로 바뀐다 | 켤 때·서버 목록을 다시 받을 때 다시 받고, 실패하면 마지막으로 받은 것을 쓴다. 한도 8MiB |

- 주소 규칙은 §2.8과 같다(https 또는 상대 주소, `..` 금지). 링크 이미지는 해시가 없으므로 **꾸미기에만** 쓴다(명세 파일·게임 파일에는 쓸 수 없다).
- 이미지는 꾸미기라서 받지 못해도 서버 목록은 그대로 쓴다(기본 그라데이션).
- 링크 이미지를 받을 때 플레이어의 IP가 그 호스트에 전달된다. 관리자는 믿을 수 있는 호스트를 쓴다.
- `size`와 `hashes`는 함께 쓰거나 함께 뺀다.
- **형식**: PNG·JPEG·WebP·GIF. WebP와 GIF는 **움직이는 이미지**여도 된다(E-017). 동영상(MP4·WebM 등)은 넣지 않는다 — 만드는 쪽이 움직이는 WebP로 바꿔 넣는다. 움직이는 배경은 1280×720·30fps·8MB 이하를 권장한다.
- 읽는 쪽은 움직이는 이미지를 재생하되, 화면에 보이지 않을 때·게임이 실행 중일 때·"움직임 줄이기"가 켜졌을 때는 첫 프레임만 보여 줘도 된다(MAY). 움직이는 이미지를 재생할 수 없는 읽는 쪽은 첫 프레임을 쓴다.

### 7.5 공지 (`notices.json`, `format: "dot.notices"`)
관리자가 GitHub 저장소나 아무 웹 호스트에 **마크다운 또는 HTML 문서**로 공지를 쓰고, 목록 파일 하나로 묶는다. 런처는 메인 화면 오른쪽에 최신순 카드(썸네일·제목)로 보여 주고, 누르면 카드가 펼쳐져 본문을 보여 준다.

- 공지는 자주 바뀌므로 **해시로 고정하지 않는다**. `distribution.json`에는 `{ "url": … }`만 적는다(참조 객체가 아님). 런처는 켤 때·서버를 바꿀 때 다시 받고, 실패하면 마지막으로 받은 목록을 쓴다.
- 주소 규칙은 §2.8과 같다(https 또는 상대 주소, `..` 금지). 상대 주소는 `notices.json` 위치 기준이다.

```json
{
  "format": "dot.notices",
  "schemaVersion": 1,
  "items": [
    {
      "id": "2026-11-28-update",
      "title": "1.4.0 업데이트 안내",
      "publishedAt": "2026-11-28T12:00:00+09:00",
      "summary": "새 모드 3개와 쉐이더 선택 설치",
      "image": "images/2026-11-28-update.jpg",
      "body": "2026-11-28-update.md",
      "pinned": false
    }
  ]
}
```

| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `id` | ✅ | 목록 안에서 고유한 문자열 |
| `title` | ✅ | 카드에 보일 제목(1~100자) |
| `body` | ✅ | 본문 주소. `.md`면 마크다운, `.html`·`.htm`이면 HTML(아니면 `type`으로 지정) |
| `type` | | `markdown` \| `html`. 모르는 값이면 그 공지만 건너뛴다 |
| `publishedAt` | | `YYYY-MM-DD` 또는 RFC 3339. 최신순 정렬에 쓴다 |
| `summary` | | 카드에 보일 한 줄 요약 |
| `image` | | 카드 썸네일 주소(C-8). 16:9 권장. 꾸미기라 해시로 고정하지 않고, 없거나 못 받으면 런처가 기본 모양을 쓴다 |
| `pinned` | | `true`면 맨 앞에 고정 |

- 잘못된 항목은 목록 전체를 버리지 않고 **그 항목만 건너뛴다**(공지는 꾸미기 정보).
- 런처가 보여 주는 개수는 최근 50개까지.
- 본문 렌더링(런처): 제목 1~3단계, 문단, **굵게**·*기울임*·`코드`, 링크, 목록, 인용, 코드 블록, 구분선, 이미지, **유튜브**(링크만 있는 문단·`<iframe>`의 유튜브 주소 → 썸네일, 누르면 브라우저에서 재생). HTML은 이 범위로 줄여 읽고 `script`·`style`·이벤트 속성은 버린다. 링크는 https만, 사용자가 누를 때만 브라우저로 연다.
- 크기 한도(런처): 목록 1MiB, 본문 1MiB, 공지 이미지·썸네일 하나 8MiB.

## 8. 예시

[`examples/v1/`](../../examples/v1/)에 있다. 해시는 형식만 맞춘 가짜 값이다.
- `bedrock-server-manifest.json` — 팩 두 개를 넣는 Bedrock 서버
- `java-server-manifest.json` — Fabric 서버 모드
- `java-client-manifest.json` — 필수 모드, 처음만 놓는 설정, 선택 쉐이더
- `distribution.json` — 서버 하나, 채널 두 개, 배너·꾸미기
- `network-distribution.json` — 프록시 + 백엔드 세 개를 채널 `targets`로 적은 네트워크(§7.7)
- `bedrock-client-manifest.json` — Bedrock 클라이언트용 고해상도 리소스팩
- `paper-server-manifest.json`·`velocity-server-manifest.json` — Paper 생활 서버 플러그인, Velocity 프록시(Geyser·Floodgate)
- `notices.json` — 공지 목록 (본문 마크다운·HTML 예시는 `notices/`)
- `invalid/` — 반드시 거부돼야 하는 예 (검사기 시험용)

검사: `python -I scripts/check_manifests.py` (Python 3.10+, `jsonschema` 4.18+). JSON 스키마로 못 잡는 규칙(대소문자 중복, 예약 이름, 예약·보호 경로, 참조)까지 검사한다. `dot-manifest` 크레이트가 생기면 같은 예시로 시험하고 이 스크립트는 걸음마용으로 남긴다.

## 9. v1에 넣지 않은 것

| 항목 | 이유 / 언제 |
| --- | --- |
| `dot-project.json` | Publisher만 쓰고 Publisher만 읽는 원본이라 공개 계약일 필요가 없다. Publisher 기술 스택을 정할 때 Publisher 저장소에서 정한다(E-007). 아래 §9.1 메모 참고 |
| 명세 서명 | 2단계 이후 (`signatures` 예약) |
| 증분·조각 전송 | `dot-transfer`를 만들 때 |
| 서버 설정(`server.properties`) 배포 | 엔진이 관리하는 값(포트·공개)과 충돌한다. 필요하면 허용할 키 목록을 정해 따로 더한다 |
| 실행 인자(JVM 메모리 등) | 런처 기능을 정할 때 |
| Bedrock 비공식 모드·쉐이더 | 런처 실험 기능(D-L2). `bedrock.experimental` 예약 |

### 9.1 Publisher 메모 — Modrinth `environment`를 두 명세로 나누기
Modrinth API v2의 Version 객체는 `environment`(필수 문자열)를 가진다. Project의 `client_side`·`server_side`는 "Deprecated - use `environment` instead"로 표시돼 있다(2026-11-28 확인). 아래 표는 값 이름으로 짐작한 기본 분류이고, 각 값의 정확한 뜻(Modrinth 블로그)은 Publisher를 구현할 때 확인한다.

| `environment` | 서버 명세 | 클라이언트 명세 |
| --- | --- | --- |
| `client_and_server`, `client_or_server_prefers_both` | 넣음 | 넣음 |
| `client_only` | — | 넣음 |
| `client_only_server_optional` | 관리자 선택 | 넣음 |
| `server_only`, `dedicated_server_only` | 넣음 | — |
| `server_only_client_optional` | 넣음 | 선택 묶음 |
| `client_or_server` | 관리자에게 묻기 | 관리자에게 묻기 |
| `singleplayer_only` | — | 경고 후 관리자 선택 |
| `unknown` | 관리자에게 묻기 | 관리자에게 묻기 |

관리자의 명시 설정이 늘 우선한다(ECOSYSTEM §5의 판단 순서). `.mrpack`의 `env`(`required`·`optional`·`unsupported`)는 옛 어휘라 가져올 때만 변환한다.

## 10. 출처 (2026-11-28 확인)
- Modrinth, "Modrinth Modpack Format (.mrpack)" — https://support.modrinth.com/en/articles/8802351-modrinth-modpack-format-mrpack (경로 규칙, `hashes`의 sha1·sha512 필수, `env`, `downloads` HTTPS·도메인 허용 목록, overrides)
- Modrinth API v2 — https://docs.modrinth.com/api/operations/getversion/ , https://docs.modrinth.com/api/operations/getproject/ (`environment` 값 10종, `files[].hashes`, `client_side`·`server_side` 폐기 예정)
- Microsoft Learn, "pack manifest" — https://learn.microsoft.com/en-us/minecraft/creator/reference/content/addonsreference/packmanifest (`header.uuid`, `header.version` 배열 또는 SemVer 문자열, `format_version` 3은 미리보기이며 문자열 버전 필수)
- Microsoft Learn, "Bedrock Dedicated Server 시작하기" — https://learn.microsoft.com/en-us/minecraft/creator/documents/bedrockserver/getting-started (맨 위 `behavior_packs/`·`resource_packs/`는 모든 월드, 월드 폴더 안의 팩은 그 월드만)
- Microsoft Learn, "server.properties" — https://learn.microsoft.com/en-us/minecraft/creator/documents/bedrockserver/server-properties (`texturepack-required`, 기본 false)

## 11. 변경 기록
| 날짜 | 변경 |
| --- | --- |
| 2026-11-28 | 초안 작성: 공통 규칙, 파일 항목, 적용 절차, 세 파일 형식, JSON 스키마·예시·검사기 |
| 2026-11-28 | C-1 크로스 플레이 `servers[].bedrock`(§7.6), C-2 서버 프로그램 `software`(§5.4), C-3 비밀 파일 금지(§5.3·§5.5) |
| 2026-11-28 | 공지 `notices.json`(§7.5)과 배포·서버의 `notices` 위치 추가 |
| 2026-11-29 | C-7 꾸미기 이미지: `icon`·`banner`가 해시 없는 링크도 받음, 배경 슬라이드 `banners`·`slideSeconds` (§7.8) |
| 2026-11-30 | C-5 게임 옵션 `options`(§6.6) — 런처가 `options.txt`에 키 단위로 합침 (E-019) |
| 2026-11-30 | C-4 인게임 서버 목록 `serverList`(§6.5) — 런처가 `servers.dat`에 합침 (E-018) |
| 2026-11-30 | E-016 런처는 고른 배포의 호스트를 따로 묻지 않아도 됨(§2.8). E-017 꾸미기 이미지에 GIF·움직이는 WebP(§7.8), 변경 표시에 `meta` 사용(§3.4) |
| 2026-11-29 | C-8 공지 썸네일 `items[].image` (§7.5) |
| 2026-11-29 | C-6 네트워크 대상 `channels[].targets`(§7.7) — Publisher P0 |
| 2026-11-28 | 보강: 파일 `meta`(§3.4), Bedrock 클라이언트 명세(§6.4), 서버 `banner`·채널 `serverManifest`·참조 미러 `sources`(§7.2·7.3), `branding`(§7.4), 호스팅 문서 [`HOSTING.md`](HOSTING.md) |
