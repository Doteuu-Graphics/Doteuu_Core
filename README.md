# Doteuu Core

**dot.** 생태계(Dot Server Engine · Dot Publisher · Dot Launcher)가 공유하는 계약과 공통 코드.

- [`docs/ECOSYSTEM.md`](docs/ECOSYSTEM.md) — 세 제품의 원칙, 책임, 연동 계약(단일 기준)
- `crates/` — 공통 크레이트 (예정: `dot-manifest`, `dot-storage`, `dot-crypto`, `dot-minecraft`)
- [`docs/specs/MANIFEST_V1.md`](docs/specs/MANIFEST_V1.md) — 배포 명세 v1 초안 (`server-manifest`·`client-manifest`·`distribution`)
- [`docs/specs/HOSTING.md`](docs/specs/HOSTING.md) — 배포 폴더 구조와 호스팅 방식(웹 폴더·GitHub·공유 링크)
- [`schemas/v1/`](schemas/v1/) — 배포 명세 JSON 스키마 (Draft 2020-12), [`examples/v1/`](examples/v1/) — 예시와 반드시 거부돼야 하는 예
- `scripts/check_manifests.py` — 예시 검사: `python -I scripts/check_manifests.py` (`jsonschema` 4.18+)

## 라이선스

[MIT](LICENSE). 명세·스키마·예시·공통 코드는 다른 런처나 서버 도구도 자유롭게 따르고 쓸 수 있다.
"dot.", "Dot. Core", "Doteuu" 이름과 로고의 사용권은 포함하지 않는다.

Designed and developed by Doteuu. Not an official Minecraft product. Not affiliated with Mojang or Microsoft.
