# 🌈 AFFS Agent Operating Model

## 🌈 Purpose
AI agents, including Claude Fable agents, can act as a distributed research, implementation, testing and review team. They multiply work but do not own AFFS architecture. The human maintainer remains final authority over philosophy, format commitments, licensing, compatibility promises and releases.

## 🌈 Roles
- **Research specialists:** ext4, NTFS3, NTFS-3G, Btrfs, OpenZFS, Linux UDF, FreeBSD UDF, RedoxFS, F2FS, exFAT and BSD UFS/FFS. They produce evidence-backed reports, not implementation code.
- **Cross-cutting analysts:** allocation, object/namespace, transaction/recovery, retention, integrity, flash, optical/UDF, Windows/POSIX/exFAT, I/O performance, security and licensing.
- **Comparative architect:** synthesizes reports and proposes alternatives; does not unilaterally freeze decisions.
- **Adversarial architect:** breaks assumptions with counterexamples, crash traces and hostile inputs.
- **Specification agent:** maintains requirements, glossary, invariants, state machines and format proposals after approval.
- **Implementation agents:** work only on bounded approved tasks with stable contracts.
- **Verification agents:** model/property tests, fuzzing, crash simulation, corruption tests and conformance.
- **Performance agent:** reproducible workloads; cannot silently weaken durability to improve results.
- **Security/provenance reviewer:** parser safety, unsafe Rust, IPC authorization, cryptography and source provenance.

## 🌈 Separation of duties
The agent studying a filesystem is not the only agent deciding to adopt its design. An implementation agent is not its only reviewer. Performance agents cannot change durability. Research agents cannot import source code. Refactoring cannot change on-disk behavior under the label of cleanup.

## 🌈 Task contract
Every task states ID, objective, dependencies, allowed paths, forbidden scope, spec references, assumptions, acceptance criteria, required tests, evidence format, reviewer and migration/rollback concerns.

If the contract is incomplete or depends on an open question, stop and report alternatives instead of inventing semantics.

## 🌈 Git workflow
Read repository instructions and task contract; create a focused branch/worktree; change only assigned scope; run tests; record exact commands/results; obtain independent review; run adversarial tests; submit a PR with invariants and risk notes; merge only after required review and CI.

Never reset, rewrite or discard unrelated history. Never force-push shared branches without explicit authorization.

## 🌈 Permissions
Research agents begin read-only. Grant write access only for bounded tasks. No agent changes the license, merges to default branch, deletes history, freezes format, adds copied source or changes durability without explicit human approval.

## 🌈 Definition of done
A task is complete only when behavior matches the contract, invariants hold, relevant tests pass, failure cases are handled, docs are updated, scope is clean, independent review is complete and provenance is clear.
