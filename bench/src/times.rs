// Copyright 2026 The priority-queue-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a priority queue. This file also compiles against the Rust crate `priority-queue`, with which it compares: see
// README.md.

use crate::map::{change_priority, get_priority, new, peek, pop, push, remove, Queue};
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", name, size, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const STEPS: usize = 2_000_000;

// A queue of the items 0 to size - 1, with random priorities.
fn full(size: usize) -> Queue {
    let mut q = new();
    let mut state: u64 = 20261223;
    for i in 0..size {
        state = next(state);
        push(&mut q, i as u64, state >> 40);
    }
    q
}

fn fill(size: usize) {
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(full(black_box(size)));
    }
    report("push, into a new queue", size, start, rounds * size);
}

fn drain(size: usize) {
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let mut nanos: u64 = 0;
    for _ in 0..rounds {
        let mut q = full(size);
        let start = Instant::now();
        loop {
            match pop(&mut q) {
                Some((item, _)) => sum = sum.wrapping_add(item),
                None => break,
            }
        }
        nanos += start.elapsed().as_nanos() as u64;
    }
    black_box(sum);
    let hundredths = nanos * 100 / (rounds * size) as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", "pop, until it is empty", size, hundredths / 100, hundredths % 100);
}

fn changes(size: usize) {
    let mut q = full(size);
    let mut state: u64 = 7;
    let start = Instant::now();
    for _ in 0..STEPS {
        state = next(state);
        let item = (state >> 33) % size as u64;
        black_box(change_priority(&mut q, black_box(item), state >> 40));
    }
    black_box(peek(&q));
    report("change_priority, a random item", size, start, STEPS);
}

fn looked(size: usize) {
    let q = full(size);
    let mut state: u64 = 9;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        state = next(state);
        if let Some(p) = get_priority(&q, black_box((state >> 33) % size as u64)) {
            sum = sum.wrapping_add(p);
        }
    }
    black_box(sum);
    report("get_priority, the item is there", size, start, STEPS);
}

fn churn(size: usize) {
    let mut q = full(size);
    let mut state: u64 = 11;
    let start = Instant::now();
    for _ in 0..STEPS {
        state = next(state);
        let item = (state >> 33) % size as u64;
        if let Some((i, p)) = remove(&mut q, black_box(item)) {
            push(&mut q, i, p ^ 1);
        }
    }
    black_box(peek(&q));
    report("remove, then push", size, start, STEPS);
}

pub fn all() {
    for size in [1000, 100_000, 1_000_000] {
        fill(size);
        drain(size);
        changes(size);
        looked(size);
        churn(size);
    }
}
