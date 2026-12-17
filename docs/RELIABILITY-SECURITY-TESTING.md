# 🌈 Reliability, Security and Testing

## 🌈 Threat model
AFFS parses attacker-controlled persistent data. Treat every on-disk length, offset, count, extent, tree key, name and pointer as untrusted.

Threats include malformed metadata, overflow, out-of-range/overlapping extents, malicious directories, corrupt journals, concurrent races, crash/device removal, I/O errors, disk-full conditions, IPC server failure, authorization mistakes, key loss and silent corruption.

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

## 🌈 Rust safety
Prefer safe Rust. Localize and document unsafe blocks. Avoid unchecked struct casts over disk bytes. Use explicit endianness, checked slices, bounded parsing and validated allocation limits. Review FFI/platform boundaries and 32/64-bit assumptions.

Rust reduces memory-safety risks; it does not automatically prove transaction correctness, race freedom, cryptographic correctness or durability.

## 🌈 Crash consistency
Build a deterministic storage simulator that injects process termination, power loss, torn/short/reordered writes (within the device model), failed flushes, I/O errors, device removal, journal exhaustion and full data/metadata areas.

For every trace: execute a prefix of writes; interrupt at a persistence boundary; reopen; recover; validate invariants; compare with outcomes allowed by the durability contract.

Returning from write does not automatically mean durable persistence. Specify write, flush, fsync and commit semantics.

## 🌈 Test layers
Unit tests; property tests; model-based tests; differential tests only where semantics match; parser/recovery fuzzing; crash/fault injection; concurrency tests; FUSE/Runix integration; cross-adapter conformance; long-running soak tests; reproducible benchmarks.

Fuzz superblocks, feature tables, object records, directory indexes, extent maps, journal/log, retention metadata, snapshot/version references and compression/import parsers.

## 🌈 Model-based tests
Maintain a simple logical reference model for create, write, truncate, link, unlink, rename, mkdir, rmdir and restore. Run identical traces against model and AFFS; compare namespace, content, metadata, link counts and errors. Model allowed crash outcomes explicitly.

## 🌈 Performance methodology
Compare only with equivalent hardware/firmware, filesystem size/fullness, mount options, cache, durability, compression/checksum settings, workload and concurrency. Test small files, large sequential I/O, random I/O, metadata-heavy operations, directory scans, fsync-heavy patterns, concurrency and near-full volumes. Report latency distributions and variance. Benchmark profiles separately.

## 🌈 Security-sensitive capabilities
Encryption, secure erase, key rotation, deduplication and replication need dedicated design/review. Retention and secure deletion can conflict. Checksums detect accidental corruption but do not authenticate against an attacker without an authenticated construction and key model.

## 🌈 Release gate
No production-ready claim without written contracts, relevant tests, reproducible results, recovery evidence, documented unsupported cases and independent review. Agent confidence is not evidence.
