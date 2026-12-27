//! Typed SI quantities: `Bytes`, `Seconds`, `Milliseconds`, `Pages` —
//! zero-cost newtypes where unit mixing is a **compile error**, not a
//! runtime incident.
//!
//! The 2026-12-27 census found byte limits and time budgets mixed in
//! the same files of five estate repos (ironclaw 20 files, impeccable
//! 5, ferro 2, ai-memory 1, pdfcraft 1): raw `u64`s whose meaning
//! lives only in a variable name. Each type here wraps that integer,
//! construction comes from [`units-kit`] constants (one home for the
//! scales), arithmetic within a type is checked (`checked_*` returning
//! `Option` — no panics), and **no cross-type operators exist**: the
//! compiler refuses `bytes + seconds` because there is no such `impl`,
//! which is the minimal form of pattern P12 (dimensional algebra) —
//! the full algebra (derived units, conversion factors) stays refused
//! until a consumer needs it.
//!
//! # Claims (stated honestly)
//!
//! Zero-cost: `Bytes` is a `u64` wrapper (`#[repr(transparent)]`-grade
//! — same size, same alignment, no runtime checks beyond the explicit
//! `checked_*` arithmetic you call). Construction from constants is
//! `const fn`. This crate does **not** cover float quantities
//! (measurements carry uncertainty — a future concern with a named
//! consumer, skygauge), temperature/mass/length (zero estate usage),
//! or `Display` formatting (a formatter concern).

#![no_std]
#![forbid(unsafe_code)]

// units-kit's lib target is named `units` (crates.io package `units-kit`),
// so `units::limits::*` / `units::time::*` resolve directly — no alias.

macro_rules! quantity {
    ($(#[$doc:meta])* $name:ident, $inner:ty) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name($inner);

        impl $name {
            /// A quantity from a raw count of this unit. Prefer the
            /// `of_const` constructors (they cite the units-kit scale).
            #[must_use]
            pub const fn new(raw: $inner) -> Self {
                Self(raw)
            }

            /// The raw count.
            #[must_use]
            pub const fn get(self) -> $inner {
                self.0
            }

            /// Checked addition: `None` on overflow.
            #[must_use]
            pub const fn checked_add(self, rhs: Self) -> Option<Self> {
                match self.0.checked_add(rhs.0) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            /// Checked subtraction: `None` on underflow.
            #[must_use]
            pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
                match self.0.checked_sub(rhs.0) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            /// Checked scaling by a raw multiplier: `None` on overflow.
            #[must_use]
            pub const fn checked_mul(self, k: $inner) -> Option<Self> {
                match self.0.checked_mul(k) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }
        }
    };
}

quantity!(
    /// A count of bytes (memory sizes, payload limits, transfer volumes).
    ///
    /// Arithmetic within `Bytes` is checked; mixing with `Seconds` or
    /// `Pages` does not compile — that refusal is the feature.
    Bytes,
    u64
);
quantity!(
    /// A count of seconds (timeouts, TTLs, retention windows).
    Seconds,
    u64
);
quantity!(
    /// A count of milliseconds (latency budgets, polling intervals).
    Milliseconds,
    u64
);
quantity!(
    /// A count of pages or discrete items (rate limits, batch sizes).
    Pages,
    usize
);

impl Bytes {
    /// `n` kibibytes, citing `units::bytes::KIB`.
    #[must_use]
    pub const fn kib(n: u64) -> Self {
        Self(n * units::bytes::KIB)
    }

    /// `n` mebibytes, citing `units::bytes::MIB`.
    #[must_use]
    pub const fn mib(n: u64) -> Self {
        Self(n * units::bytes::MIB)
    }

    /// `n` gibibytes, citing `units::bytes::GIB`.
    #[must_use]
    pub const fn gib(n: u64) -> Self {
        Self(n * units::bytes::GIB)
    }
}

impl Seconds {
    /// `n` days, citing `units::time::SECS_PER_DAY`.
    #[must_use]
    pub const fn days(n: u64) -> Self {
        Self(n * units::time::SECS_PER_DAY)
    }

    /// `n` hours, citing `units::time::SECS_PER_HOUR`.
    #[must_use]
    pub const fn hours(n: u64) -> Self {
        Self(n * units::time::SECS_PER_HOUR)
    }

    /// `n` minutes, citing `units::time::SECS_PER_MINUTE`.
    #[must_use]
    pub const fn minutes(n: u64) -> Self {
        Self(n * units::time::SECS_PER_MINUTE)
    }
}

impl Milliseconds {
    /// `n` seconds as milliseconds, citing `units::time::MILLIS_PER_SECOND`.
    #[must_use]
    pub const fn seconds(n: u64) -> Self {
        Self(n * units::time::MILLIS_PER_SECOND)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Construction cites the one home for scales (units-kit).
    #[test]
    fn construction_uses_units_kit_scales() {
        assert_eq!(Bytes::mib(100).get(), 100 * units::bytes::MIB);
        assert_eq!(Seconds::days(30).get(), 30 * units::time::SECS_PER_DAY);
        assert_eq!(Milliseconds::seconds(5).get(), 5_000);
        assert_eq!(Bytes::kib(2).get(), 2_048);
    }

    /// Within-type arithmetic is checked: overflow is `None`, never a
    /// wrap and never a panic.
    #[test]
    fn arithmetic_is_checked() {
        let big = Bytes::gib(16);
        assert_eq!(big.checked_add(Bytes::gib(4)), Some(Bytes::gib(20)));
        assert_eq!(Bytes::new(u64::MAX).checked_add(Bytes::new(1)), None);
        assert_eq!(
            Seconds::new(10).checked_mul(1_000_000_000),
            Some(Seconds::new(10_000_000_000))
        );
        assert_eq!(Seconds::new(u64::MAX).checked_mul(2), None);
        assert_eq!(
            Bytes::mib(4).checked_sub(Bytes::mib(4)),
            Some(Bytes::new(0))
        );
        assert_eq!(Bytes::mib(1).checked_sub(Bytes::mib(2)), None);
    }

    /// Same raw value, different dimensions: distinct types, no
    /// cross-type operators (the compile-time refusal is structural —
    /// this test only asserts the values stay independent).
    #[test]
    fn dimensions_are_independent() {
        let b = Bytes::new(86_400);
        let s = Seconds::new(86_400);
        // Equal raw counts never unify the types; each keeps its own
        // arithmetic.
        assert_eq!(b.get(), s.get());
        assert_eq!(b.checked_add(Bytes::new(1)), Some(Bytes::new(86_401)));
        assert_eq!(s.checked_add(Seconds::new(1)), Some(Seconds::new(86_401)));
    }
}
