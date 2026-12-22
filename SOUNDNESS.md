# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The queue behaves as a list of pairs, each of an item and its priority.** A contract sees a queue as that list, in
the order of the map inside: a new item goes to the end, and one that goes out leaves its place to the last pair. No
two items are equal. `push` puts a new item at the end, or gives a known one the new priority and gives back the old;
`change_priority`, `push_increase` and `push_decrease` change one priority and nothing else; `remove` takes out the
pair of the item and gives it back; `get`, `get_priority` and `contains` find the pair of an item. This holds for every
type of item and priority, every hash function and every sequence of calls. The contracts are in
[`lib.rt`](priority_queue/src/lib.rt), and their words in [`specs/Lib.antt`](priority_queue/specs/Lib.antt).

**`pop` and `peek` give a pair with the greatest priority.** No pair in the queue has a greater priority than the one
that `peek` shows, or than the one that `pop` takes out, and `pop` leaves the list without it. On an empty queue both
give nothing. This holds for any `Ord` of the priorities that is a total order, as `Ord` promises.

**The queue is sound after every call.** Inside, the heap holds the index of each pair once, the second list gives the
place of each index in the heap, and no pair in the heap has a greater priority than its parent. Each function that
changes the queue keeps all three.

**They don't panic, and always end.** Running out of memory ends the program. The proof assumes that the destructors
and the `Hash`, `Eq` and `Ord` of your types end and don't panic.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the queue needs its own build, and gets its own proof.

## What is only tested

| Part | Test |
|:--|:--|
| That it gives the same answers as the Rust crate 2.7.0 | The vector test, with the cases in [README.md](README.md#tests). The contracts say nothing of the crate |
| Which of two pairs of equal priority `pop` and `peek` give | The proof says that it has the greatest priority. The test shows that it is the one that the crate gives, since the heap moves as the crate's does |
| The benchmark program | It is built and proved like the others, and its times are measured |

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? `push`, `pop` and `change_priority` should take time in the logarithm of the size | [Benchmarks](README.md#benchmarks), and nothing is proved |
| How much memory does it use? | Nothing |
| Are pairs dropped as soon as they go, and once? | Nothing |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
