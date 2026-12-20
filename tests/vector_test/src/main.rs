// Copyright 2026 The once_cell-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares what
// each call gives and leaves with what the Rust crate's cell gave and had. Then it lets threads race to fill
// cells, and checks that they all see one value.

use once_cell::race::{OnceBool, OnceBox, OnceNonZeroUsize};
use once_cell::{sync, unsync};
use std::cell::Cell;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

struct Call<'a> {
    kind: &'a [u8],
    name: &'a [u8],
    a: u64,
    answer: Vec<u64>,
    left: Vec<u64>,
}

fn number(shown: &[u8]) -> u64 {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as u64;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u64> {
    let mut all: Vec<u64> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call { kind: w[0], name: w[1], a: number(w[2]), answer: numbers(w[4]), left: numbers(w[5]) }
}

// A number as text, and back.
fn text(n: u64) -> String {
    n.to_string()
}

fn value_of(text: &String) -> u64 {
    number(text.as_bytes())
}

struct Tally {
    passed: usize,
    failed: usize,
}

impl Tally {
    fn check(&mut self, call: &Call, answer: &Vec<u64>, left: &Vec<u64>) {
        if *answer == call.answer && *left == call.left {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed <= 10 {
                println!(
                    "FAILED {} {} {}: gave {:?} and left {:?}, but Rust gave {:?} and left {:?}",
                    String::from_utf8_lossy(call.kind),
                    String::from_utf8_lossy(call.name),
                    call.a,
                    answer,
                    left,
                    call.answer,
                    call.left
                );
            }
        }
    }
}

// One macro for the two cells, whose methods have the same names.
macro_rules! cell_run {
    ($name:ident, $Cell:ty) => {
        fn $name(calls: &[Call], tally: &mut Tally) {
            let mut cell: $Cell = <$Cell>::new();
            for call in calls {
                let a = call.a;
                let name = call.name;
                let mut answer: Vec<u64> = Vec::new();
                if name == b"new" {
                    cell = <$Cell>::new();
                } else if name == b"with_value" {
                    cell = <$Cell>::with_value(text(a));
                } else if name == b"get" {
                    if let Some(it) = cell.get() {
                        answer.push(value_of(it));
                    }
                } else if name == b"wait" {
                    answer.push(value_of($name::wait(&cell)));
                } else if name == b"set" {
                    match cell.set(text(a)) {
                        Ok(()) => answer.push(1),
                        Err(back) => {
                            answer.push(0);
                            answer.push(value_of(&back));
                        }
                    }
                } else if name == b"try_insert" {
                    match cell.try_insert(text(a)) {
                        Ok(held) => {
                            answer.push(1);
                            answer.push(value_of(held));
                        }
                        Err((held, back)) => {
                            answer.push(0);
                            answer.push(value_of(held));
                            answer.push(value_of(&back));
                        }
                    }
                } else if name == b"get_or_init" {
                    let runs = Cell::new(0);
                    let value = value_of(cell.get_or_init(|| {
                        runs.set(runs.get() + 1);
                        text(a)
                    }));
                    answer.push(value);
                    answer.push(runs.get());
                } else if name == b"get_or_try_init" {
                    let runs = Cell::new(0);
                    let outcome = cell.get_or_try_init(|| {
                        runs.set(runs.get() + 1);
                        if a % 3 == 0 { Err(a) } else { Ok(text(a)) }
                    });
                    match outcome {
                        Ok(value) => {
                            answer.push(1);
                            answer.push(value_of(value));
                        }
                        Err(error) => {
                            answer.push(0);
                            answer.push(error);
                        }
                    }
                    answer.push(runs.get());
                } else if name == b"take" {
                    if let Some(it) = cell.take() {
                        answer.push(value_of(&it));
                    }
                } else if name == b"into_inner" {
                    let old = std::mem::replace(&mut cell, <$Cell>::new());
                    if let Some(it) = old.into_inner() {
                        answer.push(value_of(&it));
                    }
                } else if name == b"get_mut" {
                    if let Some(value) = cell.get_mut() {
                        let old = value_of(value);
                        answer.push(old);
                        *value = text(old + a);
                    }
                } else {
                    panic!("no such call");
                }
                let mut left: Vec<u64> = Vec::new();
                if let Some(it) = cell.get() {
                    left.push(value_of(it));
                }
                tally.check(call, &answer, &left);
            }
        }
    };
}

// `wait` is only for cells that threads share.
mod unsync_cell {
    pub fn wait(_cell: &once_cell::unsync::OnceCell<String>) -> &String {
        panic!("no such call")
    }
}

mod sync_cell {
    pub fn wait(cell: &once_cell::sync::OnceCell<String>) -> &String {
        cell.wait()
    }
}

cell_run!(unsync_cell, unsync::OnceCell<String>);
cell_run!(sync_cell, sync::OnceCell<String>);

// The same for the two `Lazy`s. A run starts with `new`, and ends where `into_value` takes the `Lazy` apart.
macro_rules! lazy_run {
    ($name:ident, $Lazy:ident) => {
        fn $name(calls: &[Call], tally: &mut Tally) {
            let first = calls[0].a;
            let runs = Cell::new(0);
            let mut lazy = $Lazy::Lazy::new(|| {
                runs.set(runs.get() + 1);
                first
            });
            let none: Vec<u64> = Vec::new();
            tally.check(&calls[0], &none, &none);
            for call in &calls[1..] {
                let a = call.a;
                let name = call.name;
                let mut answer: Vec<u64> = Vec::new();
                if name == b"get" {
                    if let Some(it) = $Lazy::Lazy::get(&lazy) {
                        answer.push(*it);
                    }
                } else if name == b"force" {
                    answer.push(*$Lazy::Lazy::force(&lazy));
                    answer.push(runs.get());
                } else if name == b"deref" {
                    answer.push(*lazy);
                    answer.push(runs.get());
                } else if name == b"force_mut" {
                    let value = $Lazy::Lazy::force_mut(&mut lazy);
                    let old = *value;
                    *value = old + a;
                    answer.push(old);
                    answer.push(runs.get());
                } else if name == b"get_mut" {
                    if let Some(value) = $Lazy::Lazy::get_mut(&mut lazy) {
                        answer.push(*value);
                        *value += a;
                    }
                } else if name == b"into_value" {
                    match $Lazy::Lazy::into_value(lazy) {
                        Ok(value) => {
                            answer.push(1);
                            answer.push(value);
                        }
                        Err(init) => {
                            answer.push(0);
                            answer.push(init());
                        }
                    }
                    tally.check(call, &answer, &none);
                    return;
                } else {
                    panic!("no such call");
                }
                let mut left: Vec<u64> = Vec::new();
                if let Some(it) = $Lazy::Lazy::get(&lazy) {
                    left.push(*it);
                }
                tally.check(call, &answer, &left);
            }
        }
    };
}

lazy_run!(unsync_lazy, unsync);
lazy_run!(sync_lazy, sync);

fn word_run(calls: &[Call], tally: &mut Tally) {
    let mut cell = OnceNonZeroUsize::new();
    for call in calls {
        let a = call.a;
        let name = call.name;
        let mut answer: Vec<u64> = Vec::new();
        if name == b"new" {
            cell = OnceNonZeroUsize::new();
        } else if name == b"get" {
            if let Some(it) = cell.get() {
                answer.push(it.get() as u64);
            }
        } else if name == b"set" {
            answer.push(cell.set(NonZeroUsize::new(a as usize).unwrap()).is_ok() as u64);
        } else if name == b"get_or_init" {
            let runs = Cell::new(0);
            let value = cell.get_or_init(|| {
                runs.set(runs.get() + 1);
                NonZeroUsize::new(a as usize).unwrap()
            });
            answer.push(value.get() as u64);
            answer.push(runs.get());
        } else if name == b"get_or_try_init" {
            let runs = Cell::new(0);
            let outcome = cell.get_or_try_init(|| {
                runs.set(runs.get() + 1);
                if a % 3 == 0 { Err(a) } else { Ok(NonZeroUsize::new(a as usize).unwrap()) }
            });
            match outcome {
                Ok(value) => {
                    answer.push(1);
                    answer.push(value.get() as u64);
                }
                Err(error) => {
                    answer.push(0);
                    answer.push(error);
                }
            }
            answer.push(runs.get());
        } else {
            panic!("no such call");
        }
        let mut left: Vec<u64> = Vec::new();
        if let Some(it) = cell.get() {
            left.push(it.get() as u64);
        }
        tally.check(call, &answer, &left);
    }
}

fn bool_run(calls: &[Call], tally: &mut Tally) {
    let mut cell = OnceBool::new();
    for call in calls {
        let a = call.a;
        let flag = a % 2 == 1;
        let name = call.name;
        let mut answer: Vec<u64> = Vec::new();
        if name == b"new" {
            cell = OnceBool::new();
        } else if name == b"get" {
            if let Some(it) = cell.get() {
                answer.push(it as u64);
            }
        } else if name == b"set" {
            answer.push(cell.set(flag).is_ok() as u64);
        } else if name == b"get_or_init" {
            let runs = Cell::new(0);
            let value = cell.get_or_init(|| {
                runs.set(runs.get() + 1);
                flag
            });
            answer.push(value as u64);
            answer.push(runs.get());
        } else if name == b"get_or_try_init" {
            let runs = Cell::new(0);
            let outcome = cell.get_or_try_init(|| {
                runs.set(runs.get() + 1);
                if a % 3 == 0 { Err(a) } else { Ok(flag) }
            });
            match outcome {
                Ok(value) => {
                    answer.push(1);
                    answer.push(value as u64);
                }
                Err(error) => {
                    answer.push(0);
                    answer.push(error);
                }
            }
            answer.push(runs.get());
        } else {
            panic!("no such call");
        }
        let mut left: Vec<u64> = Vec::new();
        if let Some(it) = cell.get() {
            left.push(it as u64);
        }
        tally.check(call, &answer, &left);
    }
}

fn box_run(calls: &[Call], tally: &mut Tally) {
    let mut cell: OnceBox<u64> = OnceBox::new();
    for call in calls {
        let a = call.a;
        let name = call.name;
        let mut answer: Vec<u64> = Vec::new();
        if name == b"new" {
            cell = OnceBox::new();
        } else if name == b"with_value" {
            cell = OnceBox::with_value(Box::new(a));
        } else if name == b"get" {
            if let Some(it) = cell.get() {
                answer.push(*it);
            }
        } else if name == b"set" {
            match cell.set(Box::new(a)) {
                Ok(()) => answer.push(1),
                Err(back) => {
                    answer.push(0);
                    answer.push(*back);
                }
            }
        } else if name == b"get_or_init" {
            let runs = Cell::new(0);
            let value = *cell.get_or_init(|| {
                runs.set(runs.get() + 1);
                Box::new(a)
            });
            answer.push(value);
            answer.push(runs.get());
        } else if name == b"get_or_try_init" {
            let runs = Cell::new(0);
            let outcome = cell.get_or_try_init(|| {
                runs.set(runs.get() + 1);
                if a % 3 == 0 { Err(a) } else { Ok(Box::new(a)) }
            });
            match outcome {
                Ok(value) => {
                    answer.push(1);
                    answer.push(*value);
                }
                Err(error) => {
                    answer.push(0);
                    answer.push(error);
                }
            }
            answer.push(runs.get());
        } else {
            panic!("no such call");
        }
        let mut left: Vec<u64> = Vec::new();
        if let Some(it) = cell.get() {
            left.push(*it);
        }
        tally.check(call, &answer, &left);
    }
}

// Lines of one kind, up to the next `new` of a `Lazy`, are one run.
fn replay(data: &[u8], tally: &mut Tally) {
    let mut calls: Vec<Call> = Vec::new();
    for line in data.split(|&c| c == b'\n') {
        if !line.is_empty() {
            calls.push(call_of(line));
        }
    }
    let mut start = 0;
    while start < calls.len() {
        let kind = calls[start].kind;
        let is_lazy = kind == b"ul" || kind == b"sl";
        let mut end = start + 1;
        while end < calls.len() && calls[end].kind == kind && !(is_lazy && calls[end].name == b"new") {
            end += 1;
        }
        let run = &calls[start..end];
        if kind == b"u" {
            unsync_cell(run, tally);
        } else if kind == b"s" {
            sync_cell(run, tally);
        } else if kind == b"ul" {
            unsync_lazy(run, tally);
        } else if kind == b"sl" {
            sync_lazy(run, tally);
        } else if kind == b"nz" {
            word_run(run, tally);
        } else if kind == b"b" {
            bool_run(run, tally);
        } else if kind == b"bx" {
            box_run(run, tally);
        } else {
            panic!("no such kind");
        }
        start = end;
    }
}

// ---- Threads

// Runs `work` on four threads at once, with the numbers 1 to 4.
fn on_four<F: Fn(u64) -> u64 + Sync>(work: &F) -> [u64; 4] {
    let ((a, b), (c, d)) = thread::join(
        || thread::join(|| work(1), || work(2)),
        || thread::join(|| work(3), || work(4)),
    );
    [a, b, c, d]
}

fn all_equal(seen: &[u64; 4]) -> bool {
    seen[0] == seen[1] && seen[1] == seen[2] && seen[2] == seen[3]
}

// Four threads race to fill one cell, many times over. They must all see one value, which one of them made.
// Where the cell makes threads wait, only one of them may have run its function.
fn races(tally: &mut Tally) {
    for round in 0..2000 {
        let runs = AtomicU64::new(0);

        let cell: sync::OnceCell<u64> = sync::OnceCell::new();
        let seen = on_four(&|id: u64| {
            *cell.get_or_init(|| {
                runs.fetch_add(1, Ordering::SeqCst);
                id * 10000 + round
            })
        });
        let ok = all_equal(&seen)
            && seen[0] % 10000 == round
            && runs.load(Ordering::SeqCst) == 1
            && cell.get() == Some(&seen[0]);
        if ok { tally.passed += 1 } else { tally.failed += 1 }

        let cell: sync::OnceCell<u64> = sync::OnceCell::new();
        let seen = on_four(&|id: u64| match cell.try_insert(id) {
            Ok(held) => *held,
            Err((held, back)) => if back == id { *held } else { 0 },
        });
        let ok = all_equal(&seen) && seen[0] >= 1 && seen[0] <= 4;
        if ok { tally.passed += 1 } else { tally.failed += 1 }

        runs.store(0, Ordering::SeqCst);
        let lazy = sync::Lazy::new(|| {
            runs.fetch_add(1, Ordering::SeqCst);
            round + 7
        });
        let seen = on_four(&|_id: u64| *sync::Lazy::force(&lazy));
        let ok = all_equal(&seen) && seen[0] == round + 7 && runs.load(Ordering::SeqCst) == 1;
        if ok { tally.passed += 1 } else { tally.failed += 1 }

        let word = OnceNonZeroUsize::new();
        let seen = on_four(&|id: u64| word.get_or_init(|| NonZeroUsize::new(id as usize).unwrap()).get() as u64);
        let ok = all_equal(&seen) && seen[0] >= 1 && seen[0] <= 4;
        if ok { tally.passed += 1 } else { tally.failed += 1 }

        let flag = OnceBool::new();
        let seen = on_four(&|id: u64| flag.get_or_init(|| id % 2 == 0) as u64);
        let ok = all_equal(&seen);
        if ok { tally.passed += 1 } else { tally.failed += 1 }

        let boxed: OnceBox<u64> = OnceBox::new();
        let seen = on_four(&|id: u64| *boxed.get_or_init(|| Box::new(id)));
        let ok = all_equal(&seen) && seen[0] >= 1 && seen[0] <= 4 && boxed.get() == Some(&seen[0]);
        if ok { tally.passed += 1 } else { tally.failed += 1 }
    }
}

// ---- What the vectors leave out

fn seven() -> u64 {
    7
}

fn extras(tally: &mut Tally) {
    let mut checks: Vec<bool> = Vec::new();

    // A named function, as the pointer that `Lazy<u64>` stands for.
    let by_pointer: unsync::Lazy<u64> = unsync::Lazy::new(seven);
    checks.push(*by_pointer == 7);
    let shared: sync::Lazy<u64> = sync::Lazy::new(seven);
    checks.push(*shared == 7);

    let mut written = unsync::Lazy::new(|| 5u64);
    *written += 1;
    checks.push(*written == 6);
    let mut written = sync::Lazy::new(|| 5u64);
    *written += 1;
    checks.push(*written == 6);

    let empty: unsync::OnceCell<u64> = Default::default();
    checks.push(empty.get().is_none());
    let empty: sync::OnceCell<u64> = Default::default();
    checks.push(empty.get().is_none());
    let full: unsync::OnceCell<u64> = From::from(3);
    checks.push(full.get() == Some(&3));
    let full: sync::OnceCell<u64> = From::from(3);
    checks.push(full.get() == Some(&3));
    checks.push(OnceNonZeroUsize::default().get().is_none());
    checks.push(OnceBool::default().get().is_none());
    let boxed: OnceBox<u64> = Default::default();
    checks.push(boxed.get().is_none());

    // A value that fails to be made leaves the cell empty, and the next one is kept.
    let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
    let failed: Result<&u64, u8> = cell.get_or_try_init(|| Err(1));
    checks.push(failed == Err(1) && cell.get().is_none());
    let made: Result<&u64, u8> = cell.get_or_try_init(|| Ok(2));
    checks.push(made == Ok(&2) && cell.get() == Some(&2));

    for ok in checks {
        if ok { tally.passed += 1 } else { tally.failed += 1 }
    }
}

fn main() {
    let mut tally = Tally { passed: 0, failed: 0 };
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        replay(&data, &mut tally);
    }
    if tally.passed == 0 {
        println!("no vectors");
        std::process::exit(1);
    }
    races(&mut tally);
    extras(&mut tally);
    println!("{} passed, {} failed", tally.passed, tally.failed);
    if tally.failed > 0 {
        std::process::exit(1);
    }
}
