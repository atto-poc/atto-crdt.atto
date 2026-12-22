//! Arm 3 — the symbolic CRDT proofs.
//!
//! Runs each `z3 formal/*.smt2` file and compares its per-query results
//! against the outcome pinned in
//! `.github/workflows/verification-harness.yml`.

use crate::support::{repo_root, run, which, RunOutput};

/// Every symbolic proof the repository pins, in workflow order, with the
/// expected z3 results (one per query line) for each file.
pub const PROOFS: &[(&str, &[&str])] = &[
    ("formal/g-counter-bounds.smt2", &["unsat", "unsat", "unsat", "sat"]),
    (
        "formal/observed-remove.smt2",
        &[
            "unsat", "unsat", "unsat", "unsat", "unsat", "unsat", "unsat", "sat",
        ],
    ),
    ("formal/pn-counter.smt2", &["unsat", "unsat", "unsat", "unsat", "unsat", "unsat", "sat"]),
];

pub enum ProofArm {
    Verified(Vec<(String, RunOutput)>),
    Skipped(String),
}

/// Run every proof. Skips when z3 is not on PATH.
pub fn run_proof() -> ProofArm {
    let z3 = match which("z3") {
        Some(z3) => z3,
        None => return ProofArm::Skipped("z3 not found on PATH".into()),
    };
    let root = repo_root();
    let mut results = Vec::new();
    for (proof, expected) in PROOFS {
        let proof_path = root.join(proof);
        assert!(proof_path.is_file(), "{proof} is missing from the repository");

        let out = run(z3.to_str().expect("z3 path is utf-8"), &[proof], &root);
        assert!(out.ok(), "z3 exited with {:?}\nstderr: {}", out.status, out.stderr);

        let actual = out.stdout_lines();
        assert_eq!(
            actual, *expected,
            "{proof}: z3 results diverge from the pinned expectation\nactual:   {actual:?}\nexpected: {expected:?}"
        );
        results.push((proof.to_string(), out));
    }
    ProofArm::Verified(results)
}