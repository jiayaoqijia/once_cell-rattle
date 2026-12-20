// Copyright 2026 The once_cell-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the cells. This file also compiles against the Rust crate `once_cell`, with which it compares: see README.md.

use once_cell::race::{OnceBool, OnceBox, OnceNonZeroUsize};
use once_cell::{sync, unsync};
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::time::Instant;

fn report(name: &str, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<44} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const STEPS: usize = 50_000_000;
const FILLS: usize = 5_000_000;

fn unsync_get() {
    let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
    let _ = cell.set(7);
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        if let Some(value) = black_box(&cell).get() {
            sum = sum.wrapping_add(*value);
        }
    }
    black_box(sum);
    report("unsync::OnceCell, get", start, STEPS);
}

fn unsync_get_or_init() {
    let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for i in 0..STEPS {
        sum = sum.wrapping_add(*black_box(&cell).get_or_init(|| i as u64 + 7));
    }
    black_box(sum);
    report("unsync::OnceCell, get_or_init", start, STEPS);
}

fn unsync_fill() {
    let mut sum: u64 = 0;
    let start = Instant::now();
    for i in 0..FILLS {
        let mut cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
        let _ = black_box(&cell).set(i as u64);
        sum = sum.wrapping_add(black_box(&mut cell).take().unwrap_or(0));
    }
    black_box(sum);
    report("unsync::OnceCell, new, set and take", start, FILLS);
}

fn unsync_lazy() {
    let lazy = unsync::Lazy::new(|| black_box(7u64));
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        sum = sum.wrapping_add(**black_box(&lazy));
    }
    black_box(sum);
    report("unsync::Lazy, deref", start, STEPS);
}

fn sync_get() {
    let cell: sync::OnceCell<u64> = sync::OnceCell::new();
    let _ = cell.set(7);
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        if let Some(value) = black_box(&cell).get() {
            sum = sum.wrapping_add(*value);
        }
    }
    black_box(sum);
    report("sync::OnceCell, get", start, STEPS);
}

fn sync_get_or_init() {
    let cell: sync::OnceCell<u64> = sync::OnceCell::new();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for i in 0..STEPS {
        sum = sum.wrapping_add(*black_box(&cell).get_or_init(|| i as u64 + 7));
    }
    black_box(sum);
    report("sync::OnceCell, get_or_init", start, STEPS);
}

fn sync_fill() {
    let mut sum: u64 = 0;
    let start = Instant::now();
    for i in 0..FILLS {
        let mut cell: sync::OnceCell<u64> = sync::OnceCell::new();
        let _ = black_box(&cell).set(i as u64);
        sum = sum.wrapping_add(black_box(&mut cell).take().unwrap_or(0));
    }
    black_box(sum);
    report("sync::OnceCell, new, set and take", start, FILLS);
}

fn sync_lazy() {
    let lazy = sync::Lazy::new(|| black_box(7u64));
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        sum = sum.wrapping_add(**black_box(&lazy));
    }
    black_box(sum);
    report("sync::Lazy, deref", start, STEPS);
}

fn word_get_or_init() {
    let cell = OnceNonZeroUsize::new();
    let mut sum: usize = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        sum = sum.wrapping_add(black_box(&cell).get_or_init(|| NonZeroUsize::new(7).unwrap()).get());
    }
    black_box(sum);
    report("race::OnceNonZeroUsize, get_or_init", start, STEPS);
}

fn bool_get_or_init() {
    let cell = OnceBool::new();
    let mut sum: usize = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        sum = sum.wrapping_add(black_box(&cell).get_or_init(|| true) as usize);
    }
    black_box(sum);
    report("race::OnceBool, get_or_init", start, STEPS);
}

fn box_get_or_init() {
    let cell: OnceBox<u64> = OnceBox::new();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..STEPS {
        sum = sum.wrapping_add(*black_box(&cell).get_or_init(|| Box::new(7)));
    }
    black_box(sum);
    report("race::OnceBox, get_or_init", start, STEPS);
}

fn box_fill() {
    let mut sum: u64 = 0;
    let start = Instant::now();
    for i in 0..FILLS {
        let cell: OnceBox<u64> = OnceBox::new();
        let _ = black_box(&cell).set(Box::new(i as u64));
        sum = sum.wrapping_add(*black_box(&cell).get().unwrap_or(&0));
    }
    black_box(sum);
    report("race::OnceBox, new, set, get and drop", start, FILLS);
}

pub fn all() {
    unsync_get();
    unsync_get_or_init();
    unsync_fill();
    unsync_lazy();
    sync_get();
    sync_get_or_init();
    sync_fill();
    sync_lazy();
    word_get_or_init();
    bool_get_or_init();
    box_get_or_init();
    box_fill();
}
