# 🌈 AFFS Design Principles

These principles constrain architecture. Conflicts require a proposal and explicit approval.

## 🌈 Adaptive capabilities
AFFS exposes documented capabilities, not one fixed personality. Selection by volume, workload, directory or file is possible only where representation and semantics make it safe. Adaptation must be inspectable and reproducible.

## 🌈 Optional complexity
CoW, snapshots, compression, deduplication, encryption, data checksums, scrubbing, replication and similar advanced features are optional. Each needs a problem statement, guarantee, cost, dependency analysis, recovery semantics, compatibility rules and tests.

The ordinary profile should remain familiar and low-overhead, broadly comparable in spirit to common ext4/NTFS use. This is a design target, not a performance claim.

## 🌈 Logical model separate from physical strategy
The same logical semantics should map to conventional random-write allocation, CoW, append-oriented recording, flash-aware segment/cleaning strategies or archival layouts. Avoid medium-specific conditionals scattered through the object model.

## 🌈 Correctness before performance
Priority: correctness, crash consistency, recoverability, security/isolation, compatibility, performance, then convenience/features. Performance changes cannot weaken durability without an explicit decision.

## 🌈 Honest preservation guarantees
Distinguish:
- **Logical recoverability:** AFFS retains metadata and content extents to reconstruct an object.
- **Physical persistence:** the medium has not physically discarded/overwritten relevant bits.
- **Cryptographic recoverability:** keys and metadata required to decrypt still exist.

AFFS must not imply logical retention guarantees physical recovery on SSD/NAND.

## 🌈 Separate capability namespaces
**Device/environment capabilities:** random/sequential I/O, flush/FUA, atomic write unit, discard, zoned behavior, write protection, optical media mode, queue depth and geometry.

**AFFS feature capabilities:** CoW, snapshots, compression, encryption, deduplication, retention, checksums and replication. CoW is a filesystem strategy, not a hardware property.

**Platform capabilities:** VFS operations, IPC, shared memory, kernel/userspace execution, async I/O, access-control primitives and crypto acceleration.

## 🌈 Negotiation and safe fallback
Capability reports identify scope, source, reliability and lifetime. Unknown support is treated conservatively for safety-critical decisions. If no safe fallback exists, reject the operation. Never silently weaken a chosen durability/integrity guarantee.

## 🌈 Compatibility as a contract
"NTFS-like", "UDF-like", "exFAT-like" and "POSIX-like" remain research goals until exact semantics and conformance tests are defined. Do not silently discard metadata or claim external-reader compatibility without evidence.

## 🌈 No premature format freeze
Do not freeze the disk format before object semantics, transaction/recovery, feature compatibility, crash behavior and migration strategy are reviewed.

## 🌈 No reference-code laundering
Reading source does not grant permission to copy it. File-level licensing and provenance review is mandatory before import. Independent implementation is the default.

## 🌈 Agent boundaries
Agents may research and implement approved tasks. They may not silently freeze the format, make CoW mandatory, choose the repository license, make compatibility promises, change recovery guarantees, copy source code or merge risky storage changes without review.
