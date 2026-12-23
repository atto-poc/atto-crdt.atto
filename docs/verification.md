# Verification Harness

Every repo in the `atto-poc` org carries the same zero-dependency Rust harness
under `harness/`. It is verified with plain `cargo test` — no external Rust
crates — and its four arms degrade to skips when their inputs are absent.

## Arms

1. **Manifest arm** (`manifest_is_valid`) — parses `.atto.pkg.toml` with a
   hand-rolled TOML mini-parser and checks the schema version, the
   `project.name` allowlist, `source.roots` (which must include `src`), and
   that each referenced root exists on disk. A second test
   (`toml_miniparser_handles_manifest_subset`) pins the mini-parser itself.
2. **Node models arm** — runs each `.mjs` model script listed in
   `harness/src/models.rs` and asserts exit 0. The crdt repo ships no node
   models, so this arm skips (the constant is empty by design).
3. **Z3 proofs arm** (`z3_crdt_proofs_match_pinned_results`) — runs each
   `.smt2` file in `formal/` through z3 and compares the result sequence
   against the pinned expectations in `harness/src/proofs.rs`:

   | file | pinned z3 results |
   | ---- | ----------------- |
   | `formal/g-counter-bounds.smt2` | `unsat, unsat, unsat, sat` |
   | `formal/observed-remove.smt2`  | `unsat × 7, sat` |
   | `formal/pn-counter.smt2`       | `unsat × 6, sat` |

   The expectations were pinned from actual z3 runs, not from prose.
4. **Guest arm** — runs the repo's Atto sources on the pinned compiler when
   the environment provides it. It executes `OresMain --check` over the
   sources, runs the manifest entrypoint (`src/main.atto`, expected stdout
   `PASS crdt`), and runs every scenario under `tests/scenarios/` (currently
   `crdt_fixture.atto`, expected stdout `PASS crdt-fixture`).

## Running locally

```sh
cargo test --manifest-path harness/Cargo.toml
```

With the guest compiler available (absolute paths required):

```sh
ATTO_COMPILER_CLASSES=/abs/path/to/atto/target/classes \
ATTO_CLASSPATH_FILE=/abs/path/to/atto/target/atto-classpath \
ATTO_JAVA=/path/to/java \
cargo test --manifest-path harness/Cargo.toml
```

The guest arm skips (rather than fails) when `ATTO_COMPILER_CLASSES` or
`ATTO_CLASSPATH_FILE` is unset. `PINNED_COMPILER_SHA` in `harness/src/guest.rs`
records the compiler commit CI uses; `.github/workflows/guest-java.yml`
enforces it.

## CI

`.github/workflows/verification-harness.yml` builds the harness crate and runs
`cargo test` on every push and pull request. The node, z3 and guest arms are
skipped automatically when their tools are missing from the runner.