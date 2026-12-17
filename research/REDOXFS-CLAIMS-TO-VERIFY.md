# 🌈 RedoxFS and Performance Claims to Verify

## 🌈 Purpose

The originating discussion included a Google AI-generated summary of RedoxFS and its performance relative to ext4. This document preserves the claims as research leads while explicitly preventing them from becoming accepted facts without verification.

## 🌈 Claims in the supplied summary

The summary claimed that RedoxFS:
- is the default filesystem for Redox OS;
- is inspired by ZFS and designed for a microkernel;
- uses CoW and checksums;
- has transparent encryption;
- works on Redox and Linux through FUSE;
- supports file/directory sizes up to 193 TiB and up to four billion files per volume.

It also claimed:
- RedoxFS is significantly slower than ext4;
- 2026 optimizations included a 3.6x faster inode cache and new record sizes for large files;
- CoW/checksum overhead contributes to the performance gap;
- userspace filesystem services and microkernel IPC/context switches contribute to overhead;
- ext4 benefits from maturity and kernel-space integration.

**None of these numerical limits, recent optimization claims or performance conclusions are accepted as verified by this document.** Verify exact code revision, docs, tests, benchmark hardware, workload, durability settings and measurement methodology.

## 🌈 Source leads supplied in the conversation

- RedoxFS repository: https://github.com/redox-os/redoxfs
- RedoxFS book: https://doc.redox-os.org/book/redoxfs.html
- Phoronix Redox I/O item: https://www.phoronix.com/news/Redox-OS-Faster-IO
- Redox monthly development item: https://daily.dev/posts/this-month-in-redox-kxksov76v
- Redox news page: https://www.redox-os.org/news/this-month-240229/
- The supplied summary also linked several YouTube videos and general filesystem comparison articles. Treat those as secondary leads, not authoritative evidence.

## 🌈 Required verification

1. Pin the RedoxFS commit and inspect its actual on-disk format and feature implementation.
2. Verify file-size, directory-size and object-count limits from constants, format fields, documentation and tests.
3. Determine exactly what "encryption support" means: available code, key management, enabled-by-default behavior, coverage and limitations.
4. Distinguish the Redox-native driver/server path from Linux FUSE operation.
5. Verify the reported inode-cache optimization, its exact commit/PR, benchmark, baseline and workload.
6. Verify changes to record/extent sizes and explain which large-file path they affect.
7. Identify the exact benchmarks behind "slower than ext4".
8. Record CPU, storage, OS/kernel, filesystem revision, cache state, durability settings, workload and variance.
9. Separate the cost of CoW, checksums, allocator/index design, cache behavior, implementation maturity, VFS, IPC, scheduling and block driver.
10. Compare Redox-native operation, RedoxFS on Linux/FUSE and ext4 on Linux as separate experiments. Do not compare an IPC/FUSE path with a kernel-native path and attribute the entire difference to CoW.

## 🌈 AFFS lessons to investigate, not assume

- CoW can have workload-dependent write amplification and metadata costs; it must remain optional in AFFS.
- Checksums have CPU and I/O costs but also provide integrity benefits. Evaluate metadata and data checksums separately.
- Userspace/IPC isolation has trade-offs; batching and shared-memory transfer may change results.
- Mature ext4 is a useful baseline, but comparisons need equal durability guarantees and equivalent operation paths.
- RedoxFS is a valuable Rust design reference; it is not a ready-made AFFS architecture.

## 🌈 Evidence standard

A final report must cite exact commit SHAs, source paths/lines, tests, benchmark scripts and raw results. Mark each supplied claim CONFIRMED, PARTIAL, UNKNOWN or NOT SUPPORTED. Never repeat the 3.6x figure or the stated size/object limits as facts without such evidence.
