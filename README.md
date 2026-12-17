# 🌈 AFFS — Adaptive Future-proof FileSystem

AFFS is a proposed Rust filesystem built around **adaptive capabilities**: one logical filesystem, multiple optional features and multiple physical storage strategies. It will learn from ext4, NTFS, UFS, UDF, Btrfs, ZFS, F2FS, exFAT and other systems without becoming a clone of any one of them.

> **One logical filesystem. Multiple storage strategies. Capabilities, not compulsory complexity.**

AFFS is intended to integrate with Runix through both a userspace service over IPC and a kernel-native path, while preserving one logical filesystem contract.

## 🌈 Status

**Foundational documentation and research stage. No implementation or on-disk format is frozen.**

This repository records vision, decisions, proposals, architecture, research tasks, agent workflow and open questions. Documents distinguish **decisions**, **proposals**, **open questions** and **evidence-backed research findings**. Diagrams, pseudocode, crate names and sample configurations are illustrative, not an ABI or implemented format.

## 🌈 Core philosophy

- A simple, familiar, low-overhead mode for ordinary users, broadly comparable in spirit to ext4 and NTFS.
- CoW, snapshots, deduplication, compression, encryption, checksums, replication and other advanced capabilities are optional.
- Logical object/namespace semantics are separated from physical allocation and write strategy.
- Deleted-file retention delays reclamation until policy or real space pressure permits it.
- Device/media capabilities are discovered rather than assumed.
- Desktop, flash/removable and optical/archive workloads are research targets.
- Optical support distinguishes AFFS-native, genuine UDF-interoperable and UDF-export modes.
- The same AFFS semantics should be exposed through Runix IPC or kernel-native integration.
- Existing filesystems are research references, not code to copy.

## 🌈 Documentation map

| Document | Purpose |
|---|---|
| [Project charter](docs/PROJECT-CHARTER.md) | Vision, scope, goals and non-goals |
| [Design principles](docs/DESIGN-PRINCIPLES.md) | Normative principles |
| [Architecture](docs/ARCHITECTURE.md) | Logical model, storage layers and adapters |
| [Capabilities and profiles](docs/CAPABILITIES-AND-PROFILES.md) | Optional features and adaptive strategies |
| [Retention and recovery](docs/RETENTION-AND-RECOVERY.md) | Deleted data, reclamation and restoration |
| [Compatibility and optical media](docs/COMPATIBILITY-AND-OPTICAL.md) | POSIX, NTFS, exFAT, UDF and Blu-ray |
| [Runix integration](docs/RUNIX-INTEGRATION.md) | IPC and kernel-native operation |
| [Reliability and testing](docs/RELIABILITY-SECURITY-TESTING.md) | Invariants, fault injection and security |
| [Origin and discussion history](docs/ORIGIN-AND-DISCUSSION.md) | Timeline and ideas captured from the originating conversation |
| [RedoxFS claim audit](research/REDOXFS-CLAIMS-TO-VERIFY.md) | User-provided claims to verify, not accepted facts |
| [Reference corpus](research/REFERENCE-CORPUS.md) | Upstream systems to study |
| [Research method](research/RESEARCH-METHOD.md) | Evidence and comparison standards |
| [Agent playbook](agents/OPERATING-MODEL.md) | Roles, boundaries and review |
| [First missions](agents/FIRST-MISSIONS.md) | Ordered initial tasks |
| [Agent prompts](agents/PROMPTS.md) | Reusable prompts |
| [Decision log](governance/DECISIONS.md) | Decisions and open questions |
| [Licensing and provenance](governance/LICENSING-AND-PROVENANCE.md) | Reference-code controls |
| [Initial invariants](spec/INVARIANTS.md) | Properties to formalize and test |
| [Terminology](governance/TERMINOLOGY.md) | Shared vocabulary |
| [Roadmap](ROADMAP.md) | Phased path |
| [Agent instructions](AGENTS.md) | Mandatory repository workflow for coding agents |

## 🌈 Name history

**NFFS — Next Frontier File System** was considered as a temporary candidate, partly as a playful nod to the initial N in NTFS. The selected name is **AFFS — Adaptive Future-proof FileSystem**. The acronym also has a humorous Brazilian Portuguese resonance.

Naming caveat: AFFS is historically used for the Amiga Fast File System. This repository does not claim the acronym is unique. Check namespace, branding and trademark considerations before public branding.

## 🌈 First principles

1. CoW is optional, never globally mandatory.
2. Advanced features are not enabled merely because a reference filesystem has them.
3. The ordinary profile should feel familiar and efficient, with in-place writes as a candidate strategy and a carefully specified transaction/recovery model.
4. Deleted retention is distinct from snapshots and edit-history versioning.
5. Logical recoverability is not a promise of physical persistence on flash.
6. UDF-like is not UDF-interoperable.
7. Device capabilities and AFFS feature capabilities are separate.
8. Reference code is not copied without explicit license/provenance review.
9. Correctness, crash consistency and recovery precede performance claims.
10. Agents may not silently resolve open architecture questions.

## 🌈 Repository state

Created on 2026-12-17. This documentation baseline does not claim AFFS already mounts, formats, recovers or interoperates with any medium. No repository license has been selected yet.
