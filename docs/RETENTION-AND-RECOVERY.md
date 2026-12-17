# 🌈 Deleted-File Retention and Recovery

This is one of AFFS's central proposed differentiators.

## 🌈 Desired behavior
A normal delete should be logically reversible for a configurable period or until space pressure requires reclamation.

Desired order:
1. Allocate genuinely unused capacity first.
2. Do not immediately return retained-deletion extents to the ordinary allocator.
3. Once unused capacity is exhausted or reaches a defined threshold, reclaim eligible retained data.
4. Select candidates using explicit age/priority/pinning policy.
5. Offer deliberate administrative purge.

"Do not overwrite deleted files until the disk is full" is an aspiration requiring precise semantics. Unlimited retention and guaranteed arbitrary future writes cannot both be promised. Preserve room for metadata and recovery.

## 🌈 Allocation states
~~~text
UNUSED
ALLOCATED
RECLAIMABLE
PINNED
RESERVED
~~~
- **UNUSED:** available for normal allocation.
- **ALLOCATED:** owned by live data, metadata or valid references.
- **RECLAIMABLE:** removed from live namespace but retained for recovery; unavailable to ordinary allocation.
- **PINNED:** excluded from automatic reclamation, subject to explicit override.
- **RESERVED:** held for metadata, transactions or recovery.

The final state machine and ownership/refcount model remain open. Conflicting ownership is forbidden.

## 🌈 Delete is not one operation
Distinguish unlinking one hard-link name, removing the last link, unlinking an open file, deleting a tree, retention expiry, irreversible purge, truncating/overwriting a live file and removing snapshot/version references.

POSIX-like open-handle and hard-link semantics must remain correct. Retention must not make a deleted path reappear unexpectedly in the live namespace.

## 🌈 Retention vs versioning vs snapshots
- **Deleted retention:** preserves the content state at deletion.
- **Versioning:** preserves earlier content states across modifications.
- **Snapshot:** preserves a point-in-time namespace/object graph.

If a file was overwritten in place many times before deletion, retention alone cannot reconstruct earlier contents. That requires versioning, snapshots or another preservation mechanism.

## 🌈 Restoration metadata
Potentially retain object ID/generation, original path/parent, deletion time, timestamps, ownership/modes, ACLs, xattrs, streams, extent/content map, link information, checksums, encryption/key references and retention priority.

Restore must not silently overwrite a live object at the original path. Support alternate name/path or explicit conflict refusal.

## 🌈 Space accounting and pressure
Report separately total capacity, live data, metadata/transaction reserve, unused bytes, retained/reclaimable bytes, pinned bytes and snapshot/version-shared bytes.

Define watermarks, emergency reserve, reclaim batch size, age/priority, quotas, behavior when everything is pinned, out-of-space errors, races with purge and administrative override.

Do not count retained capacity as ordinary free space when normal allocation cannot use it.

## 🌈 Flash caveat
Logical retention is not physical persistence. Even when AFFS avoids reuse and discard, SSD firmware may remap or erase NAND internally.

Report logical recoverability, physical persistence (generally not guaranteed on opaque flash) and cryptographic recoverability (dependent on keys). Secure purge and retention can conflict.

## 🌈 Crash consistency
Transitions between live, retained, restored and reclaimed states must be transactional. Recovery must never classify reclaimed extents as retained or retained extents as free. Reclamation needs idempotent replay or another provable protocol.

## 🌈 Initial properties
Retained extents are not ordinarily allocated; reclamation occurs only when references and policy permit; live objects never reference reclaimed extents; restore never silently overwrites; accounting reconciles; crashes during delete/restore/purge yield a recoverable, explainable state.
