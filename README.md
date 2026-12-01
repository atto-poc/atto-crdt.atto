# Replicated grow-only counter

A state-based G-counter stores one total per replica. Merging an observed total takes the maximum for that component. Each writer owns one component, and the counter value is the sum of those components.

Two replicas increment offline, then receive reordered and duplicate snapshots. The fixture checks component-by-component convergence and rejects unknown replica IDs and negative counts.

## Run the proof of concept

From the repository root, use the Java backend launcher to check and run the
entry point declared in [.atto.pkg.toml](.atto.pkg.toml). The demo runs the
assertions in [src/main.atto](src/main.atto) and exits with an error on failure.

```sh
atto-java --check
atto-java
```

Expected stdout from the second command:

```text
PASS crdt
```

Here, `atto-java` is a launcher for [atto-source.java at the verified revision](https://github.com/atto-lang/atto-source.java/tree/473606254a04518d94efcd1714814ce359619743).
If you do not have a launcher, build that checkout with Maven and JDK 25, then
define this shell function with `compiler_dir` set to the checkout's absolute
path:

```sh
(cd "$compiler_dir" && mvn -q -DskipTests compile dependency:build-classpath \
  -Dmdep.outputFile=target/atto-classpath)

atto-java() {
  java --enable-native-access=ALL-UNNAMED --sun-misc-unsafe-memory-access=allow \
    -cp "$compiler_dir/target/classes:$(cat "$compiler_dir/target/atto-classpath")" \
    dev.oreslang.launcher.OresMain "$@"
}
```

Verified with the Java backend on macOS using interpreter fallback.

## Future work

The demo exchanges component values in a single process with a fixed replica set. Transport, replica membership and other replicated data types are future work.

This project covers the scope proposed under `atto-crdt-sync.atto`.

<!-- atto-poc-roadmap-v1 -->
## Implementation roadmap

This is proposed work, not new verification evidence. Preserve existing holds and acceptance gates.

**First executable demonstration:** Extend G-counter with reordered offline histories and additional CRDTs.

### Architecture
- replica state
- merge function
- sync adapter
- convergence oracle

Keep state in explicit owners; use typed operations and bounded queues, with deterministic fixtures before real I/O.

### Milestones
1. Define state, operations, errors and a reference oracle; create an Atto package and runnable entry point if absent.
2. Implement the listed components and compare the demo with the oracle.
3. Add applicable actor isolation, cancellation, resource limits, and negative cases for invalid input, overload and duplicates.
4. Add applicable persistence and transport; test interruption, recovery, and deterministic replay.
5. Check the invariant below via property tests and bounded model checking/SMT where practical; document assumptions and counterexamples.
6. Qualify real guest execution and benchmark fixed workloads (throughput, p50/p95/p99 latency, peak memory, allocations).

### Acceptance criteria
- Merge associative, commutative, idempotent; eventual convergence.
- Distinguish planned, implemented, and executed behavior; do not claim production readiness.
- Qualify applicable Java, Rust, LLVM, Forge, Cranelift, .NET, WASM and JS separately; AOT and zero-guest-GC where supported. Record source/compiler SHA, command, runner and outcome; zero-step CI is NOT_EXECUTED and host-only tests do not certify guests.
- Keep negative tests, formal assumptions and reproducible fixtures. Report compiler/runtime/library gaps upstream.

Suggested layout: `src/` domain and adapters; `tests/` fixtures; `formal/` models; `bench/` workloads; `docs/` evidence. See [Atto specification](https://github.com/atto-lang/atto-spec) and [POC conformance](https://github.com/atto-poc/atto-poc-conformance).
<!-- /atto-poc-roadmap-v1 -->

<!-- atto-poc-implementation-v2 -->
## Detailed implementation design (proposed)

### Components and ownership
Replica-owned counters, merge functions, bounded serialization, convergence oracle. Define typed operations and explicit error outcomes; state mutation belongs to a single identified owner.

### Algorithm and milestones
Preserve existing grow-only counter fixture; add state-based PN-counter then observed-remove set with unique operation tags and explicit tombstone policy. Never garbage collect tombstones without causal stability.

### Executable acceptance workload
Extend existing fixture with three replicas, duplicate/reordered offline updates, merge all permutations, compare against independent oracle; reject malformed replica IDs and overflow.

### Formal obligations
Check associativity, commutativity, idempotence and convergence under delivery assumptions; prove monotonicity for G-counter. Document model bounds, assumptions and counterexamples; distinguish model evidence from implementation evidence.

### Benchmark
Merge latency, bytes per replica and retained metadata. Record workload, source/compiler SHAs, runner, raw measurements and allocation/peak-memory data.

### Delivery gates
- Deterministic Atto fixture, independent oracle and negative tests.
- Real guest integration, bounded resource tests and failure injection.
- Formal checks and separate applicable backend qualification; AOT and zero-guest-GC require measured evidence. Host-only and zero-step CI do not certify guest execution.
<!-- /atto-poc-implementation-v2 -->
