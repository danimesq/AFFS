# 🌈 AFFS RedoxOS Integration

**Status:** approved platform direction; integration design proposal only. No AFFS Scheme daemon or disk format is implemented.

## 🌈 Decision and boundary

RedoxOS is AFFS's first integration target. The initial adapter is a **userspace Scheme service**. AFFS core remains platform-independent and must not depend on Redox path types, Scheme packet types, kernel internals or Redox-only synchronization primitives.

The first end-to-end prototype should use an in-memory storage backend. This validates the Scheme boundary and filesystem semantics without deciding the persistent format or risking real data.

Candidate workspace boundaries:
- **affs-core:** logical objects, namespace rules, operations and transaction semantics.
- **affs-block:** storage-device contract and test backends, only when its scope is justified.
- **affs-redox:** userspace Scheme adapter and Redox-specific caller/FD/error translation.
- **affs-testkit:** shared traces, fault injection and adapter conformance helpers.

These are candidate names, not existing crates or approved public APIs.

## 🌈 Why a userspace Scheme service

Redox routes file operations through Scheme interfaces. A userspace Scheme provider receives requests from the kernel and responds through a scheme socket. This permits AFFS to be tested as a separate service without adding AFFS code to the kernel.

The adapter still has security-sensitive responsibilities. It must understand caller identity, namespaces, handle lifetime, descriptor transfer, cancellation/detach behavior and error translation. Userspace does not automatically mean unprivileged or isolated.

## 🌈 What the current sources show

The pinned Redox Book explains the root scheme, scheme creation, event handling, request packets, handle IDs and namespaces. The current kernel source defines userspace scheme request dispatch and kernel-side FD mapping. See the pinned sources in the platform audit.

The pinned RedoxFS adapter is a useful implementation reference:
- It registers a synchronous Scheme implementation using the current redox-scheme API.
- Its request loop distinguishes calls, descriptor-transfer requests, close events and detach events.
- It maps provider-side resource handles to file/directory resources.
- It uses caller context and a proc-credentials capability for permission-sensitive operations.
- It exposes operations such as read/write, stat/statvfs, fsync, truncate, timestamp changes, directory enumeration, mmap and munmap.
- It calls async filesystem/storage code from a synchronous Scheme handler using block_on in the inspected revision.

This is a study reference, not an instruction to copy RedoxFS code or its exact API design.

## 🌈 First prototype sequence

1. **Contract study:** pin the exact kernel, Book, redox-scheme, redox-syscall and RedoxFS revisions used by the selected Redox image. Record actual APIs and feature gates.
2. **Memory-backed Scheme spike:** register the userspace Scheme and implement a deliberately small operation set over a volatile in-memory backend. No persistent format.
3. **Semantic contract tests:** open/close, read/write, seek/offset behavior, stat, getdents, create, mkdir, rename, unlink, permissions, credentials, links and error translation. Test unsupported operations explicitly.
4. **Handle and IPC tests:** duplicate and transferred descriptors, SendFd, close notifications, detach/cancellation, invalid/stale IDs, cross-scheme references, server shutdown and outstanding requests.
5. **Host image backend:** introduce a disposable file-backed image and deterministic short-write, I/O-error and crash injection. Do not call it durable until flush semantics are specified and verified.
6. **Redox storage integration:** inspect the actual block-device service and current Redox storage/ring APIs. Only then implement the real device adapter. Do not invent a path or assume RedoxFS's provider is the only option.
7. **Redox VM/QEMU validation:** boot the selected Redox image, mount the memory-backed and then disposable image-backed prototype, run the same operation traces and collect logs.
8. **Persistence and recovery:** only after the storage contract and commit model are reviewed, add persistent metadata and write transactions.

## 🌈 Adapter contract topics

- Mapping Scheme request opcodes and flags to AFFS operations.
- Caller PID/UID/GID and the authoritative source of credentials.
- Namespace visibility and capability acquisition/lifetime.
- Per-open resource handles versus kernel file descriptors.
- Duplication, SendFd/obtain_fd, close, detach and cancellation.
- Handle allocation, exhaustion, stale ID rejection and cleanup on server exit.
- Path parsing, scheme-qualified paths, relative paths and directory-relative operations.
- POSIX errors, partial reads/writes, stat metadata and directory iteration.
- mmap/fmap semantics and cache coherence, if supported.
- Sync/fsync semantics and their relationship to AFFS transaction commits.
- Blocking versus asynchronous Scheme APIs, scheduler interaction and backpressure.
- Batch I/O and shared-memory/ring buffers only after their ownership and failure contracts are understood.

## 🌈 Storage durability is a separate contract

RedoxFS demonstrates async block-oriented storage and batched writes, but the pinned Disk trait does not expose an explicit flush method. Its transaction code writes cached blocks and then writes a newer generation header. This source observation does not prove a RedoxFS durability bug: device or kernel guarantees may exist outside that trait. It does show that AFFS must not inherit an implicit persistence assumption.

AFFS must specify a device flush/barrier operation, errors, ordering and persistence domain. Filesystem transaction commit and caller-visible fsync must state what has become durable. Short writes and partial batches must be handled explicitly.

## 🌈 Performance and isolation

Measure the Scheme path separately from filesystem strategy and storage. At minimum measure operation latency distributions, syscall/Scheme round trips, payload sizes, copies, queue depth, batch size, context switches, cache state and device behavior. Compare equivalent durability settings.

Do not use existing RedoxFS-versus-ext4 claims as evidence about AFFS. Separate Redox native, Linux/FUSE and host filesystem runs.

## 🌈 Deferred targets

Linux FUSE may become a later development or compatibility adapter. Runix is not an initial target and must not shape the core API before a real Runix contract exists. A future adapter can be considered without changing AFFS logical semantics or making Runix a dependency.
