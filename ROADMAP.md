# 🌈 AFFS Roadmap

This roadmap is phase-based and makes no calendar promises.

## 🌈 Phase 0 — Foundation
- [x] Create repository.
- [x] Record vision, name and adaptive-capability philosophy.
- [x] Record optional CoW/advanced features.
- [x] Record deleted-retention goal.
- [x] Select RedoxOS as the first platform direction.
- [x] Record Scheme adapter and memory-backed spike sequence.
- [x] Establish research corpus, pinned Redox source audit and agent plan.
- [ ] Choose repository license.
- [ ] Add contribution policy.

## 🌈 Phase 1 — Platform and filesystem research
- [ ] Pin the Redox image's kernel, Book, redox-scheme, redox-syscall and storage-provider versions.
- [ ] Inspect Scheme request/response APIs, namespaces, credentials, capabilities and service confinement.
- [ ] Audit RedoxFS and actual Redox block-provider/ring semantics.
- [ ] Pin exact commits for ext4, NTFS3, NTFS-3G, Btrfs, OpenZFS, Linux UDF, FreeBSD UDF, F2FS, exFAT and UFS.
- [ ] Review formal standards and official docs.
- [ ] Inventory tests, fuzzers, bug reports and security advisories.
- [ ] Produce evidence-backed reports and license manifests.
- [ ] Build comparative feature/semantics matrices.

## 🌈 Phase 2 — Architecture
- [ ] Define Scheme adapter contract, resource handles and caller authorization.
- [ ] Define namespace/object semantics independent of platform.
- [ ] Compare at least three storage architecture alternatives.
- [ ] Specify transactions, flush ordering, durability and crash model.
- [ ] Specify allocator ownership and retention state machine.
- [ ] Define capability dependencies and format compatibility.
- [ ] Adversarial review and human approval.

## 🌈 Phase 3 — Memory-backed integration spike
- [ ] Implement only after a human-approved task contract.
- [ ] Register an AFFS userspace Scheme using the actual pinned Redox API.
- [ ] Validate open/close/read/write/stat/getdents/create/rename/unlink/permissions.
- [ ] Test SendFd, descriptor duplication, close, detach/cancellation and stale handles.
- [ ] Run host-side contract tests with an in-memory backend.
- [ ] Boot and test the memory-backed prototype in Redox QEMU.
- [ ] No disk format, real device writes or user-data use in this phase.

## 🌈 Phase 4 — Storage backend and image testing
- [ ] Define storage geometry, alignment, partial I/O, flush/FUA and error semantics.
- [ ] Build deterministic memory and host-image backends.
- [ ] Add short-write, failed-flush, reorder, torn-write, removal and ENOSPC injection.
- [ ] Audit the actual Redox block provider and ring APIs.
- [ ] Add Redox device backend only after the storage contract is reviewed.

## 🌈 Phase 5 — Format and model
- [ ] Draft format and feature negotiation.
- [ ] Define superblock/metadata validation.
- [ ] Build logical reference model and storage fault simulator.
- [ ] Define fsck/inspection invariants.
- [ ] Review upgrades and failure behavior.

## 🌈 Phase 6 — Read-only prototype
- [ ] Rust parser for a minimal image.
- [ ] Read-only image inspector.
- [ ] Read-only mount if justified.
- [ ] Fuzz every parser.
- [ ] Safely reject malformed/unknown incompatible images.

## 🌈 Phase 7 — Basic read/write
- [ ] Minimal write path and explicit transaction/recovery mechanism.
- [ ] Ordinary allocator.
- [ ] Create/read/write/rename/unlink/directory operations.
- [ ] fsck and recovery tools.
- [ ] Crash/fault-injection evidence before use with valuable data.

## 🌈 Phase 8 — Retention and optional features
- [ ] Retained-deletion state and accounting.
- [ ] Restore/conflict handling and pressure-based reclamation.
- [ ] Administrative purge.
- [ ] Race, crash, quota and near-full tests.
- [ ] Data/metadata checksums.
- [ ] Optional CoW, snapshots and versioning.
- [ ] Compression and encryption.
- [ ] Deduplication, scrubbing and quotas.
- [ ] Replication only after scope approval.

## 🌈 Phase 9 — Device profiles
- [ ] Desktop/classic.
- [ ] Flash/F2FS-informed.
- [ ] Removable/exFAT-informed.
- [ ] Archive.
- [ ] Optical/UDF-informed.

## 🌈 Phase 10 — Additional platform adapters
- [ ] Linux userspace/FUSE adapter if it improves development or compatibility.
- [ ] Possible future Runix adapter only after its actual contracts exist.
- [ ] Cross-adapter conformance tests.

## 🌈 Phase 11 — Compatibility and hardening
- [ ] POSIX contract.
- [ ] Windows/NTFS semantic matrix.
- [ ] exFAT import/export/interoperability plan.
- [ ] UDF-conformant optical path.
- [ ] Format upgrade tests, security review and fuzzing.
- [ ] Reproducible benchmarks and independent recovery review.
- [ ] Stable format and release policy.

Do not start a high-risk feature just because an agent can generate code for it.
