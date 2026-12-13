# Port contract

Upstream is pinned in README and CI. Java is permitted only for offline fixture generation and oracle comparison; native runtime must not require it. The upstream dictionary currently uses four Morfologik CFSA2 automata, not the Fory format mentioned in ARCHITECTURE.md.

## Milestones
- Foundation: sound inventory, dictionary export, Java oracle, strict portable dictionary loader.
- Word initialization: port WordInitialConverter, IPAReader, morphological boundaries, exceptions.
- Rule engine: preserve TSV order, right-to-left traversal, exact match semantics and all eight rule families. Include convergence semantics from Java.
- Output: port ToStringIPA and ToStringSkolny (both used by convergence), preserve syllable stress and combining marks.
- Parity: compare exact codepoints against oracle.tsv; no exclusions beyond the pinned upstream skip list. Add sentence and punctuation cases. Report counts and mismatches. Do not claim parity until this test passes.
- Performance: replace initial BTreeMap with compact FST only after semantic equivalence; measure RSS, cold start and throughput.
- Bindings: CLI, Python and WASM after parity. Stress prediction and normalization remain separate.

The oracle is behavioral ground truth, not a claim that Java is linguistically perfect. The upstream corpus uses legacy comparison relaxations; the Rust parity check must compare modern IPA output directly. Dictionary export preserves upstream stressed keys and empty values. It is not a stress lexicon.
