// Copyright 2026 The priority-queue-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The queue of the Rust crate, for the benchmark.

pub type Queue = priority_queue::PriorityQueue<u64, u64>;

pub fn new() -> Queue {
    Queue::new()
}

pub fn push(q: &mut Queue, item: u64, priority: u64) -> Option<u64> {
    q.push(item, priority)
}

pub fn push_increase(q: &mut Queue, item: u64, priority: u64) -> Option<u64> {
    q.push_increase(item, priority)
}

pub fn push_decrease(q: &mut Queue, item: u64, priority: u64) -> Option<u64> {
    q.push_decrease(item, priority)
}

pub fn pop(q: &mut Queue) -> Option<(u64, u64)> {
    q.pop()
}

pub fn peek(q: &Queue) -> Option<(u64, u64)> {
    match q.peek() {
        Some((i, p)) => Some((*i, *p)),
        None => None,
    }
}

pub fn change_priority(q: &mut Queue, item: u64, priority: u64) -> Option<u64> {
    q.change_priority(&item, priority)
}

pub fn get_priority(q: &Queue, item: u64) -> Option<u64> {
    match q.get_priority(&item) {
        Some(p) => Some(*p),
        None => None,
    }
}

pub fn contains(q: &Queue, item: u64) -> bool {
    q.contains(&item)
}

pub fn remove(q: &mut Queue, item: u64) -> Option<(u64, u64)> {
    q.remove(&item)
}

pub fn len(q: &Queue) -> usize {
    q.len()
}

pub fn pairs(q: &Queue) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    for (i, p) in q.iter() {
        out.push((*i, *p));
    }
    out
}
