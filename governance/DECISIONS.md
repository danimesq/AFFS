# 🌈 AFFS Decisions and Open Questions

This log prevents brainstorming from being mistaken for a frozen specification.

## 🌈 Decisions

**D-001 — Name:** AFFS means Adaptive Future-proof FileSystem. NFFS (Next Frontier File System) was a temporary candidate and a playful nod to NTFS. AFFS was selected. The acronym is also historically used for Amiga Fast File System; naming/trademark checks remain open.

**D-002 — New native filesystem:** AFFS is designed from scratch with its own logical model and eventual native format, not as a wrapper or bundle of other formats.

**D-003 — Adaptive capabilities:** This is AFFS's central philosophy. Select features and strategies according to policy, workload, platform and verified device characteristics. AFFS does not depend on Runix or another OS project to define this model.

**D-004 — CoW optional:** CoW is not globally mandatory and must not be forced on ordinary users. Snapshots, dedup, compression, encryption, replication and other advanced features are optional too.

**D-005 — Familiar ordinary mode:** Most users are comfortable with NTFS/ext4-like behavior. AFFS should offer a simple, efficient mode rather than force a costly advanced model.

**D-006 — Multiple strategies:** Investigate in-place, CoW, append-oriented, log-structured and hybrid strategies. APIs and safe transitions remain open.

**D-007 — Deleted retention:** Core goal: do not immediately reuse deleted content; prefer genuinely unused capacity first and reclaim retained data only under explicit policy/pressure. Exact semantics remain open.

**D-008 — Logical/physical separation:** Separate logical object/namespace semantics from allocation, write strategy and medium-specific layout.

**D-009 — Research scope:** F2FS and exFAT are explicit references alongside ext4, NTFS, UFS, UDF, Btrfs, ZFS and RedoxFS.

**D-010 — Optical/UDF direction:** Study optical media including Blu-ray. Distinguish AFFS-native optical, genuine UDF interoperability and UDF export.

**D-011 — Historical Runix direction (superseded):** The earlier proposal considered a Runix userspace/IPC service and kernel-native integration. This is no longer the initial platform direction. See D-014 and docs/RUNIX-INTEGRATION.md for the historical record.

**D-012 — Rust and agents:** AFFS is intended to be written in Rust with agents supporting research, implementation, testing and review under explicit contracts.

**D-013 — Research before implementation:** Start with source/spec/test/history research, comparison, invariants and architecture alternatives. Implement afterwards.

**D-014 — RedoxOS first platform:** RedoxOS is the first integration target. Start with a userspace Scheme adapter and a memory-backed prototype. Keep AFFS core independent of Redox. Linux/FUSE is a later candidate; Runix is deferred unless real source and contracts become available.

**D-015 — Explicit persistence contract:** AFFS storage interfaces must represent flush/barrier behavior and errors. Do not assume write completion means durable persistence. Define filesystem transaction commit and caller-visible fsync semantics separately.

## 🌈 Proposals, not decisions

FUSE as first Linux adapter; modular Rust crate layout; Classic/Safe/Snapshot/Flash/Removable/Archive/Optical profile names; per-file/per-directory policies; default metadata checksums; journal/transaction model; tree/index; block/extent sizes; object-ID scheme; no_std core; superblock layout; retention thresholds/order; repository license; release numbering.

## 🌈 Open questions

**Redox integration:** exact Redox image/revision; redox-scheme and redox-syscall versions; SchemeSync versus async Scheme; event/cancellation semantics; credential and capability setup; namespace confinement; resource lifecycle; real block provider/ring contract; logging and daemon supervision.

**Format/transactions:** minimum format; journal vs WAL vs CoW roots vs checkpoints; write/flush/fsync/commit contract; torn writes; upgrades/downgrades.

**Objects/metadata:** object ID/generation; name encoding/case/Unicode; hard-link/open-handle semantics; ACL/security descriptors; alternate streams; first POSIX/Windows contract.

**Allocation/retention:** free-space index; ownership model; pressure trigger; emergency reserve; pinned data; version/snapshot/dedup/encryption interactions; default retention.

**Capabilities:** volume vs per-file scope; feature disablement; dependency graph; checksum defaults; in-place history support.

**Platform/compatibility:** Linux FUSE scope; future Runix contracts if they exist; NTFS semantics; exFAT workflows; UDF profile/media targets; actual BSD UDF write coverage.

**Governance:** repository license; contribution/provenance policy; stable-release requirements.

## 🌈 Change control

Changing a decision requires a written proposal, evidence, alternatives/costs, compatibility/recovery impact, adversarial review, human approval and an updated log entry. Agents must not silently resolve open questions.
