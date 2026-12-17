# 🌈 AFFS Project Charter

## 🌈 Identity
- **Name:** Adaptive Future-proof FileSystem (AFFS)
- **Language:** Rust
- **Type:** new filesystem designed from first principles
- **Related OS project:** Runix
- **Initial development direction:** userspace, with Linux FUSE as a practical development/test adapter
- **Long-term integration:** Runix userspace service over IPC and Runix kernel-native integration

AFFS is not an ext4, NTFS, UDF or ZFS wrapper. It should have its own logical model and eventually its own native on-disk format.

## 🌈 Vision
Build a filesystem that adapts storage behavior to workload, medium, platform and administrator policy. Offer a simple, low-overhead mode for ordinary desktop use and advanced capabilities where they provide measurable value.

The guiding philosophy is **adaptive capabilities**, shared conceptually with Runix: Runix exposes system-level capabilities; AFFS exposes storage capabilities and selects compatible strategies.

## 🌈 Intended use cases
Desktop/workstation HDD and SSD storage; flash and removable media; large files and directories; archives and backups; deleted-file recovery; optional snapshots/version history; CD/DVD/Blu-ray; Runix IPC or kernel-native operation; Linux userspace/FUSE development.

## 🌈 Goals
- Ordinary filesystem operations: create, open, read, write, truncate, rename, unlink, mkdir, rmdir, enumeration, metadata queries, synchronization and recovery.
- Multiple strategies where justified: in-place, journaled, CoW, append-oriented, log-structured and hybrid.
- Delayed reclamation of deleted content, separately accounted from unused capacity.
- Optional integrity, history, compression, encryption and storage capabilities.
- POSIX/Windows/removable/optical interoperability through specified adapters, translators or conforming representations.
- Consistent logical and on-disk semantics across Runix execution modes.

## 🌈 Non-goals for the first implementation
Do not initially replace every filesystem, implement every compatibility behavior, start with a kernel driver, build RAID/distributed storage, implement all advanced features, promise physical undelete on flash, claim UDF conformance from an inspired layout, compare unmatched benchmarks or copy upstream source as a shortcut.

## 🌈 First meaningful success
A small, auditable, testable format and read-only parser that can format a disposable image, validate its superblock, traverse minimal metadata, enumerate/read valid objects, reject malformed/unsupported images and pass parser fuzzing.

Write support follows a reviewed transaction and recovery design. Never use an experimental AFFS volume as the sole copy of important data.
