# 🌈 Compatibility and Optical Media

## 🌈 Compatibility dimensions
Track API compatibility, semantic compatibility, on-disk format compatibility, import/export compatibility and operational compatibility with tools/devices/readers. Similar behavior does not make AFFS format-compatible with another filesystem.

## 🌈 POSIX and ext4
Study inode/object semantics, extents, allocation, directory indexes, journaling/ordering, fsync, ACLs, xattrs, quotas, maintenance and recovery. Define the POSIX contract. A FUSE prototype does not automatically imply full Linux VFS semantics.

## 🌈 Windows and NTFS
Study both Linux kernel NTFS3 and NTFS-3G userspace/FUSE; they are distinct implementations. Research MFT records, attributes, alternate data streams, sparse/compressed files, hard links, reparse points, ACL/security descriptors, case/Unicode rules, log replay, timestamps and Windows-specific behavior.

AFFS may expose NTFS-like semantics but must not identify its native volume as NTFS.

## 🌈 exFAT and removable media
Study allocation bitmap, clusters, directory entry sets, names, dirty/repair behavior, large files and consumer-device interoperability.

An AFFS Removable profile is not an exFAT volume. Devices requiring exFAT need genuine exFAT formatting/export or a separate exFAT volume.

## 🌈 UFS
Study exact BSD UFS/FFS variants, including FreeBSD UFS1/UFS2 and soft-updates/journaling behavior. Record exact OS and variant. Investigate inode/cylinder-group layout, locality, snapshots, quotas, fsck and failure behavior.

## 🌈 UDF references
Study Linux UDF at Linux fs/udf, FreeBSD UDF at freebsd-src/sys/fs/udf, ECMA-167 / ISO 13346, OSTA material and media-specific requirements.

The discussion called out the BSD UDF implementation as a potentially fuller write-capable reference. Agents must verify actual write paths, operations, revisions, mount restrictions, media constraints and tests. Do not repeat a broad write-support claim without source-level evidence.

## 🌈 Optical media is not uniform
Distinguish pressed/read-only media, write-once, rewritable media, sequential/session recording, random-access packet modes and drive-specific constraints. Study BD-ROM, BD-R and BD-RE separately. Do not assume every Blu-ray is append-only or every rewritable disc behaves like an SSD.

Potential behavior: deletion creates a tombstone or new namespace generation; append-oriented writes are selected where required; reclamation may be impossible on write-once media; snapshots may map to immutable generations/session manifests.

## 🌈 Three optical modes
1. **Native AFFS Optical:** AFFS-specific representation for AFFS-aware readers.
2. **AFFS/UDF Interoperable:** genuinely conforms to the required UDF revision/profile so ordinary UDF readers can use it. AFFS-only semantics must be represented safely or omitted from the interoperable view.
3. **UDF Export:** exports an AFFS generation to a conventional UDF image/disc layout, documenting metadata loss.

"UDF-like" does not mean "UDF-compatible".

## 🌈 AFFS metadata on UDF
Checksums, versions and retention records cannot be assumed to be understood by standard UDF readers. Study permitted metadata mechanisms. Sidecar manifests may aid verification but are not automatically enforced by ordinary readers. Extra metadata must not invalidate the UDF namespace.

## 🌈 Interoperability contract
For every import/export path document preserved, transformed and dropped information; names/case collisions; streams; ACLs; sparse/compressed data; timestamp precision; size limits; interruption behavior; and whether output is genuinely standards-conformant. Never silently lose metadata.
