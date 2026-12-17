# 🌈 RedoxOS Platform and Scheme Audit for AFFS

**Retrieved:** 2026-12-17  
**Purpose:** record source-backed integration findings, risks and follow-up questions.  
**Scope:** public Redox kernel mirror, Redox Book, Redox build-system mirror and RedoxFS source at the pinned commits below. This is a focused architecture audit, not a complete kernel security review.

## 🌈 Pinned sources

| Component | Revision | Relevant paths |
|---|---|---|
| Redox kernel public GitHub mirror | 481e098554e05b4c0af618bfbf42b84d03f6ebfe (2026-12-16) | src/scheme/mod.rs; src/scheme/user.rs; src/syscall/fs.rs |
| Redox Book | 855911332072f0a478fc9abb2be57d2b446fcf21 (2026-12-17) | src/scheme-operation.md; src/user-space.md; src/schemes.md |
| Redox build system | fb2aef67088b9358847a0a612d009d2c5e79adec (2026-12-17) | recipes/core/kernel/recipe.toml; recipes/core/redoxfs/recipe.toml; README.md |
| RedoxFS public GitHub mirror | 581378a4d6f4e2750478c1d010a65cdaca24cf03 (2026-12-03) | Cargo.toml; src/lib.rs; src/disk/mod.rs; src/disk/ring.rs; src/transaction.rs; src/mount/redox/mod.rs; src/mount/redox/scheme.rs; src/mount/redox/resource.rs; .gitlab-ci.yml; test.sh; fuzz/ |

The Redox build-system recipe points to GitLab upstream repositories for kernel and RedoxFS. The code SHAs above were inspected through public GitHub mirrors; verify the corresponding GitLab refs before any dependency pin or binary reproducibility claim.

## 🌈 Redox Scheme model

**CONFIRMED:** the Redox Book describes a kernel Scheme and a userspace Scheme provider. A userspace provider creates a named service through the root scheme, receives request packets and responds through the Scheme channel. The kernel maps client file descriptors to provider-side handles.

**CONFIRMED:** the kernel's Scheme subsystem documents Scheme as the primitive for filesystem syscalls. The kernel validates paths and descriptors before dispatching operations. The userspace path is not a normal in-process Rust trait call from the client; it is a kernel-mediated request/response boundary.

**CONFIRMED:** the Book describes namespaces as controlling resource visibility. Its current text also describes capability-based security as an evolving direction. AFFS must verify the exact namespace/capability configuration in the target system build rather than assume a permanent security model.

**Implication for AFFS:** treat Scheme as an adapter protocol with explicit request translation, handle ownership, error handling and authorization. Do not place Scheme packet or Redox path types inside AFFS core.

## 🌈 Descriptor and lifecycle requirements

The kernel source has explicit file-operation dispatch and descriptor mapping. Its current user-scheme implementation has request state, wait/cancellation behavior and file-description references. The filesystem syscall source handles duplication, file operations and descriptor passing, including flags that affect whether descriptors are cloned, consumed or required to be exclusive.

The RedoxFS mount loop handles several request classes separately:
- normal Scheme calls;
- SendFd requests;
- OnClose events;
- OnDetach events.

The RedoxFS FileScheme maintains provider-side handles and removes them on close. It tracks open file references and notifies the filesystem when a node is no longer in use. Descriptor transfer obtains an FD and checks the destination directory and permissions.

**AFFS requirement:** model client FDs, provider handles, open objects and namespace links as distinct concepts. Test duplication, transfer, exclusive ownership, close, detach/cancellation, server termination and stale handles. Never rely on a one-open/one-close assumption or release an object solely because one provider handle disappeared.

## 🌈 Caller identity and authorization

The inspected RedoxFS scheme receives CallerCtx and opens a proc-credentials capability. It queries process credentials for some permission-sensitive operations. The Book documents namespace-based visibility and an ongoing move toward capabilities.

**AFFS requirement:** document which fields come from trusted kernel metadata and which require a capability query. Apply authorization to every operation, including path traversal, rename, unlink, link, ownership changes, descriptor transfer and metadata mutation. Do not accept caller-supplied UID/GID values as authority. Pre-open only necessary service resources, then use the target system's supported confinement mechanism after verifying its behavior.

This audit does not claim that Redox's security model is complete or that a Scheme daemon is automatically sandboxed.

## 🌈 RedoxFS integration findings

The inspected RedoxFS source identifies version 0.9.1 in Cargo.toml and provides Redox and Linux/FUSE build paths.

**CONFIRMED from source:**
- src/mount/redox/mod.rs creates a Socket, constructs FileScheme, registers a synchronous Scheme handler, and processes Call, SendFd, OnClose and OnDetach request kinds.
- src/mount/redox/scheme.rs implements SchemeSync and maintains provider-side handles for directory, file and external resources.
- The scheme forwards common operations including read/write, stat/statvfs, fsync, truncate, timestamp changes, directory enumeration, mmap and munmap to resource/filesystem functions.
- The adapter calls async filesystem methods through pollster::block_on in the inspected synchronous request path.
- A code comment in the mount loop says RedoxFS does not yet support asynchronous file I/O at the Scheme-operation layer.
- src/lib.rs supports a no_std configuration with alloc, while the inspected Redox mount adapter is gated behind std-related configuration.

**Implication:** asynchronous disk operations do not imply that the userspace Scheme request handler is asynchronous. AFFS should choose its Scheme model after checking the actual redox-scheme crate and scheduler semantics for the target image.

## 🌈 Storage I/O and persistence findings

At this revision, RedoxFS's Disk trait is block-indexed and exposes async unsafe read_at and write_at operations, a default write_at_batched operation, and a size query. The default batch implementation loops through write_at. The Redox-specific DiskRing backend uses shared memory, submission/completion queues and batched ring operations. File and memory backends are also present behind std-related configuration.

The inspected Disk trait does **not** expose an explicit flush method. In transaction.rs, the transaction sync path writes cached blocks through write_at_batched, then writes a newer generation header. The scheme's fsync path calls a resource sync operation which runs a filesystem transaction.

**UNKNOWN:** the complete persistence guarantee of this path across all supported devices and kernel drivers. The trait alone does not describe a flush/barrier guarantee, and this audit did not prove that no lower layer provides additional ordering or persistence guarantees.

**AFFS requirement:** define flush/barrier as part of its own storage contract, describe the persistence domain, distinguish transaction commit from durable commit, specify ordering between data/metadata and commit records, propagate flush failures, and test short/reordered/torn writes. Do not copy the RedoxFS Disk trait as-is.

## 🌈 Tests, fuzzing and license

The inspected RedoxFS repository contains unit/integration test paths, a fuzz workspace and a test script. Its GitLab CI defines Linux build/test jobs and Redox build/test jobs. These are evidence that test infrastructure exists, not proof that every behavior or failure mode is covered.

The pinned RedoxFS LICENSE file is MIT. AFFS has not selected its own license. Source reading does not grant permission to copy code; any future reuse needs explicit license and provenance review, including required notices.

## 🌈 Claims deliberately not promoted to facts

The RedoxFS README advertises CoW, data/metadata checksums, transparent encryption and large volume/file limits. Those are upstream project claims. This audit did not independently validate every feature, limit, security property or interoperability scenario. Historical performance claims comparing RedoxFS with ext4 remain unverified and must be reproduced with matched hardware, kernel, filesystem, mount options, workload, cache and durability settings.

## 🌈 First AFFS work items

1. Pin the actual Redox image's kernel, Book and redox-* crate versions.
2. Inspect current redox-scheme request/response types and examples from the same image revision.
3. Specify AFFS handle, FD transfer, close, detach and cancellation invariants.
4. Specify credentials, namespace and capability setup for the service.
5. Build a memory-backed Scheme spike before persistent storage.
6. Audit Redox block-provider and ring semantics before implementing a real backend.
7. Define and test explicit flush/commit/fsync behavior.
8. Compare Redox native, Linux/FUSE and host storage only after equivalent test conditions exist.

## 🌈 Source links

- [Redox kernel pinned commit](https://github.com/redox-os/kernel/tree/481e098554e05b4c0af618bfbf42b84d03f6ebfe)
- [Kernel Scheme implementation](https://github.com/redox-os/kernel/blob/481e098554e05b4c0af618bfbf42b84d03f6ebfe/src/scheme/mod.rs)
- [Kernel userspace Scheme implementation](https://github.com/redox-os/kernel/blob/481e098554e05b4c0af618bfbf42b84d03f6ebfe/src/scheme/user.rs)
- [Kernel filesystem syscalls](https://github.com/redox-os/kernel/blob/481e098554e05b4c0af618bfbf42b84d03f6ebfe/src/syscall/fs.rs)
- [Redox Book pinned commit](https://github.com/redox-os/book/tree/855911332072f0a478fc9abb2be57d2b446fcf21)
- [Scheme operation guide](https://github.com/redox-os/book/blob/855911332072f0a478fc9abb2be57d2b446fcf21/src/scheme-operation.md)
- [Userspace services guide](https://github.com/redox-os/book/blob/855911332072f0a478fc9abb2be57d2b446fcf21/src/user-space.md)
- [Redox build system pinned commit](https://github.com/redox-os/redox/tree/fb2aef67088b9358847a0a612d009d2c5e79adec)
- [RedoxFS pinned commit](https://github.com/redox-os/redoxfs/tree/581378a4d6f4e2750478c1d010a65cdaca24cf03)
- [RedoxFS Disk trait](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/disk/mod.rs)
- [RedoxFS transaction sync](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/transaction.rs)
- [RedoxFS Redox mount adapter](https://github.com/redox-os/redoxfs/blob/581378a4d6f4e2750478c1d010a65cdaca24cf03/src/mount/redox/mod.rs)
