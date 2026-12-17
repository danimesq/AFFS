# 🌈 AFFS Invariants — Initial Draft

**Status:** candidate properties requiring formal definitions, state models and tests. Not a complete or machine-checked specification.

1. **INV-001 Bounded parsing:** validate every on-disk length, offset and count before use.
2. **INV-002 Checked arithmetic:** use checked operations for offsets, sizes, extent ends and allocation calculations.
3. **INV-003 Authoritative ownership:** every allocated extent has an authoritative ownership/reference state consistent with live, snapshot, version and retained references.
4. **INV-004 No invalid overlap:** unrelated live objects cannot exclusively own overlapping extents; sharing requires explicit reference semantics.
5. **INV-005 Retained is not free:** RECLAIMABLE and PINNED extents never come from the ordinary allocator.
6. **INV-006 Safe reclamation:** reclaim only after all references are gone and policy permits it.
7. **INV-007 No dangling references:** committed live objects/roots never reference reclaimed or unallocated storage.
8. **INV-008 Transactional namespace:** create, unlink, rename, link and restore recover to outcomes allowed by their contracts.
9. **INV-009 Restore conflict safety:** restore never silently overwrites an unrelated live object.
10. **INV-010 Feature compatibility:** unknown required/incompatible features prevent unsafe read-write mounting.
11. **INV-011 Safe feature disablement:** disabling a feature for future writes does not make existing data unreadable.
12. **INV-012 Repeatable recovery:** repeated recovery does not progressively damage a volume.
13. **INV-013 Explicit device guarantees:** transaction code assumes no flush, ordering, atomic-write or discard guarantee absent from the adapter contract.
14. **INV-014 Error transparency:** I/O, checksum, unsupported-feature and recovery failures are not silently reported as success.
15. **INV-015 Mount is not trust:** validate traversed structures, not only the superblock.
16. **INV-016 Semantic parity:** userspace/IPC and kernel-native adapters produce equivalent semantics for equal images/features/traces.
17. **INV-017 Accounting reconciliation:** live, retained, pinned, reserved and unused space reconcile with allocator references.
18. **INV-018 Honest flash guarantees:** AFFS does not promise physical NAND persistence when it can guarantee only logical retention.
19. **INV-019 Unknown metadata policy:** ignore unknown data only when the format explicitly says this is safe.
20. **INV-020 Forward-progress reserve:** preserve capacity or another recovery path for mandatory metadata/recovery under defined low-space conditions.

For each invariant define terms/state, violating operations, recovery behavior, tests and module mapping. A test existing does not automatically prove the property.
