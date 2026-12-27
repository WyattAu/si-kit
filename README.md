# si-kit

Typed SI quantities: `Bytes`, `Seconds`, `Milliseconds`, `Pages` —
zero-cost newtypes where unit mixing is a compile error, not a
runtime incident.

Created from the 2026-12-27 fundamentals census: raw `u64` byte limits
and time budgets mix in the same files of five estate repos (ironclaw
20 files, impeccable 5, ferro 2, ai-memory 1, pdfcraft 1) — the
meaning of the integer lives only in a variable name, and
`max_memory_bytes` vs `timeout_secs` transposition bugs are caught by
review. This kit makes them caught by the compiler (pattern P12,
minimal form).

## Claims (stated honestly)

- Zero-cost: each type wraps one integer; construction is `const fn`;
  no runtime checks beyond the `checked_*` arithmetic you call.
- Construction cites the scale home: `Bytes::mib(100)` is
  `100 * units::limits::MIB` — one source for the scales
  (`units-kit`), one source for the types (here).
- Arithmetic within a type is checked (`Option` on overflow, never a
  wrap, never a panic); **no cross-dimension operators exist** — the
  refusal is structural (absence of `impl`s), which a compiler
  enforces better than any convention.
- `no_std`, no unsafe; one estate dep (`units-kit = "0.2"`).
- Refused by design: float/uncertainty quantities (named future
  consumer: skygauge), full dimensional algebra, other dimensions
  (zero estate usage), formatting.

## Usage

```rust
use si::{Bytes, Seconds};

let max_wasm = Bytes::mib(100);
let ttl = Seconds::days(30);
// ttl + max_wasm  →  compile error: no such impl (the feature)
let budget = max_wasm.checked_add(Bytes::mib(50)); // Some(Bytes(150 MiB))
```
