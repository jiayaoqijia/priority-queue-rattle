# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `priority-queue`

Copyright (c) Gianmarco Garrisi and its other authors, under the
[GNU Lesser General Public License, version 3 or later](licenses/priority-queue/LGPL-3.0-or-later.txt) or the
[Mozilla Public License 2.0](licenses/priority-queue/MPL-2.0.txt), at your choice. This port takes it under the first,
which lets it be under version 3 of the GPL. Its [repository](https://github.com/garro95/priority-queue) lists who
wrote it. This is an altered version of its design, and not the original.

| Files | Follow |
|:--|:--|
| `priority_queue/src/lib.rt` | The interface of version 2.7.0 of its `PriorityQueue`, in its `src/priority_queue/mod.rs`: the names, the signatures and what each function does |
| `priority_queue/src/heap.rt` | Its heap of indices into an `IndexMap`, with the index of each pair in the heap beside it (`heap` and `qp`, in its `src/store.rs` and `src/priority_queue/mod.rs`): how a pair moves up and down, and how one is taken out |

The code is written anew, and has no `unsafe`. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## indexmap-rattle

The package `indexmap` is [indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle/tree/080bc433f690e83b175b4f39f12563bd1819e14d),
by the same author and under the same license, copied whole with its proofs at commit `080bc43`. It follows the Rust
crate `indexmap` 2.15.0, under the [Apache License 2.0](licenses/indexmap/LICENSE-APACHE) or the
[MIT license](licenses/indexmap/LICENSE-MIT). The benchmark and the vector test follow those of slotmap-rattle and
hashbrown-rattle.

## Rattle's lemmas about heaps

Some lemmas in [`priority_queue/proofs/Heaps.antt`](priority_queue/proofs/Heaps.antt) are copied, some of them
changed, from Rattle's `library/std/proofs/Collections/Heap.antt` at commit `3237c1496`: `at_swapped`, `raised`,
`settled`, `lowered`, `below_root`, `root_is_greatest` and `appended`. They are Copyright 2026 Anthropic PBC, under the
[Apache License 2.0](licenses/rattle/LICENSE), and the file says so.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
