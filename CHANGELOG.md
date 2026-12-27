# Changelog

All notable changes to si-kit. Format: Keep a Changelog; versioning: semver.

## [0.1.0] - 2026-12-27

### Added

- `Bytes`, `Seconds`, `Milliseconds`, `Pages` — checked-arithmetic
  newtypes (`checked_add/sub/mul` → `Option`), `const fn`
  construction, no cross-dimension operators (unit mixing is a
  compile error by construction — P12 minimal form).
- Scale constructors citing `units-kit` 0.2 constants:
  `Bytes::kib/mib/gib`, `Seconds::days/hours/minutes`,
  `Milliseconds::seconds`.
- Survey note (2026-12-27, fundamentals census): byte+time mixed
  sites in five repos (ironclaw 20 files, impeccable 5, ferro 2,
  ai-memory 1, pdfcraft 1) — the P12 extraction gate is met.
- Refused: float/uncertainty quantities (consumer pending: skygauge),
  full dimensional algebra, other dimensions, formatting.
