# Patch 05 — two descriptor heaps, so the title gets all 1,245,184 slots

Status: design only, not implemented. Written 2026-12-13 after the probes below.

## Why

The title asks for 1,245,184 shader-visible CBV/SRV/UAV slots. The host GPU will not
give more than 1,000,000 in one heap, and that is an *allocation* wall, not a nominal
tier wall:

```
crates/larp-gpu/examples/heap_size_probe.rs  (fresh budget, largest first)
  1,245,184 -> FAILED  E_OUTOFMEMORY (0x8007000E)
  1,250,000 -> FAILED
  1,300,000 -> FAILED
  1,500,000 -> FAILED
  2,097,152 -> FAILED
  1,000,000 -> OK (30 MB)
```

`device.rs:246` reports `ResourceBindingTier = 3` because the console has no cap; the
host cap lives in the driver's allocator, so raising the reported tier changes nothing.

Our reservations come out of that same 1,000,000:

```
descriptor/host.rs  SINGLES = 1<<17 (131,072)   STAGED = 1<<18 (262,144)
title_end(size) = size - 2 - singles() - staged()
                = 1,000,000 - 393,218 = 606,782      (before patch 6)
                = 1,000,000 -  98,306 = 901,694      (LARP_VIEW_SINGLES=32768, LARP_VIEW_STAGED=65536)
missing = 1,245,184 - title_end = 343,490 slots (27.6 % of what the title asks for)
```

The missing slots are why some draws are passed over: white/black rectangles and the
flat, untextured slabs that show in cutscenes.

Two heaps are allowed — the second probe binds both:

```
crates/larp-gpu/examples/two_heaps_probe.rs
  A 1,000,000 OK   B 1,000,000 OK   third 1,000,000 OK
  SetDescriptorHeaps([A, B]) accepted
  GPU handles A=0x5678A00110000  B=0x15678A00110000
```

So the plan is not "make the heap bigger"; it is "put the title's slots in two heaps and
teach the emitted code to pick the right one".

## What changes

### Host side (`crates/larp-gpu/src/descriptor/host.rs`, 5,489 lines)

1. `struct Heap` grows a second `ID3D12DescriptorHeap` plus its GPU handle; `set_heaps`
   binds `[A, B]`.
2. `title_end()` keeps returning the *total* number of title slots (now up to 2,000,000).
   With `LARP_TWO_HEAPS=1` the effective end becomes `2 * size - 2 - singles - staged`.
3. Allocation sites to touch (all currently assume one heap):
   - the title range allocator (`single`, `staged`, `title`) — 6 call sites found by
     `title_end(` in `host.rs` (L349, L512, L573, L1147, L2100, L2141)
   - the null/zero slots and the staged copies stay in heap A, below `singles()`.
4. A helper the rest of the crate uses instead of raw indices:

   ```rust
   #[inline]
   pub fn view_at(&self, idx: u32) -> (u32 /*heap*/, u32 /*slot*/) {
       if idx < self.capacity { (0, idx) } else { (1, idx - self.capacity) }
   }
   ```

### Emit side (`crates/larp-shader`)

The slot index is baked into the translated code today (`set_view_title_limit`), so this
is where the 40-minute re-translation comes from. Two ways, in order of preference:

- **A. index arithmetic in the shader** (preferred): emit `heap = idx >> 20`,
  `slot = idx & 0xFFFFF`, and two descriptor ranges in the root signature. One extra
  `if` per access, no extra descriptors.
- **B. duplicated table**: emit two tables and select at bind time. Cheaper per access,
  double the root signature work.

Acceptance for either: `descriptor capacity is insufficient … missing=0` in the log, and
`Streaming: draws passed over` stays at 0 for a full cutscene.

### Switch

`LARP_TWO_HEAPS` (default off). On: two heaps, `title_end` doubles. Off: exactly today's
behaviour. The switch must be part of the shader identity, the same way
`LARP_VIEW_SINGLES`/`LARP_VIEW_STAGED` already are (`manifest.rs:77`
`RUNTIME_ONLY_PREFIXES` deliberately does **not** include them, because changing them
changes the emitted bytes).

## Cost and order of work

- The change itself: 3–6 hours, mostly `host.rs` bookkeeping plus the emit rewrite.
- Every iteration costs a **40-minute re-translation** of ~83,000 pipelines, and every
  rebuild invalidates the warm manifest (`make.rs` now saves it right after the warm
  pass, so a normal run no longer pays the 83k description pass).
- It does **not** fix mission progression. The blocker there is the missing cinematic
  camera HLE (see `patches-06-cinematic-camera.md`). Do that first.

## Rollback

Delete `LARP_TWO_HEAPS` from the environment. No data on disk depends on it beyond the
pipeline blobs, which are keyed by the emitted bytes and simply re-made once.
