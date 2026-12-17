# 🌈 Reliability, Security and Testing

## 🌈 Threat model

AFFS parses attacker-controlled persistent data and accepts requests across platform boundaries. Treat every on-disk length, offset, count, extent, tree key, name and pointer as untrusted.

Threats include malformed metadata, overflow, out-of-range/overlapping extents, malicious directories, corrupt journals, concurrent races, crash/device removal, I/O errors, disk-full conditions, IPC server failure, descriptor confusion, authorization mistakes, key loss and silent corruption.

## 🌈 Correctness requirements

- Bounds-check every disk read/write.
- Use checked arithmetic for offsets, sizes and allocation math.
- Prevent invalid extent ownership/overlap.
- Keep namespace, object and link references consistent.
- Never allocate retained or pinned extents.
- Define transaction commit points.
- Reject unknown required/incompatible features.
- Make recovery repeatable.
- Preserve I/O/checksum errors.
- Validate structures as traversed; a valid superblock does not certify the whole volume.
- Do not confuse Scheme provider handles with client file descriptors or persistent object IDs.
- Define behavior on descriptor duplication, transfer, close, detach, cancellation and daemon termination.
- Authorize each operation using trusted caller identity and verified capability/namespace state.

## 🌈 Rust safety

Prefer safe Rust. Localize and document unsafe blocks. Avoid unchecked struct casts over disk bytes. Use explicit endianness, checked slices, bounded parsing and validated allocation limits. Review FFI/platform boundaries and 32/64-bit assumptions.

Rust reduces memory-safety risks; it does not automatically prove transaction correctness, race freedom, cryptographic correctness, IPC authorization or durability.

## 🌈 Crash consistency and persistence

Build a deterministic storage simulator that injects process termination, power loss, torn/short/reordered writes (within the device model), failed flushes, I/O errors, device removal, journal exhaustion and full data/metadata areas.

For every trace: execute a prefix of writes; interrupt at a persistence boundary; reopen; recover; validate invariants; compare with outcomes allowed by the durability contract.

Returning from write does not automatically mean durable persistence. Specify write, flush, fsync and commit semantics, including the device persistence domain and error propagation.

## 🌈 Redox Scheme integration tests

The first integration tests should use an in-memory backend and cover:
- Scheme registration, request/response and unsupported operations;
- open/close/read/write, stat, directory enumeration and offsets;
- path resolution, create, mkdir, rename, link and unlink;
- credentials, permissions, ownership and namespace visibility;
- descriptor duplication, SendFd/obtain_fd, close, detach and cancellation;
- invalid/stale provider handles and server shutdown with outstanding requests;
- partial operations and exact error translation;
- sync/fsync mapping to AFFS transaction and persistence contracts.

Test Linux/FUSE only as a later adapter and compare shared semantics, not platform-specific behavior that intentionally differs.

## 🌈 Model-based tests

Maintain a simple logical reference model for create, write, truncate, link, unlink, rename, mkdir, rmdir and restore. Run identical traces against model and AFFS; compare namespace, content, metadata, link counts and errors. Model allowed crash outcomes explicitly.

## 🌈 Test layers

Unit tests; property tests; model-based tests; differential tests only where semantics match; parser/recovery fuzzing; crash/fault injection; concurrency tests; Redox Scheme integration; later FUSE/cross-adapter conformance; long-running soak tests; reproducible benchmarks.

Fuzz superblocks, feature tables, object records, directory indexes, extent maps, journal/log, retention metadata, snapshot/version references, Scheme paths/flags and descriptor-lifecycle traces.

## 🌈 Performance methodology

Compare only with equivalent hardware/firmware, filesystem size/fullness, mount options, cache, durability, compression/checksum settings, workload and concurrency. Test small files, large sequential I/O, random I/O, metadata-heavy operations, directory scans, fsync-heavy patterns, concurrency and near-full volumes. Report latency distributions and variance. Benchmark profiles separately.

For Redox, isolate Scheme round trips, context switches, copies, queueing, block/ring behavior and filesystem strategy. Do not attribute all end-to-end differences to CoW or IPC without controlled experiments.

## 🌈 Security-sensitive capabilities

Encryption, secure erase, key rotation, deduplication and replication need dedicated design/review. Retention and secure deletion can conflict. Checksums detect accidental corruption but do not authenticate against an attacker without an authenticated construction and key model.

## 🌈 Release gate

No production-ready claim without written contracts, relevant tests, reproducible results, recovery evidence, documented unsupported cases and independent review. Agent confidence is not evidence.
