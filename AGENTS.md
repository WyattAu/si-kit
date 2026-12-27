# AGENTS.md

Typed SI quantities: `Bytes`, `Seconds`, `Milliseconds`, `Pages` —
zero-cost newtypes where unit mixing is a compile error. Created
2026-12-27 from the fundamentals census: byte limits and time budgets
mixed in the same files of five estate repos (ironclaw 20 files,
impeccable 5, ferro 2, ai-memory 1, pdfcraft 1). L0 with one estate
dep (`units-kit` 0.2 for the scales), `no_std`, no unsafe, tier-A
lints.

## The contract

- One concern: **dimension separation** (pattern P12, minimal form).
  Quantities of different dimensions have no cross-type operators —
  `bytes + seconds` does not compile because no such `impl` exists.
  Do not add `From`/`Into` conversions between dimensions without a
  survey note stating the physical conversion factor and its consumer.
- Construction cites the scale home: `Bytes::mib(n)`, `Seconds::days(n)`
  call `units-kit` constants. Never construct from a magic literal
  when a scale constructor exists.
- Arithmetic within a type is **checked** (`checked_add/sub/mul` →
  `Option`): overflow is `None`, never a wrap, never a panic. Do not
  add panicking or saturating operators without a survey note.
- Refused by design: float quantities (measurements carry uncertainty
  — a future concern with a named consumer, skygauge), full
  dimensional algebra (derived units, conversion factors, generic
  `Quantity<L, M, T>` — the minimal form covers today's census),
  temperature/mass/length (zero estate usage), `Display` formatting.
- Do not add dependencies beyond `units-kit`. This crate is a leaf.
- CI pins rust-kit@`d4917eaa` (kit-v1, tier b).
