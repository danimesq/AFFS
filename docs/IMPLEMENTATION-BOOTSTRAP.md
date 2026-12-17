# 🌈 Rust implementation bootstrap

**Status:** experimental prototype. This workspace is not a persistent filesystem.

## Crates

- `affs-core`: platform-independent logical types and a volatile in-memory reference backend.
- `affs-redox`: provider-handle registry and lifecycle boundary. It deliberately does not bind to an unpinned Redox API.

## Implemented prototype surface

The memory backend currently exercises root directory creation, file/directory creation, lookup, metadata, open, read, write, rename within one directory, unlink, permission checks and open-unlinked lifetime. Provider-side handles are separate from client tokens; close and detach are one-shot cleanup paths.

## Explicit limitations

- No hard links, symlinks, cross-directory rename, ACLs, xattrs, mmap, getdents, SendFd, descriptor duplication or cancellation protocol yet.
- Permission checks are a deliberately small Unix-mode prototype, not a complete POSIX authorization implementation.
- The memory backend is volatile and does not model block geometry, short I/O, flush, FUA, journaling, crash recovery or persistence.
- No disk format, allocator, retention engine, CoW strategy or device backend is defined.
- `affs-redox` is a lifecycle seam, not yet a runnable Redox Scheme daemon.

## Redox/QEMU follow-up gate

Before adding the real Scheme socket loop, pin the exact Redox image, kernel, `redox-scheme` and `redox-syscall` versions. Verify the current Scheme trait, request variants, caller context, SendFd, OnClose, OnDetach, cancellation and namespace/capability setup against those sources. Then add the adapter and a QEMU smoke test using that exact image. Do not infer a successful Redox boot from host CI.

## Conventional storage profile

The ordinary storage profile is intended to use conventional allocation and in-place data writes. Journaling is a separate transaction/recovery mechanism and does not imply CoW. This workspace does not implement any of those persistent-storage behaviors yet. Define write ordering, commit point, flush/FUA contract, atomic-write assumptions and recovery semantics before claiming journal correctness.
