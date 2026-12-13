# BelG2P-RS

**A lightweight, native Rust grapheme-to-phoneme (G2P) engine for the Belarusian language.**

BelG2P-RS converts normalized Belarusian text with marked lexical stress into International Phonetic Alphabet (IPA) transcription. It is a Rust port of [Belarus/BelG2P](https://github.com/Belarus/BelG2P), preserving the original phonological rules, dictionary exceptions and inter-word phonetic transformations.

The runtime requires neither Java nor a neural model. It is suitable for CPU-only text-to-speech preprocessing, linguistic applications and batch phonemization.

## Highlights

| Metric | Verified result |
| --- | ---: |
| Exact IPA agreement with upstream Java | **17,222 / 17,222 (100%)** |
| Dictionary records | 1,982,045 |
| Compact FST dictionary | 3.12 MiB |
| Throughput | 14,011 text samples/s |
| Peak resident memory | 24.7 MiB |
| Speed relative to Java | 2.65× |

Results are from the [validated benchmark and regression run](https://github.com/idegterov/belg2p-rs/actions/runs/49054358153), using upstream revision [`8196723`](https://github.com/Belarus/BelG2P/commit/8196723472900fafce8fe44f630e3298eddc0d8b). Agreement measures fidelity to that implementation on the tested corpus, not independent linguistic accuracy on arbitrary text.

## Features

- Native Rust library and command-line executable.
- Belarusian IPA transcription with syllabic stress markers, palatalization, affricates and consonant length.
- All eight upstream phonetic process families: jot insertion, softness assimilation, consonant simplification, consonant assimilation, voicing/devoicing, sibilant transformations, reduced vowels and positional changes.
- Morphological boundaries, dictionary-specific pronunciations and phonetic exceptions.
- Context across adjacent words, with punctuation separating phonetic groups.
- Compact finite-state transducer (FST) dictionary; portable TSV input remains supported.
- Streaming line-by-line input for batch processing.

## Quick start

Download the validated Linux x86-64 executable and dictionary from the [build artifacts](https://github.com/idegterov/belg2p-rs/actions/runs/49054358153/artifacts/16650494298) (GitHub repository access is required).

Extract the archive, then run:

```bash
chmod +x belg2p-rs-linux-x64
./belg2p-rs-linux-x64 dictionary.fst 'кі.'
# kʲi.
```

For stressed Belarusian text:

```bash
./belg2p-rs-linux-x64 dictionary.fst 'Ужо́ ўве́чары ў ле́се пачу́ўся ці́хі шо́лах.'
```

For batch conversion, pass one input text per line. The executable emits one IPA result per line:

```bash
./belg2p-rs-linux-x64 dictionary.fst < input.txt > output.txt
```

The dictionary is generated separately and is not embedded in the executable.

## Build from source

Requirements: a current stable Rust toolchain, Cargo and a native linker.

```bash
git clone https://github.com/idegterov/belg2p-rs.git
cd belg2p-rs
cargo build --release
cargo test --all-targets
```

Run the resulting executable with the generated dictionary:

```bash
./target/release/belg2p-rs /path/to/dictionary.fst 'Добры дзе́нь!'
```

### Rust library

```toml
[dependencies]
belg2p-rs = { git = "https://github.com/idegterov/belg2p-rs.git" }
```

The package is named `belg2p-rs`; the library crate is named `belg2p`.

```rust
use belg2p::{dictionary::Dictionary, engine::Engine};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dictionary = Dictionary::from_path("dictionary.fst")?;
    let engine = Engine::new(dictionary)?;

    let ipa = engine.text("кі.")?;
    assert_eq!(ipa, "kʲi.");
    println!("{ipa}");

    Ok(())
}
```

Load the dictionary and construct the engine once, then reuse it for subsequent conversions.

## Dictionary

The upstream dictionary contains four categories:

| Category | Records |
| --- | ---: |
| Prefixes and morphological boundaries | 1,861,569 |
| Phonetic changes | 6,333 |
| Explicit pronunciation exceptions | 13 |
| Forms associated with the `-ка` category | 114,130 |
| **Total** | **1,982,045** |

The compact dictionary uses four FST maps and a shared UTF-8 value pool. Stressed keys remain distinct, including homographs with different lexical stress.

| Storage format | Size |
| --- | ---: |
| Portable TSV | 72.95 MiB |
| Native FST | 3.12 MiB |

The FST is 23.4× smaller than the intermediate TSV. The engine automatically recognizes either format.

To build a compact dictionary from an exported TSV:

```bash
./target/release/belg2p-rs --pack dictionary.tsv dictionary.fst
```

### Regenerate the upstream dictionary and reference corpus

This optional offline development step requires Git, JDK 21 and Maven. They are **not** runtime dependencies.

```bash
git clone https://github.com/Belarus/BelG2P.git upstream
git -C upstream checkout --detach 8196723472900fafce8fe44f630e3298eddc0d8b

mvn -B -f upstream/pom.xml test dependency:build-classpath \
  -Dmdep.outputFile=target/deps.txt

java --class-path "upstream/target/classes:$(cat upstream/target/deps.txt)" \
  tools/UpstreamExport.java upstream generated

cargo run --release -- --pack generated/dictionary.tsv generated/dictionary.fst
```

## Validation

The port is verified by exact Unicode IPA comparison with the pinned Java implementation:

| Validation corpus | Matched | Mismatches |
| --- | ---: | ---: |
| Upstream regression examples | 10,323 / 10,323 | 0 |
| Text and punctuation examples | 6,899 / 6,899 | 0 |
| **Total** | **17,222 / 17,222** | **0** |

Both TSV and FST backends pass the same corpus. All 1,982,045 exported dictionary records are also checked for exact lookup equivalence.

The text corpus includes upstream text tests, hand-written examples, and deterministic combinations of regression inputs to exercise inter-word phonetics and punctuation.

To repeat full validation after generating the fixtures:

```bash
BELG2P_DICTIONARY=generated/dictionary.tsv \
BELG2P_PACKED=generated/dictionary.fst \
cargo test --release --test exported_dictionary -- --ignored --nocapture

BELG2P_DICTIONARY=generated/dictionary.fst \
BELG2P_ORACLE=generated/oracle.tsv \
BELG2P_SENTENCES=generated/sentences.tsv \
cargo test --release --test parity -- --ignored --nocapture
```

## Performance

Median of three cold-process runs on the same Linux x86-64 CPU environment, converting 6,899 identical text samples. Timings include process startup, dictionary loading, phonemization and output. All outputs were checked for exact equality. Rust was built in release mode; Java used its default runtime settings.

| Implementation | Elapsed | Samples/s | Peak RSS |
| --- | ---: | ---: | ---: |
| Upstream Java | 1.307 s | 5,278 | 399.3 MiB |
| Rust + TSV | 2.311 s | 2,986 | 293.5 MiB |
| **Rust + FST** | **0.492 s** | **14,011** | **24.7 MiB** |

Compared with Java, the compact Rust engine achieved 2.65× higher throughput and 93.8% lower peak RSS in this benchmark. These are workload-specific measurements, not guaranteed performance on every system.

Raw measurements are available in `benchmark.json` in the [validation artifacts](https://github.com/idegterov/belg2p-rs/actions/runs/49054358153/artifacts/16650494298).

## Architecture

```text
Normalized Belarusian text with lexical stress
                    |
          Text / word segmentation
                    |
      Dictionary and morphological lookup
                    |
       Grapheme and sound initialization
                    |
      Eight ordered phonological processes
               (until stable)
                    |
       IPA output with syllabic stress
```

The principal modules are:

| Module | Responsibility |
| --- | --- |
| `engine` | Text and word-group conversion, convergence |
| `dictionary` | TSV and compact FST lookup |
| `word` | Initial grapheme conversion and morphological context |
| `phoneme` | Internal phonetic representation |
| `rules` | Phonological rule tables and transformations |
| `ipa` | IPA parsing and formatting, stress placement |

## Scope and limitations

BelG2P-RS is a G2P engine, not a complete Belarusian text-normalization or speech-synthesis system.

- Input must already be normalized, with lexical stress marked using combining acute accent (U+0301) where needed. Use the Belarusian modifier-letter apostrophe (U+02BC) in words.
- Automatic lexical stress prediction and contextual homograph disambiguation are not implemented. Given differently stressed inputs, the engine preserves the distinction.
- Numbers, abbreviations and foreign text are not expanded into spoken Belarusian.
- Python bindings, WASM and model-specific TTS integration are not yet implemented.
- Current compatibility is verified against the pinned upstream corpus; it does not establish correctness for all possible text.

## Experimental VoXtream3-compatible output

The optional projection keeps the native Belarusian phonological rules and lexical
stress, but emits explicit phone boundaries for VoXtream3 (pipe between phones,
space between phonetic word groups). Native IPA remains the default.

```bash
./target/release/belg2p-rs --voxtream3 dictionary.fst 'ручніко́м'
./target/release/belg2p-rs --voxtream3 dictionary.fst < stressed.txt > phones.txt
```

Rust API: `Engine::text_voxtream3(&str)` and `Engine::words_voxtream3(&[&str])`.
Pass individual pipe-separated phones to the official `PhonemeVocab.row`
rather than passing the entire transcription as a single phoneme or re-running eSpeak.

The compatibility projection attaches primary stress directly to its vowel,
keeps consonant length, normalizes affricates, removes detailed dental/retraction
marks, and projects `ʋ/β̞ → v`, `ɫ → l`, `ɱ → m`. The voiced retroflex
affricate `d͡ʐ` is approximated by the existing root `dʒ`, since both the
native root and eSpeak's `ɖʐ` are absent from the published v3 vocabulary.
These are intentionally lossy compatibility decisions, not changes to native IPA.
Reduced vowels remain distinct.

This mode expects normalized text with lexical stress already marked. It is not
a stress predictor, full text normalizer, or a complete VoXtream3 training
frontend: sentence-level word alignment, punctuation handling in the model and
acoustic quality need separate validation. The paired CPU audit compares the
same 100,000 stressed dictionary word forms as the original baseline.

## License and attribution

The Rust port is licensed under LGPL-3.0-only; see [LICENSE.md](LICENSE.md). It derives from [Belarus/BelG2P](https://github.com/Belarus/BelG2P) and retains its phonetic rules and resources. Credit belongs to the original project and its contributors. The generated dictionary derives from upstream GrammarDB resources; review applicable data redistribution terms separately before distributing dictionary artifacts.

