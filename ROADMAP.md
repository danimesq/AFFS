# 🌈 AFFS Roadmap

This roadmap is phase-based and makes no calendar promises.

## 🌈 Phase 0 — Foundation
- [x] Create repository.
- [x] Record vision, name and adaptive-capability philosophy.
- [x] Record optional CoW/advanced features.
- [x] Record deleted-retention goal.
- [x] Record Runix dual-integration direction.
- [x] Establish research corpus and agent plan.
- [ ] Choose repository license.
- [ ] Add contribution/agent instructions.

## 🌈 Phase 1 — Research
- [ ] Pin exact commits for ext4, NTFS3, NTFS-3G, Btrfs, OpenZFS, Linux UDF, FreeBSD UDF, RedoxFS, F2FS, exFAT and UFS.
- [ ] Review formal standards and official docs.
- [ ] Inventory tests, fuzzers, bug reports and security advisories.
- [ ] Produce evidence-backed reports and license manifests.
- [ ] Build comparative feature/semantics matrices.

## 🌈 Phase 2 — Architecture
- [ ] Define glossary and object/namespace semantics.
- [ ] Compare at least three architecture alternatives.
- [ ] Specify transactions, durability and crash model.
- [ ] Specify allocator ownership and retention state machine.
- [ ] Define capability dependencies and format compatibility.
- [ ] Adversarial review and human approval.

## 🌈 Phase 3 — Format and model
- [ ] Draft format and feature negotiation.
- [ ] Define superblock/metadata validation.
- [ ] Build logical reference model and storage fault simulator.
- [ ] Define fsck/inspection invariants.
- [ ] Review upgrades and failure behavior.

## 🌈 Phase 4 — Read-only prototype
- [ ] Rust parser for a minimal image.
- [ ] Read-only image inspector.
- [ ] Read-only mount if justified.
- [ ] Fuzz every parser.
- [ ] Safely reject malformed/unknown incompatible images.

## 🌈 Phase 5 — Basic read/write
- [ ] Minimal write path and explicit transaction/recovery mechanism.
- [ ] Ordinary allocator.
- [ ] Create/read/write/rename/unlink/directory operations.
- [ ] fsck and recovery tools.
- [ ] Crash/fault-injection evidence before use with valuable data.

## 🌈 Phase 6 — Retention
- [ ] Retained-deletion state and accounting.
- [ ] Restore/conflict handling.
- [ ] Pressure-based reclamation.
- [ ] Administrative purge.
- [ ] Race, crash, quota and near-full tests.

## 🌈 Phase 7 — Optional features
- [ ] Data/metadata checksums.
- [ ] Optional CoW.
- [ ] Snapshots and versioning.
- [ ] Compression and encryption.
- [ ] Deduplication and scrubbing.
- [ ] Quotas.
- [ ] Replication only after scope approval.

## 🌈 Phase 8 — Device profiles
- [ ] Desktop/classic.
- [ ] Flash/F2FS-informed.
- [ ] Removable/exFAT-informed.
- [ ] Archive.
- [ ] Optical/UDF-informed.

## 🌈 Phase 9 — Platform integration
- [ ] Linux userspace/FUSE adapter.
- [ ] Runix userspace/IPC adapter.
- [ ] Runix kernel-native adapter after kernel contracts and evidence.
- [ ] Cross-adapter conformance tests.

## 🌈 Phase 10 — Compatibility and hardening
- [ ] POSIX contract.
- [ ] Windows/NTFS semantic matrix.
- [ ] exFAT import/export/interoperability plan.
- [ ] UDF-conformant optical path.
- [ ] Format upgrade tests, security review and fuzzing.
- [ ] Reproducible benchmarks and independent recovery review.
- [ ] Stable format and release policy.

Do not start a high-risk feature just because an agent can generate code for it.
