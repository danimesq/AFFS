# 🌈 AFFS First Missions for Agents

## 🌈 Mission 0

**Do not implement the filesystem yet.** The immediate phase is source research, platform-contract discovery and architecture validation. The Redox direction is approved; implementation still requires a bounded human-approved task.

## 🌈 Phase A — repository and platform reconnaissance

**AFFS-REPO-001:** Read all project docs; summarize decisions, proposals, open questions and forbidden assumptions. Do not silently rewrite architecture.

**AFFS-CORPUS-001:** Create manifests with exact SHAs, source paths, docs, tests, bug reports and license notices. Prefer sparse checkouts over cloning every repository.

**AFFS-REDOX-CORE-001:** Inspect the exact Redox kernel, Book, redox-scheme, redox-syscall and userspace examples for the target image. Document current Scheme traits, request lifecycle, handle mapping, namespaces, credentials, capability APIs, errors, cancellation and async/sync options. Do not invent APIs.

**AFFS-REDOXFS-001:** Audit RedoxFS source at a pinned commit, including transaction ordering, Disk backends, Redox Scheme adapter, test coverage, fuzzing, license and known gaps. Treat RedoxFS as a reference, not a template to copy.

**AFFS-REDOX-BLOCK-001:** Identify the actual Redox block-device service, device descriptor semantics, ring APIs, buffer ownership, alignment, batching, flush and error guarantees. Do not implement a backend until the contracts are verified.

## 🌈 Phase B — parallel filesystem specialists

| Agent | Subject | Focus |
|---|---|---|
| R-EXT4 | ext4 | Journaling, extents, allocator, fsync, recovery |
| R-NTFS3 | Linux NTFS3 | MFT, attributes, streams, log replay, semantics |
| R-NTFSG | NTFS-3G | Userspace/FUSE and differences from NTFS3 |
| R-BTRFS | Btrfs | CoW trees, snapshots, checksums, references, scrub |
| R-ZFS | OpenZFS | Transaction groups, pools, checksums, ARC, snapshots |
| R-UDF-L | Linux UDF | Structures, write path, revision/media coverage |
| R-UDF-B | FreeBSD UDF | Verify write support, restrictions, revisions, tests |
| R-REDOX | RedoxFS | Rust architecture, format, CoW, integrity, crypto |
| R-F2FS | F2FS | NAND allocation, segments, checkpoints, GC |
| R-EXFAT | exFAT | Allocation bitmap, directory entries, removable behavior |
| R-UFS | BSD UFS/FFS | UFS1/UFS2, cylinder groups, soft updates, fsck |

Every specialist cites exact files/lines or spec sections and separates confirmed facts from hypotheses.

## 🌈 Phase C — cross-cutting tasks

- **AFFS-ALLOC-001:** Compare bitmap, extent indexes, free-space trees, segments, allocation groups and reclaim queues. Propose at least three designs.
- **AFFS-TXN-001:** Compare journaling, ordered data, CoW-root commits, intent logs and checkpoints. Define device ordering and flush assumptions.
- **AFFS-RET-001:** Model UNUSED, ALLOCATED, RECLAIMABLE, PINNED and RESERVED; analyze links, open handles, restore, pressure, purge and crash recovery.
- **AFFS-CAP-001:** Build capability dependency/incompatibility graph; separate filesystem/device/platform capabilities.
- **AFFS-FLASH-001:** Analyze discard, FTL opacity, write amplification, cleaning and hot/cold separation.
- **AFFS-OPTICAL-001:** Compare Linux and FreeBSD UDF paths; verify operations/revisions; distinguish BD-R/BD-RE.
- **AFFS-COMPAT-001:** Map POSIX, NTFS/Windows, exFAT and UDF semantics and information loss.
- **AFFS-LIC-001:** Record per-file license/provenance and standards restrictions; flag uncertainty.

## 🌈 Phase D — synthesis

**AFFS-MATRIX-001:** Build evidence matrices for object model, allocation, transactions, recovery, integrity, write strategy, retention, snapshots, flash/optical, compatibility, tools, security, performance and licensing.

**AFFS-ARCH-001:** Propose at least three alternatives: classic journaled/in-place core with optional features; hybrid strategy engine with safe policy scope; capability-oriented logical model with multiple storage backends. State invariants, costs, migrations and failure modes.

**AFFS-REDTEAM-001:** Attack every proposal with adversarial workloads and crash cases, including IPC handle races, credential confusion, server termination and storage failure.

## 🌈 Phase E — Redox integration spike

Candidate task after the contract audit: a memory-backed Scheme adapter with a deliberately small operation set and host-side contract tests. It must cover resource handles, caller identity, permissions, close/detach, descriptor transfer and error mapping. No persistent format or real block backend in this slice.

## 🌈 Phase F — specification

After human review, define glossary, namespace/object semantics, transaction/crash model, allocator ownership, retention state machine, format compatibility, recovery/fsck model and capability negotiation.

## 🌈 First future persistent implementation slice

Candidate: read-only parser for a minimal image, superblock validation, metadata-root validation, bounded traversal, inspection tool and fuzz tests. No write support, CoW, snapshots, crypto, compression or kernel driver in this first persistent-format slice.
