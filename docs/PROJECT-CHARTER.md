# 🌈 AFFS Project Charter

## 🌈 Identity

- **Name:** Adaptive Future-proof FileSystem (AFFS)
- **Language:** Rust
- **Type:** new filesystem designed from first principles
- **Initial platform:** RedoxOS
- **Initial integration:** userspace Scheme service, first exercised with a memory-backed storage backend
- **Later candidates:** Linux userspace/FUSE; possible future Runix adapter if real source/contracts become available

AFFS is not an ext4, NTFS, UDF or ZFS wrapper. It should have its own logical model and eventually its own native on-disk format.

## 🌈 Vision

Build a filesystem that adapts storage behavior to workload, medium, platform and administrator policy. Offer a simple, low-overhead mode for ordinary desktop use and advanced capabilities where they provide measurable value.

The guiding philosophy is **adaptive capabilities**: AFFS exposes storage capabilities and selects compatible strategies. It is independent of any other operating system project.

## 🌈 Intended use cases

Desktop/workstation HDD and SSD storage; flash and removable media; large files and directories; archives and backups; deleted-file recovery; optional snapshots/version history; CD/DVD/Blu-ray; RedoxOS Scheme integration first; later Linux userspace/FUSE and other adapters if justified.

## 🌈 Goals

- Ordinary filesystem operations: create, open, read, write, truncate, rename, unlink, mkdir, rmdir, enumeration, metadata queries, synchronization and recovery.
- Multiple strategies where justified: in-place, journaled, CoW, append-oriented, log-structured and hybrid.
- Delayed reclamation of deleted content, separately accounted from unused capacity.
- Optional integrity, history, compression, encryption and storage capabilities.
- POSIX/Windows/removable/optical interoperability through specified adapters, translators or conforming representations.
- Platform-independent filesystem semantics with Redox-specific transport and caller-context translation at the adapter boundary.
- A storage contract that makes flush, ordering and durability guarantees explicit.

## 🌈 Non-goals for the first implementation

Do not initially replace every filesystem, implement every compatibility behavior, start with a kernel driver, build RAID/distributed storage, implement all advanced features, promise physical undelete on flash, claim UDF conformance from an inspired layout, compare unmatched benchmarks or copy upstream source as a shortcut.

## 🌈 First meaningful success

A memory-backed Redox Scheme prototype that validates the real request lifecycle and a small operation set, with host-side contract tests. This is an integration spike, not a persistent filesystem.

The next success is a read-only parser and inspector for a reviewed minimal image format. Write support follows a reviewed transaction, flush and recovery design. Never use an experimental AFFS volume as the sole copy of important data.
