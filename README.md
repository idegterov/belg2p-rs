# BelG2P-RS

Native Rust port of [Belarus/BelG2P](https://github.com/Belarus/BelG2P), pinned to upstream commit `8196723472900fafce8fe44f630e3298eddc0d8b` (2026-12-09).

**Status: development; not yet a replacement for Java BelG2P.**

Goal: preserve the upstream Belarusian grapheme-to-phoneme rules, dictionary semantics, cross-word transformations and IPA stress formatting. Input must already be normalized and stressed. Normalization and contextual stress/homograph resolution are separate projects.

Acceptance: exact Unicode IPA parity against the pinned Java implementation on upstream regression data and sentence fixtures; no silent fallback. Runtime must not require Java. CI must report mismatches rather than hide them.

Upstream BelG2P is LGPL-3.0; this derivative will retain the upstream license and attribution. Verify GrammarDB resource licensing independently before redistribution.
