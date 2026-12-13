"""Cold end-to-end single-process benchmark; exact output equality is mandatory."""
import hashlib
import json
import os
import pathlib
import sys
import time

root = pathlib.Path("generated")
rows = root.joinpath("sentences.tsv").read_text(encoding="utf-8").splitlines()
inputs = [row.split("\t", 1)[0] for row in rows]
expected = [row.split("\t", 1)[1] for row in rows]
root.joinpath("benchmark-input.txt").write_text("\n".join(inputs) + "\n", encoding="utf-8")
expected_bytes = ("\n".join(expected) + "\n").encode()
results = {}
for name, cmd in (
    ("java", ["java", "-cp", sys.argv[1], "JavaTextCli"]),
    ("rust_tsv", ["target/release/belg2p-rs", "generated/dictionary.tsv"]),
    ("rust_fst", ["target/release/belg2p-rs", "generated/dictionary.fst"]),
):
    samples = []
    for trial in range(3):
        with open(root / "benchmark-input.txt", "rb") as source, open(root / f"{name}-output.txt", "wb") as target:
            start = time.perf_counter()
            pid = os.posix_spawnp(cmd[0], cmd, os.environ, file_actions=[
                (os.POSIX_SPAWN_DUP2, source.fileno(), 0),
                (os.POSIX_SPAWN_DUP2, target.fileno(), 1),
            ])
            _, status, usage = os.wait4(pid, 0)
            elapsed = time.perf_counter() - start
        if status != 0:
            raise RuntimeError(f"{name} exited with status {status}")
        actual = (root / f"{name}-output.txt").read_bytes()
        if actual != expected_bytes:
            raise RuntimeError(f"{name} benchmark output differs from oracle")
        samples.append({"seconds": elapsed, "peak_rss_mib": usage.ru_maxrss / 1024,
                        "sentences_per_second": len(inputs) / elapsed})
    results[name] = samples
report = {"scope": "cold process incl. dictionary startup and output, same Modal sandbox, release Rust, Java defaults",
          "sentences": len(inputs), "dictionary_bytes": {ext: (root / f"dictionary.{ext}").stat().st_size for ext in ("tsv", "fst")}, "sha256": hashlib.sha256(expected_bytes).hexdigest(),
          "results": results}
(root / "benchmark.json").write_text(json.dumps(report, indent=2))
print(json.dumps(report, indent=2))
