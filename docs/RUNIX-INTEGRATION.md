# 🌈 Possible Future Runix Integration

**Status:** deferred possibility, not the current AFFS platform target.

## 🌈 Historical context

Runix was an earlier integration direction because its adaptive-capabilities philosophy was conceptually related to AFFS. The original proposal considered both a userspace service over Runix IPC and a kernel-native path.

On 2026-12-17, the platform direction changed: AFFS will begin in the RedoxOS ecosystem. Runix does not exist as an available target for this first implementation path and must not shape current core contracts.

## 🌈 Preserve the adapter boundary

If Runix becomes a real target later, it may receive a separate adapter around the same AFFS logical semantics and on-disk format. That work must begin with inspection of actual VFS, IPC, block I/O, memory ownership, async I/O, scheduler/locking and Rust contracts.

Do not invent Runix APIs. Do not create Runix abstractions inside AFFS core in anticipation of an unverified platform.

## 🌈 Possible future execution modes

A future userspace service or kernel-native adapter can be evaluated only when Runix source and contracts are available. Compare isolation, fault containment, I/O batching, memory ownership, performance, kernel trusted-computing-base impact and maintenance costs.

No implementation order, ABI, crate dependency or compatibility promise is established by this document.
