# 🌈 AFFS and Runix Integration

## 🌈 Shared philosophy
Runix and AFFS share adaptive capabilities:
- Runix exposes system-level execution, device, memory, IPC and kernel capabilities.
- AFFS exposes filesystem features, write strategies, integrity and retention capabilities.

Both negotiate through explicit contracts instead of hard-coded assumptions.

## 🌈 Userspace service over IPC
~~~text
Application
    |
Runix VFS / filesystem client
    |
IPC
    |
AFFS userspace server
    |
Block-device service
    |
Storage device
~~~
Benefits may include isolation, smaller kernel trusted computing base, failure containment, independent testing and clear IPC contracts.

Costs may include message overhead, context switches, copying/buffer sharing, scheduling, queueing, server lifecycle and retry complexity.

Do not assume IPC makes AFFS slow. Measure batching, shared-memory transfer and end-to-end latency.

## 🌈 Kernel-native integration
~~~text
Application
    |
Runix VFS
    |
AFFS kernel adapter
    |
Runix block layer
    |
Storage device
~~~
Potential benefits: shorter I/O path and direct VFS/block integration. Potential costs: larger kernel trusted computing base, strict allocation/locking rules, wider fault blast radius, kernel API maintenance and harder debugging.

This is a later target, not a reason to start in kernel space.

## 🌈 One semantic core, separate adapters
~~~text
              AFFS semantics/core
                  /        \
          IPC adapter    kernel adapter
                  \        /
              same disk format
              same invariants
              same recovery rules
~~~
The core should own format, namespace/object rules, transactions, allocator semantics and recovery as far as practical. Adapters own transport, VFS mapping, credentials, buffers, cancellation, block I/O and error translation.

The same source core may need different standard-library, allocator and synchronization boundaries across userspace/kernel builds. Do not promise one compiled crate can run everywhere before testing it.

## 🌈 Capability negotiation
Runix reports device/environment capabilities. AFFS selects a strategy that satisfies its own contract.

Candidate data: random/sequential I/O, flush/FUA semantics, atomic write guarantee, discard, geometry, write protection, zoned behavior, media type and optical recording/session constraints.

Unknown guarantees are treated conservatively. Reports identify source, scope, lifetime and confidence. Media changes invalidate stale assumptions. Fallback must not silently weaken selected durability.

Do not ask a device whether it supports AFFS CoW. CoW is implemented by AFFS using available storage operations.

## 🌈 Conformance and order
Userspace/IPC and kernel-native adapters run the same semantic and format tests. Feed identical traces/images through both and compare namespace, object identity, errors, durability and recovery.

Order: platform-independent model/core; Linux FUSE; Runix IPC after its real contracts are available; kernel-native adapter only when correctness and performance evidence justify it.

Inspect actual Runix VFS, IPC, block service, memory ownership, async I/O, scheduler/locking and Rust constraints. Do not invent Runix APIs.
