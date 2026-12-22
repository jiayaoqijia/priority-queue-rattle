<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">priority-queue-rattle</h1>

<p align="center">
  <strong>A priority queue whose items can change their priority, and whose top is proved to be the greatest</strong>
  <br />
  The Rust crate <a href="https://github.com/garro95/priority-queue"><code>priority-queue</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20priority--queue%202.7.0-102%2C898%20cases-blue" alt="tested against priority-queue 2.7.0: 102,898 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/garro95/priority-queue"><img src="https://img.shields.io/badge/port%20of-priority--queue-dea584?logo=rust&amp;logoColor=white" alt="port of: priority-queue" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Don't use items that an attacker picks:** the default hasher, `FoldState`, has a fixed seed, so many items can be
> made to collide, and the queue gets slow. **Only `PriorityQueue`:** `DoublePriorityQueue`, `iter_mut`, `get_mut`,
> `peek_mut`, `change_priority_by`, `into_sorted_vec`, `retain` and [others](#what-is-missing) are missing. **Tested,
> but not proved:** that it gives the same answers as the Rust crate, also which of two items of equal priority comes
> out first.

`priority-queue` is a heap of items with priorities, where an item can get a new priority while it is in the queue, as
Dijkstra's algorithm needs. Items are kept in an `IndexMap`, and the heap holds their indices. This is its
`PriorityQueue` in Rattle, on top of [indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle). The proofs show
that `pop` and `peek` give a pair with the greatest priority, and that every call does to the list of pairs what its
contract says, for every type of item and priority and every hash function.

```rust
use priority_queue::PriorityQueue;

let mut jobs: PriorityQueue<u64, u32> = PriorityQueue::new();
jobs.push(1, 20);
jobs.push(2, 50);
jobs.push(3, 10);
assert!(jobs.peek() == Some((&2, &50)));

assert!(jobs.change_priority(&3, 90) == Some(10));   // job 3 becomes urgent
assert!(jobs.pop() == Some((3, 90)));
assert!(jobs.push(1, 45) == Some(20));               // a known item gets the new priority
```

| Claim | Basis |
|:--|:--|
| `pop` and `peek` give a pair with the greatest priority. `push`, `change_priority`, `remove` and the others do to the list of pairs what their contracts say. Nothing panics or reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same answers as the Rust crate on 102,898 cases | **Tested** |
| `pop` takes 1.2 to 1.3 times as long as in the Rust crate, and the calls that look up an item less time | **Measured**, on one machine |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** [indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle), by the same author, is the map
inside, and has its own proofs. Rattle's standard library has a proved `BinaryHeap`, whose lemmas about heaps some
proofs here reuse, but whose items can't change their priority.

## Features

- **Proved for every `I` and `P`**: each function does what its contract says, for all inputs and not only for tested
  ones, and for any hash function.
- **The greatest comes first**: no pair in the queue has a greater priority than the one that `pop` takes out.
- **Priorities that change**: `change_priority`, `push_increase` and `push_decrease` move an item up or down in place.
- **The crate's heap**: an `IndexMap` of the pairs, a heap of their indices and the place of each in the heap, moved as
  the crate moves them, so that ties come out in the same order.
- **No `unsafe`**, and **every call ends** without a panic, if the `Hash`, `Eq`, `Ord` and destructors of your types
  end and don't panic.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, beside the `rattle` folder:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it: check every proof, run the example
git clone https://github.com/jiayaoqijia/priority-queue-rattle.git
cd priority-queue-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or later), and compare them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/priority_queue.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/priority_queue.txt
```

The first build also checks the proofs of Rattle's standard library, which takes a while. This library's own proofs
take a few minutes more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "priority_queue_rattle")
local_path_override(module_name = "priority_queue_rattle", path = "../priority-queue-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@priority_queue_rattle//priority_queue",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a
`PriorityQueue` as the list of its pairs, an item and its priority each, in the order of the map inside.
[`specs/Lib.antt`](priority_queue/specs/Lib.antt) says what each function does to it. This is what `pop` promises:

```
-- What `pop` takes out: a pair whose priority is the greatest, which leaves its place to the last.
abbrev pub Pops : (cmp : P → P → Ordering) (old : List (I × P)) → Option (I × P) → (new : List (I × P)) → Type 0
Pops _ old none new = (old ≡ []) × (new ≡ [])
Pops cmp old (some x) new =
    IsGreatest (by_priority cmp) old (some x) × ((i : ℕ) × (get_elem? old i ≡ some x) × (new ≡ swapped_out i old))
```

`IsGreatest` is the word of Rattle's own `BinaryHeap`: no pair of the list has a greater priority. Inside, the proofs
show that the queue is always a heap: each index of the map is in the heap once, the second list gives the place of
each in the heap, and no pair is greater than its parent there.

```mermaid
flowchart LR
    src["<b>priority_queue/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>priority_queue/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>priority_queue/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `pop` | A pair with the greatest priority, which leaves its place to the last pair; nothing from an empty queue |
| `peek` | A pair of the queue with the greatest priority; nothing for an empty queue |
| `push` | A new item goes to the end. A known one keeps its place and the old item, gets the new priority, and the old priority comes back |
| `push_increase`, `push_decrease` | As `push`, if the item is new or the new priority is greater, or less. Else nothing changes, and the new priority comes back |
| `change_priority` | The old priority of the item, if it is in, and the new one in its place |
| `remove` | The pair of the item, if it is in, and the last pair takes its place |
| `get`, `get_priority`, `contains` | The pair, the priority, and whether the item is in |
| `len`, `is_empty`, `iter`, `clear` | The number of pairs, whether there are none, the pairs in the order of the map, and an empty queue |
| `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher` | An empty queue |

Every call keeps the heap sound. Nothing overflows, and nothing reads outside its memory.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: [`lib.rt`](priority_queue/src/lib.rt) and [`specs/Lib.antt`](priority_queue/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.
- **Your `Ord`.** `pop` gives the greatest only if the order of the priorities is total, as `Ord` promises.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts say that pairs are dropped when they
go.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones, of `priority_queue` (the copied `indexmap` package has its own):

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 308 | 181 | 1,995 |

Most of the proof is about the heap: that the heap seen through the map is a heap of pairs, what a swap, a change of
one priority, a pair at the end or a pair taken out does to it, and that the two lists of places stay each other's
inverse. A reader can skip that, since the build checks it. The contracts and the specification have to be read.

## Design

The queue has three parts, as in the crate:

- **The map**, an `IndexMap<I, P>` from indexmap-rattle, holds the pairs. A new item goes to the end, and one that goes
  leaves its place to the last pair (`swap_remove_index`).
- **The heap**, a `Vec<usize>` of indices into the map, is a binary heap by the priorities of those pairs.
- **The places**, a `Vec<usize>` with the place in the heap of each index of the map.

```mermaid
flowchart LR
    m["<b>map</b><br/>0: (a, 20)<br/>1: (b, 50)<br/>2: (c, 10)"]
    h["<b>heap</b><br/>[1, 0, 2]"]
    q["<b>places</b><br/>[1, 0, 2]"]
    h -- "indices of" --> m
    q -- "place in the heap of each index" --> h
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class m,h,q part
```

`change_priority` writes the new priority into the map and then moves the item's place up, and then down. `pop` and
`remove` take the place out of the heap with a swap with the last one, and the pair out of the map with
`swap_remove_index`, and then fix the two lists of places for the pair that moved. The proofs see the heap through the
map, as a list of pairs, and use the lemmas of Rattle's `BinaryHeap` on it.

## API

| Part | `PriorityQueue<I, P, S>` |
|:--|:--|
| Create | `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher` |
| Size | `len`, `is_empty` |
| Add | `push`, `push_increase`, `push_decrease` |
| Change | `change_priority` |
| Find | `peek`, `get`, `get_priority`, `contains` |
| Remove | `pop`, `remove`, `clear` |
| All pairs | `iter` |

`S` is the hasher, `FoldState` from Rattle's standard library unless you choose one.

### What is missing

- **`DoublePriorityQueue`**, with its `pop_min` and `pop_max`.
- **Of the queue**: `iter_mut`, `get_mut`, `peek_mut`, `change_priority_by`, `into_sorted_vec`, `into_sorted_iter`,
  `into_vec`, `drain`, `retain`, `retain_mut`, `extract_if`, `pop_if`, `append`, `extend`, `capacity`, `reserve`,
  `reserve_exact`, `try_reserve`, `shrink_to_fit`, `for` over `&queue`, `Clone`, `Debug`, `PartialEq`, `FromIterator`
  and serde.

## Use it with an AI model

[`skills/priority-queue-rattle`](skills/priority-queue-rattle/SKILL.md) is a skill for Claude Code and other tools
that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/priority-queue-rattle
/plugin install priority-queue-rattle@priority-queue-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/priority-queue-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the open nodes of a shortest-path search in a priority queue, and prove that the node that comes out has the
> least distance.

## Layout

| Path | What it holds |
|:--|:--|
| [`priority_queue/src`](priority_queue/src) | The code, with its contracts: the queue, and the heap inside |
| [`priority_queue/specs`](priority_queue/specs) | The definitions that the contracts use |
| [`priority_queue/proofs`](priority_queue/proofs) | The proofs |
| [`indexmap`](indexmap) | The map, copied from indexmap-rattle with its proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares with it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 102,898 cases and compares each answer with that of the Rust crate 2.7.0, also the
order of the pairs in the map: 40,000 random calls of `push`, `pop`, `peek`, `change_priority`, `remove`, `get_priority`
and `contains` on 300 items with 60 priorities; 40,000 on 8 items with 3 priorities, so that ties come up all the time;
10,000 of `push_increase` and `push_decrease`, with `pop` between them; 12,798 steps of `pop` until 40 queues are
empty; and 100 walks with `iter`, compared in order. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>The proofs refused 11 of 17 planted bugs in a way that counts</b></summary>

Each bug changed one or a few lines of the code and kept its contracts. A refusal counts when the build leaves a
contract goal open, or when a proof stops at a value that the bug made wrong.

| Bug | Where | Refused by |
|:--|:--|:--|
| `peek` looks at the last place of the heap, not the first | peek | the proof of `peek`, over the place |
| `pop` sifts down from the second last place | pop | goal `heapify-requires-clause-under` |
| `pop` takes out the last place of the heap | pop | the proof of `pop`, over the place |
| A new item gets place 0 in the list of places | push | the proof of `push`, over the place |
| `push_increase` raises when the new priority is less | push_increase | goal `returns` |
| `change_priority` reads the heap for the list of places | change_priority | the proof of `change_priority`, over the list |
| `remove` skips the sift when the second last place goes | remove | goal `overflow_add-position` |
| `contains` says the opposite | contains | the proof of `contains`, over the answer |
| A pair moves up past a greater parent | the heap | goals `returns-clause-under` and `returns-clause-settled` |
| Of two places, the lesser is taken as the greater | the heap | goals `returns-clause-above_a` and `returns-clause-above_b` |
| Taking out a pair writes a wrong index into the heap | the heap | the proof of `remove_at`, over the index |

Six more are left out of the count. Four were refused where a proof names a step or a branch that the bug took away or
changed: `pop` that sifts only from three pairs on, `push` that doesn't move a known item down, a sift down that
forgets the right child, and a swap that leaves the list of places as it was (which also failed over a value). One
more, `push` that doesn't move a new item up, was refused because answers name goals that the bug took away. One,
`change_priority` that gives the new priority back, was refused before any proof, since the priority had been moved.

</details>

## Benchmarks

Nanoseconds for one step, with items and priorities of 8 bytes, and the lower the better. `Rust` is `priority-queue`
2.7.0, compiled by rustc 1.97 with LTO, and in the last column also with `-C target-feature=+avx2`, which Rattle always
assumes. Each uses its default hash function: `FoldState` here, and Rust's SipHash-1-3 in the crate. The priorities
are random.

With 1,000 items:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `push` into a new queue, for each item | **34.0** | 60.5 | 61.8 |
| `pop`, until the queue is empty, for each item | 133 | 114 | **113** |
| `change_priority` of a random item | **50.4** | 70.2 | 69.6 |
| `get_priority`, the item is there | **12.0** | 26.9 | 26.0 |
| `remove`, then `push` | 101 | 99.1 | **98.1** |

With 100,000 items:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `push` into a new queue, for each item | **73.4** | 131 | 119 |
| `pop`, until the queue is empty, for each item | 409 | 319 | **314** |
| `change_priority` of a random item | **127** | 167 | 174 |
| `get_priority`, the item is there | **18.9** | 47.0 | 48.4 |
| `remove`, then `push` | **208** | 223 | 223 |

With 1,000,000 items:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `push` into a new queue, for each item | **142** | 315 | 308 |
| `pop`, until the queue is empty, for each item | 1,728 | 1,502 | **1,501** |
| `change_priority` of a random item | **535** | 791 | 841 |
| `get_priority`, the item is there | **65.4** | 169 | 172 |
| `remove`, then `push` | **780** | 961 | 987 |

**Where it's slower.** `pop` takes 1.2 to 1.3 times as long as in the Rust crate, since each step down the heap
compares through the map and checks each index. The calls that look up an item take less time here, mostly because
`FoldState` hashes a `u64` faster than SipHash-1-3.

These are the best of five runs on a shared cloud machine, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `priority-queue` there.

### Which item comes out when two have the same priority?

The one that the crate gives, since the heap moves as the crate's does. The tests check that, and the proof says only
that it has the greatest priority.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //priority_queue:priority_queue.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/priority-queue-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

priority-queue-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the heap follow [`priority-queue`](https://github.com/garro95/priority-queue), which is under the
[LGPL 3.0 or later](licenses/priority-queue/LGPL-3.0-or-later.txt) or the [MPL 2.0](licenses/priority-queue/MPL-2.0.txt).
Its authors have no part in this port, which is an altered version and not the original. The pairs are kept by
[indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle), and some lemmas about heaps come from Rattle's
standard library. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
