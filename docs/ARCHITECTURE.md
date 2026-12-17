# 🌈 AFFS Architecture — Proposal

**Status:** direction for research; not an implementation specification.

## 🌈 Central idea

One logical filesystem model, multiple physical storage strategies, multiple platform adapters.

~~~text
Applications
     |
Platform VFS / filesystem interface
     |
Platform adapter (initially Redox Scheme)
     |
AFFS logical API and namespace/object model
     |
Metadata + transaction/recovery model
     |
Capability / policy layer
     |
Allocation + write strategy
     |
Storage-device abstraction
     |
Backend (initially memory; later image and Redox block provider)
~~~

The first target is a userspace Scheme service in RedoxOS. The platform adapter translates Redox requests and caller context into AFFS operations. It must not own filesystem semantics or define the on-disk format.

## 🌈 Logical objects

A file should be an AFFS object with stable identity independent of its path. Candidate information: object ID/generation, type, namespace references, content/extent mapping, timestamps, ownership, permissions/ACL representation, xattrs, link count, open/unlinked state and optional retention/version records.

Paths are namespace references, not object identity. This matters for hard links, rename, open handles and recovery.

## 🌈 Namespace and metadata questions

Specify name encoding/normalization, case sensitivity/folding, Unicode, maximum lengths, hard links, symlinks, directory indexes, POSIX modes, ACLs/security descriptors, xattrs, alternate data streams, sparse files, preallocation, timestamps and object identity exposure.

POSIX and Windows metadata are not interchangeable. Preserve foreign metadata where possible and report unsupported semantics explicitly.

## 🌈 Metadata indexing

No tree/index is selected. Compare ext4 directory indexes/extents, NTFS indexes, Btrfs trees, ZFS metadata structures, F2FS node structures, UDF allocation descriptors and UFS inode/directory approaches. Evaluate lookup, enumeration, update amplification, recovery, cache behavior and format evolution.

## 🌈 Transaction and persistence model

Define an authoritative commit point and crash-recovery behavior. Candidates: write-ahead journaling, metadata journaling plus ordered data, CoW roots, intent logs, checkpoints and hybrid models.

Do not conflate journaling with CoW. A filesystem may journal metadata while writing file data in place. Specify flush/FUA ordering, barriers, atomic-write assumptions, torn writes, log exhaustion, transaction size and recovery idempotence.

The storage contract must distinguish:
- completion of a write request;
- completion of a filesystem transaction;
- successful flush/barrier to the device's persistence domain;
- durability promised to the caller by sync/fsync.

No concrete trait or ordering algorithm is selected yet. The interface must represent flush/barrier errors rather than assuming a successful write is durable.

## 🌈 Candidate write strategies

~~~rust
enum WriteStrategy {
    InPlace,
    CopyOnWrite,
    AppendOriented,
    Hybrid,
}
~~~

Illustrative pseudocode only. Every strategy needs an explicit durability contract. Strategy transitions must not invalidate snapshots, references, checksums or recovery state.

## 🌈 Storage abstraction

Expose actual backend semantics: logical/physical block size, alignment, capacity, flush/FUA guarantees, atomic write unit, discard, zoned information, write protection, sequential/random constraints, media-change notifications, optical session/finalization constraints, queue depth and error behavior.

Device reports may be incomplete or inaccurate. Distinguish guaranteed semantics from advisory hints.

## 🌈 Rust boundaries

Design core code for userspace and possible future kernel use. Avoid unnecessary dependence on host paths, process-global state, unbounded allocations or platform-specific I/O. A no_std plus alloc target may help, but is not a hard requirement yet.

Prefer safe Rust, explicit endian conversion, checked arithmetic, bounded parsing, fallible allocation where practical and documented reasons for unsafe blocks.

Do not assume a single compiled core crate can immediately serve all targets. First prove the required allocator, synchronization, async and error boundaries through tests.

## 🌈 Candidate workspace

~~~text
crates/
  affs-types/
  affs-format/
  affs-block/
  affs-core/
  affs-namespace/
  affs-metadata/
  affs-transaction/
  affs-allocator/
  affs-recovery/
  affs-retention/
  affs-capabilities/
  affs-strategy-inplace/
  affs-strategy-cow/
  affs-strategy-append/
  affs-redox/
  affs-fuse/
  affs-cli/
  affs-testkit/
~~~

Crate names and boundaries are provisional. Create crates only when boundaries are justified.

## 🌈 Adapters and format evolution

The initial platform adapter is Redox userspace Scheme. Linux FUSE may follow as a development/compatibility adapter. A Runix adapter is a possible future extension only if that platform and its real contracts become available.

A future volume header must identify format generation, UUID, geometry, root references, required/optional/incompatible features and compatibility levels. Unknown required/incompatible features cause safe refusal. "Future-proof" means versioned evolution, not a format that never changes.
