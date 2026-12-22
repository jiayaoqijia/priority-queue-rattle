// Copyright 2026 The priority-queue-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. Priorities are often equal, so a line that
// matches says that both took out the same one of equal items, and so that both heaps were laid out alike.

use crate::map::{
    change_priority, contains, get_priority, len, new, pairs, peek, pop, push, push_decrease, push_increase, remove,
    Queue,
};

pub const GROUPS: usize = 5;

pub const NAMES: [&str; 5] = [
    "push, pop, change, remove",
    "few items, many ties",
    "push_increase, push_decrease",
    "pop until empty",
    "iteration",
];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn shown(value: Option<u64>) -> String {
    match value {
        Some(v) => format!("some {}", v),
        None => "none".to_string(),
    }
}

fn shown_pair(pair: Option<(u64, u64)>) -> String {
    match pair {
        Some((i, p)) => format!("some {} {}", i, p),
        None => "none".to_string(),
    }
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = Random { state: number as u64 + 1 };
    let mut out = Vec::new();
    match number {
        0 => changes(&mut random, &mut out, 40000, 300, 60),
        1 => changes(&mut random, &mut out, 40000, 8, 3),
        2 => raises(&mut random, &mut out),
        3 => drains(&mut random, &mut out),
        _ => iteration(&mut random, &mut out),
    }
    out
}

// One random call on the queue, with items below `items` and priorities below `priorities`, and the line it gives.
fn step(random: &mut Random, q: &mut Queue, items: u64, priorities: u64) -> String {
    let pick = random.below(16);
    let item = random.below(items);
    let priority = random.below(priorities);
    if pick < 6 {
        let old = push(q, item, priority);
        format!("push {} {} gives {} len {}", item, priority, shown(old), len(q))
    } else if pick < 9 {
        let top = pop(q);
        format!("pop gives {} len {}", shown_pair(top), len(q))
    } else if pick < 10 {
        format!("peek gives {}", shown_pair(peek(q)))
    } else if pick < 12 {
        let old = change_priority(q, item, priority);
        format!("change {} {} gives {} peek {}", item, priority, shown(old), shown_pair(peek(q)))
    } else if pick < 14 {
        let gone = remove(q, item);
        format!("remove {} gives {} len {}", item, shown_pair(gone), len(q))
    } else if pick < 15 {
        format!("priority {} gives {}", item, shown(get_priority(q, item)))
    } else {
        format!("contains {} gives {}", item, contains(q, item))
    }
}

fn changes(random: &mut Random, out: &mut Vec<String>, steps: usize, items: u64, priorities: u64) {
    let mut q = new();
    let mut i = 0;
    while i < steps {
        let line = step(random, &mut q, items, priorities);
        out.push(line);
        i += 1;
    }
}

fn raises(random: &mut Random, out: &mut Vec<String>) {
    let mut q = new();
    let mut i = 0;
    while i < 10000 {
        let item = random.below(40);
        let priority = random.below(30);
        let pick = random.below(4);
        if pick == 0 {
            let old = push_increase(&mut q, item, priority);
            out.push(format!("increase {} {} gives {} peek {}", item, priority, shown(old), shown_pair(peek(&q))));
        } else if pick == 1 {
            let old = push_decrease(&mut q, item, priority);
            out.push(format!("decrease {} {} gives {} peek {}", item, priority, shown(old), shown_pair(peek(&q))));
        } else if pick == 2 {
            let top = pop(&mut q);
            out.push(format!("pop gives {} len {}", shown_pair(top), len(&q)));
        } else {
            out.push(format!("priority {} gives {}", item, shown(get_priority(&q, item))));
        }
        i += 1;
    }
}

// Fills a queue, and takes everything out with `pop`: the order of the priorities, and of equal ones.
fn drains(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 40 {
        let mut q = new();
        let size = random.below(600);
        let spread = 1 + random.below(100);
        let mut i = 0;
        while i < size {
            let item = random.next() % 100000;
            let priority = random.below(spread);
            push(&mut q, item, priority);
            i += 1;
        }
        loop {
            let top = pop(&mut q);
            out.push(format!("round {} pop gives {}", round, shown_pair(top)));
            if top.is_none() {
                break;
            }
        }
        round += 1;
    }
}

// The pairs in the order of the map, after random calls.
fn iteration(random: &mut Random, out: &mut Vec<String>) {
    let mut case = 0;
    while case < 100 {
        let mut q = new();
        let steps = random.below(300);
        let mut i = 0;
        while i < steps {
            step(random, &mut q, 50, 20);
            i += 1;
        }
        let mut line = format!("case {}:", case);
        for (item, priority) in pairs(&q) {
            line.push_str(&format!(" {}={}", item, priority));
        }
        out.push(line);
        case += 1;
    }
}
