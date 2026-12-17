# 🌈 Capabilities and Storage Profiles

## 🌈 Filesystem capabilities

| Capability | Meaning | Initial policy |
|---|---|---|
| In-place writes | Update allocated data in place when safe | Candidate for Classic |
| Journaling/transactions | Defined metadata transaction/recovery contract | Design required |
| CoW | Preserve old extents on writes | Optional |
| Metadata checksums | Detect metadata corruption | Coverage/default undecided |
| Data checksums | Verify content extents | Optional |
| Snapshots | Point-in-time namespace/object graph | Optional |
| File versioning | Preserve prior contents across edits | Optional |
| Deleted retention | Delay reclaiming deleted content | Core goal; policy open |
| Compression | Compress stored content | Optional |
| Encryption | Protect data at rest | Optional |
| Deduplication | Share identical blocks | Optional |
| Scrubbing | Verify stored data and report corruption | Optional |
| Replication | Redundant copies | Future/optional |
| Quotas | Bound usage by user/project/directory | Future |
| Alternate streams | Multiple named streams | Compatibility research |
| Sparse files | Represent holes without allocating data | Candidate core behavior |

A candidate is not an implementation promise or default.

## 🌈 Device capabilities
Random/sequential I/O, write-once/rewritable media, flush/FUA, atomic write unit, discard, zoned storage, geometry/alignment, write protection, queue depth, removable notifications and optical recording behavior.

CoW is not a device capability. AFFS implements it using available device operations.

## 🌈 Dependency analysis
Features are independent only where semantics allow. Investigate:
- snapshots and stable references/reclamation;
- CoW and snapshot interaction, without making CoW globally mandatory;
- checksum algorithm/scope/version metadata;
- encryption with deduplication, recovery and secure purge;
- compression with allocation and random access;
- retention with quotas and snapshots;
- deduplication with reference counts and secure deletion;
- replication with consistency and failure domains.

Build a dependency/incompatibility matrix before implementation.

## 🌈 Profiles are policy bundles, not separate formats

**Classic / Default:** familiar, low-overhead use; candidate in-place writes, reviewed journal/transaction model, ordinary allocation and configurable retention. No mandatory CoW, snapshots, compression, dedup or replication. Retention defaults and checksum coverage remain undecided.

**Safe:** optional stronger integrity, longer retention, snapshots and selective CoW where justified.

**Snapshot:** snapshots, optional CoW or another version-preserving mechanism, rollback and pruning.

**Flash:** F2FS-informed segment allocation, cleaning, hot/cold separation, discard, metadata churn and write amplification. AFFS cannot directly control NAND placement or the device FTL.

**Removable:** exFAT-informed interoperability and predictable behavior. This profile is not an exFAT volume.

**Archive:** checksums, verification manifests, extended retention, optional compression/encryption and immutable generations.

**Optical:** adapt to actual media and drive capabilities; see the compatibility document.

## 🌈 Policy scope and disablement
Investigate volume, subvolume, directory, file, stream and transaction scope. Per-file/per-directory policies are attractive but not committed; some features may be volume-wide or require migration.

Disabling a feature for future writes must not make existing data unreadable. Distinguish inactive-for-new-writes from absent-from-the-volume.

## 🌈 Observability
Eventually expose active profile, enabled/available/required features, selected strategy, fallback reasons, policy denials and estimated costs. Automatic behavior must be inspectable and reproducible.
