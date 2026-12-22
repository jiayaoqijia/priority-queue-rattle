---
name: priority-queue-rattle
description: "Use priority-queue-rattle, a proved priority queue for Rattle, as in the Rust crate `priority-queue`: items with priorities, where `pop` and `peek` give a pair with the greatest priority, and the priority of an item can change while it is in the queue. Use when Rattle code (.rt files) needs a queue of jobs, events or nodes whose priorities change (as in Dijkstra's algorithm), when porting Rust code that uses `priority-queue`, or when a proof has to say which pair comes out."
license: GPL-3.0-only
---

# priority-queue-rattle

A `PriorityQueue<I, P>` holds items, each with a priority, and no two items equal. `pop` takes out an item with the
greatest priority, and `change_priority` gives an item a new one in place. Inside are an `IndexMap` from items to
priorities and a heap of its indices. The contracts are proved, and they say what each call does to the list of pairs,
so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `priority-queue-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/priority-queue-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "priority_queue_rattle")
   local_path_override(module_name = "priority_queue_rattle", path = "../priority-queue-rattle")
   ```

3. Add `"@priority_queue_rattle//priority_queue"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract that is proved with this library's contracts. Copy from
it, since every build of the library checks it.

## Call it

```rattle
use priority_queue::PriorityQueue;

let mut jobs: PriorityQueue<u64, u32> = PriorityQueue::new();
jobs.push(1, 20);                        // None: a new item
jobs.push(1, 45);                        // Some(20): a known item gets the new priority
jobs.change_priority(&1, 90);            // Some(45), or None if the item isn't in
let top = jobs.peek();                   // Some((&item, &priority)) with the greatest priority
let next = jobs.pop();                   // takes it out
let gone = jobs.remove(&1);              // Some((item, priority)) if it was in
```

There are also `with_capacity`, `with_hasher`, `len`, `is_empty`, `iter` (in the order of the map), `get`,
`get_priority`, `contains`, `push_increase`, `push_decrease` and `clear`. The hasher is `FoldState` unless you choose
one. Missing are `iter_mut`, `get_mut`, `peek_mut`, `change_priority_by`, `into_sorted_vec`, `into_vec`, `drain`,
`retain`, `extract_if`, `pop_if`, `append`, `extend`, `capacity`, `reserve`, `shrink_to_fit` and
`DoublePriorityQueue`.

- **Ties**: of two items with equal priorities, the one that comes out first is the one that the crate's heap gives.
  The proof only says that it has the greatest priority.
- **The order of the map**: a new item goes to the end, and an item that goes leaves its place to the last one, as
  `IndexMap::swap_remove` does. `iter` shows that order.

## Prove with it

A contract sees a queue as a `List (I × P)`, the pairs in the order of the map. The words are in
`Rattle.priority_queue.specs`:

| Word | Meaning |
|:--|:--|
| `Pops cmp old result new` | What `pop` did: nothing from an empty list, or a pair with the greatest priority, at some index `i`, and `new ≡ swapped_out i old` |
| `Peeks cmp pairs result` | What `peek` showed: nothing for an empty list, or a pair of the list with the greatest priority |
| `by_priority cmp` | The order of pairs by their priorities, for `binary_heap.IsGreatest` |
| `inserted eq item priority pairs` | The list after `push`: a known item keeps its place and gets the priority, a new one goes to the end |
| `find test pairs`, `place test (keys pairs)` | The pair of the first item that passes the test, and its index |
| `with_value i priority pairs` | The pair at `i` with a new priority |
| `swapped_out i pairs` | The pair at `i` goes, and the last one takes its place |

After `queue.pop()` the fact is `known.pop.ensures.value`. After `queue.push(item, p)` it is
`known.push.ensures.value` (the old priority) and `.after` (the new list).

The default tactic often needs nothing more. This function in [`example`](../../example) is proved without one line of
proof:

```rattle
pub fn alone(job: u64, priority: u32) -> Option<(u64, u32)>
    ensures { result ≡ Some (job, priority) }
{
    let mut queue: PriorityQueue<u64, u32> = PriorityQueue::new();
    queue.push(job, priority);
    queue.pop()
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a while.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
