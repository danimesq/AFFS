# 🌈 AFFS Terminology

| Term | Meaning |
|---|---|
| AFFS | Adaptive Future-proof FileSystem |
| Capability | Named behavior/operation with a documented contract |
| Filesystem capability | AFFS feature, such as CoW or snapshots |
| Device capability | Storage guarantee/hint, such as flush, discard or write-once |
| Platform capability | OS/runtime service or guarantee, such as IPC or VFS |
| Profile | Human-facing policy bundle selecting compatible features/strategies |
| Strategy | Physical storage/write method implementing logical semantics |
| Object | Persistent entity with identity independent of path |
| Namespace entry | Name-to-object reference inside a directory |
| Extent | Contiguous range of storage blocks allocated or referenced |
| UNUSED | Capacity available for normal allocation |
| ALLOCATED | Capacity owned by live data/metadata or a valid reference |
| RECLAIMABLE | Deleted content retained until policy allows reclamation |
| PINNED | Retained content excluded from automatic reclamation |
| RESERVED | Capacity held for metadata, recovery or defined purposes |
| Tombstone | Logical record of deletion, potentially retaining recovery metadata |
| Deleted retention | Preserving the content state at deletion |
| Versioning | Preserving prior content states across modifications |
| Snapshot | Point-in-time view of a namespace/object graph |
| Logical recoverability | AFFS can reconstruct from retained metadata/content extents |
| Physical persistence | Underlying medium has not physically discarded/overwritten bits |
| UDF-like | Inspired by UDF; does not imply standards conformance |
| UDF-interoperable | Conforms to required UDF profile for independent readers |
| Required feature | Necessary to interpret or safely update a volume |
| Optional feature | May be absent without invalidating unrelated content |

Do not report retained/reclaimable capacity as ordinary free space. Report unused, retained and reserved bytes separately.
