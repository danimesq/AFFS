# 🌈 Origin and Discussion History

This document captures the design ideas and decisions from the originating AFFS conversation so they remain available to future maintainers and agents. It is a summarized design history, not a verbatim chat transcript.

## 🌈 2026-07-31 — Initial concept

The first question was whether a custom filesystem written in Rust, with implementation work delegated to Claude Fable agents, could match or exceed NTFS in retaining deleted files.

The distinctive desired behavior was:
- deleting a file should not immediately make its extents reusable;
- genuinely unused capacity should be allocated first;
- retained deleted data should be reclaimed only when capacity pressure requires it;
- recovery should preserve useful metadata as well as content where possible.

The early discussion also raised a hybrid filesystem able to adopt useful behavior from ext4, UDF, UFS, NTFS, Btrfs, ZFS and other families.

## 🌈 2026-08-27 — Naming and scope

Two candidate names were discussed:
- **NFFS — Next Frontier File System**, with an intentional nod to the N in NTFS;
- **AFFS — Adaptive Future-proof FileSystem**.

AFFS was selected. The acronym also carries a deliberate Brazilian Portuguese wordplay. The name has a historical collision with Amiga Fast File System, which remains a branding/namespace consideration.

## 🌈 2026-08-27 — RedoxFS as a reference

RedoxFS was identified as an especially relevant Rust filesystem reference because of its connection to Redox OS and its exploration of CoW, checksums and other advanced storage properties.

The discussion raised performance concerns from a Google AI summary: a claimed performance gap against ext4, claimed causes involving CoW/checksums and microkernel/IPC overhead, and claimed 2026 optimizations. These are research leads, not validated project facts. See the RedoxFS claims audit.

## 🌈 2026-08-27 — CoW must be optional

An important correction was made: CoW and other advanced capabilities must be optional. Many ordinary users are satisfied with familiar NTFS/ext4 behavior and should not be forced into a more expensive storage model.

The discussion therefore separated:
- integrity;
- data history;
- write strategy.

These do not have to be a single package. In-place writes, journaling, CoW, snapshots, checksums, compression, encryption and deduplication need independent contracts and dependency analysis.

## 🌈 2026-08-27 — F2FS, exFAT and optical media

F2FS and exFAT were added as explicit research targets:
- F2FS for flash/NAND-aware allocation, cleaning and write-amplification considerations;
- exFAT for removable-media compatibility, large files and broad device interoperability.

Optical media, including Blu-ray, was added as a desired AFFS workload. The desired approach is an optical profile that adapts to the medium and offers a path toward UDF interoperability.

Three concepts must remain distinct:
1. AFFS-native optical representation;
2. genuinely UDF-conformant/interoperable output;
3. export of AFFS content to a conventional UDF image/disc.

The BSD UDF implementation was called out as a potentially fuller write-capable reference. That claim must be verified operation-by-operation in source and tests.

## 🌈 2026-08-27 — Historical Runix integration direction

The AFFS philosophy was recognized as conceptually related to the Runix kernel project's adaptive-capabilities philosophy.

Two execution modes were initially identified:
- AFFS as a userspace filesystem service reached through Runix IPC;
- AFFS integrated directly through a Runix kernel-native path.

This was an early proposal, not a dependency or implemented target. It was superseded on 2026-12-17 by the RedoxOS-first platform decision.

## 🌈 2026-08-27 — Agent research team

The idea expanded from "AI writes the filesystem" to "AI agents research the history of filesystems, compare them and then implement a reviewed new design."

The target corpus includes Linux NTFS3, Btrfs, OpenZFS, BSD UDF, RedoxFS, F2FS, exFAT, ext4, UFS and other relevant filesystems. Agents should examine source, specifications, tests, bug history, benchmarks and design rationale.

Source access is not permission to copy. Exact commit, path, license, provenance and evidence must be recorded.

## 🌈 2026-08-27 — Blueprint and agent division

The requested blueprint established:
- research specialists per filesystem;
- cross-cutting analysts;
- a comparative architect;
- an adversarial architect;
- specification, implementation, testing and provenance agents;
- an ordered research-first roadmap;
- reusable prompts and task contracts.

The foundational principle is that agents must receive explicit, testable contracts rather than open-ended instructions to "build a filesystem".

## 🌈 2026-12-17 — Repository created

The public repository was created at https://github.com/danimesq/AFFS. This documentation set records the conversation's design intent and separates chosen directions from proposals and unresolved questions.

## 🌈 2026-12-17 — RedoxOS becomes the first platform

The platform direction changed. AFFS should begin in the RedoxOS ecosystem rather than wait for Runix, which is not an available initial target.

The chosen sequence is:
- preserve an independent AFFS core;
- build the first platform adapter as a Redox userspace Scheme service;
- test it first with an in-memory backend;
- validate Scheme handles, caller identity, permissions, descriptor transfer, close/detach and request lifecycle;
- add host-image and actual Redox storage backends only after the storage and durability contracts are understood;
- use Redox QEMU for reproducible integration testing.

Linux/FUSE is a later candidate. Runix remains a possible future adapter only if real source and contracts become available.

The same day's source audit recorded pinned Redox kernel, Book, build-system and RedoxFS revisions in research/REDOX-PLATFORM-SCHEME-AUDIT.md. It also identified an important storage-design lesson: the inspected RedoxFS Disk trait does not expose an explicit flush operation, so AFFS must define its own persistence contract rather than copy that interface uncritically.

## 🌈 Preserved architectural north star

AFFS should be capable of behaving like a simple, familiar desktop filesystem when that is the right choice; adopting flash-aware strategies for flash workloads; supporting removable-media interoperability; and using optical/UDF-oriented representations on suitable media.

The unifying idea is not to combine all existing filesystems into one format. It is to discover which capabilities should be universal, which should be optional, which are device-specific, and which belong only in compatibility adapters.

**AFFS: one logical filesystem, adaptive capabilities, multiple storage strategies.**
