# 🌈 AFFS Filesystem Reference Corpus

## 🌈 Purpose

Study source code, documentation, specifications, tests, bug history and design rationale. This is a research library, not code to import. Prefer upstream repositories and pinned commits; do not vendor entire upstream projects without a concrete need.

## 🌈 Primary filesystem references

| System | Upstream | Main questions |
|---|---|---|
| ext4 | https://github.com/torvalds/linux/tree/master/fs/ext4 ; https://docs.kernel.org/filesystems/ext4/ | Inodes, extents, allocator, journaling, fsync, directories, recovery |
| Linux NTFS3 | https://github.com/torvalds/linux/tree/master/fs/ntfs3 ; https://docs.kernel.org/filesystems/ntfs3.html | MFT, attributes, streams, log replay, Windows semantics |
| NTFS-3G | https://github.com/tuxera/ntfs-3g | Userspace/FUSE design and differences from NTFS3 |
| Btrfs | https://github.com/torvalds/linux/tree/master/fs/btrfs ; https://btrfs.readthedocs.io/ | CoW trees, snapshots, checksums, references, scrub, recovery |
| OpenZFS | https://github.com/openzfs/zfs ; https://openzfs.github.io/openzfs-docs/ | Transaction groups, pools, CoW, checksums, snapshots, ARC |
| Linux UDF | https://github.com/torvalds/linux/tree/master/fs/udf | Structures, write paths, allocation, media/revision coverage |
| FreeBSD UDF | https://github.com/freebsd/freebsd-src/tree/main/sys/fs/udf | BSD implementation, write operations and revisions |
| RedoxFS | https://github.com/redox-os/redoxfs ; https://doc.redox-os.org/book/redoxfs.html | Rust architecture, format, CoW, checksums, encryption, recovery |
| F2FS | https://github.com/torvalds/linux/tree/master/fs/f2fs ; https://docs.kernel.org/filesystems/f2fs.html | NAND allocation, segments, checkpoints, cleaning/GC |
| exFAT | https://github.com/torvalds/linux/tree/master/fs/exfat | Allocation bitmap, directory entries, names, removable behavior |
| FreeBSD UFS/FFS | https://github.com/freebsd/freebsd-src/tree/main/sys/ufs | UFS1/UFS2, cylinder groups, soft updates, snapshots, fsck |
| NetBSD FFS/UFS | https://github.com/NetBSD/src/tree/trunk/sys/ufs | Variants, recovery and portability cross-checks |

## 🌈 Redox platform references

| Component | Repository/docs | Focus |
|---|---|---|
| Redox kernel public mirror | https://github.com/redox-os/kernel | Scheme dispatch, userspace request lifecycle, file descriptor mapping, namespace and syscall contracts |
| Redox Book | https://github.com/redox-os/book ; https://doc.redox-os.org/book/ | Scheme operation, user-space services, namespaces, service setup and APIs |
| Redox build system | https://github.com/redox-os/redox | Target image composition and the official kernel/RedoxFS source recipes |
| RedoxFS | https://github.com/redox-os/redoxfs | Real Rust filesystem and Scheme adapter reference |

Pinned initial audit revisions and source paths are in research/REDOX-PLATFORM-SCHEME-AUDIT.md. The Redox build recipes point to GitLab upstream repositories; verify mirror parity before pinning dependencies or asserting reproducible source provenance.

## 🌈 Additional candidates

Consider XFS, Bcachefs, NILFS2, EROFS, SquashFS, FAT/VFAT, ISO 9660/Rock Ridge/Joliet, HAMMER2, APFS and ReFS. Add a reference only when its relevance is explained. Read-only/immutable filesystems may inform archive design.

## 🌈 Pinning and evidence

Links are starting points and may move. Every task records repository URL, exact commit SHA, branch/tag, source paths, documentation version, retrieval date, license notices and test paths. Required material includes implementation, official docs, standards, tests, bug/security history, design-changing commits and benchmark details.

Evidence labels:
- **CONFIRMED:** pinned source/spec/test supports the claim.
- **PARTIAL:** true only for some revisions/modes/paths.
- **UNKNOWN:** not verified.
- **NOT SUPPORTED:** evidence indicates absence/rejection.

Do not convert AI summaries or search snippets into confirmed facts.

## 🌈 Specific cautions

NTFS3 and NTFS-3G differ. Linux and FreeBSD UDF may differ in write support/revisions. UFS reports identify variant/OS. F2FS informs flash algorithms but does not give AFFS direct control of NAND/FTL. exFAT interoperability is a format issue. Btrfs/ZFS features have dependencies and costs. RedoxFS benchmarks must isolate filesystem cost from OS, VFS, IPC, driver and workload effects. Redox's Scheme API evolves; pin the exact image and crate versions before implementing an adapter.

## 🌈 Bootstrap snapshot

On 2026-12-17, the repository and source tree were inspected. The Redox kernel GitHub mirror was at 481e098554e05b4c0af618bfbf42b84d03f6ebfe; the Redox Book at 855911332072f0a478fc9abb2be57d2b446fcf21; the Redox build-system mirror at fb2aef67088b9358847a0a612d009d2c5e79adec; and RedoxFS at 581378a4d6f4e2750478c1d010a65cdaca24cf03. The audit confirms those source snapshots and paths were accessible at retrieval time only, not complete feature coverage, compatibility, performance, license compatibility or quality.
