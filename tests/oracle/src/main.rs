// Copyright 2026 The once_cell-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on the cells of the Rust crate `once_cell`, with what each call gives and leaves.
//
// A line is `KIND CALL A = ANSWER LEFT`. KIND is `u` for `unsync::OnceCell<String>`, `s` for `sync::OnceCell<String>`,
// `ul` and `sl` for the two `Lazy<u64, _>`, `nz` for `race::OnceNonZeroUsize`, `b` for `race::OnceBool` and `bx` for
// `race::OnceBox<u64>`. ANSWER is numbers with commas between them, and `-` is no answer. LEFT is what `get` gives
// after the call, or `-`. A cell's strings are numbers as text. `new` and `with_value` start a run.
//
// - `set`: 1, or 0 and the value that came back.
// - `try_insert`: 1 and the value that is held, or 0, that value and the one that came back.
// - `get_or_init`: the value, and how often its function ran.
// - `get_or_try_init`: 1 or 0, the value or the error, and how often its function ran. It fails if A is a multiple
//   of 3.
// - `get_mut`, `force_mut`: the value before A was added to it.
// - `force`, `deref`: the value, and how often the `Lazy`'s function has run so far.
// - `into_value`: 1 and the value, or 0 and what the function gives when it is called now.

use once_cell::race::{OnceBool, OnceBox, OnceNonZeroUsize};
use once_cell::{sync, unsync};
use std::cell::Cell;
use std::fmt::Write;
use std::num::NonZeroUsize;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }
}

fn shown(items: &[u64]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn number(text: &str) -> u64 {
    text.parse().unwrap()
}

// `wait` is only for cells that threads share.
trait Waits {
    fn waited(&self) -> &String;
}

impl Waits for unsync::OnceCell<String> {
    fn waited(&self) -> &String {
        panic!("no such call")
    }
}

impl Waits for sync::OnceCell<String> {
    fn waited(&self) -> &String {
        self.wait()
    }
}

// One macro for the two cells, whose methods have the same names.
macro_rules! cell_run {
    ($name:ident, $kind:literal, $Cell:ty, $waits:literal) => {
        fn $name(random: &mut Random, calls: usize, out: &mut String) {
            let mut cell: $Cell = <$Cell>::new();
            writeln!(out, "{} new 0 = - -", $kind).unwrap();
            for _ in 0..calls {
                let a = random.below(1000);
                let mut answer: Vec<u64> = Vec::new();
                let name = match random.below(if $waits { 24 } else { 23 }) {
                    0 | 1 | 2 => {
                        answer.extend(cell.get().map(|it| number(it)));
                        "get"
                    }
                    3 | 4 | 5 => {
                        match cell.set(a.to_string()) {
                            Ok(()) => answer.push(1),
                            Err(back) => answer.extend([0, number(&back)]),
                        }
                        "set"
                    }
                    6 | 7 | 8 => {
                        match cell.try_insert(a.to_string()) {
                            Ok(held) => answer.extend([1, number(held)]),
                            Err((held, back)) => answer.extend([0, number(held), number(&back)]),
                        }
                        "try_insert"
                    }
                    9 | 10 | 11 => {
                        let runs = Cell::new(0);
                        let value = number(cell.get_or_init(|| {
                            runs.set(runs.get() + 1);
                            a.to_string()
                        }));
                        answer.extend([value, runs.get()]);
                        "get_or_init"
                    }
                    12 | 13 | 14 => {
                        let runs = Cell::new(0);
                        let outcome = cell.get_or_try_init(|| {
                            runs.set(runs.get() + 1);
                            if a % 3 == 0 { Err(a) } else { Ok(a.to_string()) }
                        });
                        match outcome {
                            Ok(value) => answer.extend([1, number(value), runs.get()]),
                            Err(error) => answer.extend([0, error, runs.get()]),
                        }
                        "get_or_try_init"
                    }
                    15 | 16 => {
                        answer.extend(cell.take().map(|it| number(&it)));
                        "take"
                    }
                    17 => {
                        let old = std::mem::replace(&mut cell, <$Cell>::new());
                        answer.extend(old.into_inner().map(|it| number(&it)));
                        "into_inner"
                    }
                    18 | 19 | 20 => {
                        if let Some(value) = cell.get_mut() {
                            let old = number(value);
                            answer.push(old);
                            *value = (old + a).to_string();
                        }
                        "get_mut"
                    }
                    21 => {
                        cell = <$Cell>::with_value(a.to_string());
                        "with_value"
                    }
                    22 => {
                        cell = <$Cell>::new();
                        "new"
                    }
                    _ => {
                        if cell.get().is_none() {
                            continue;
                        }
                        answer.push(number(cell.waited()));
                        "wait"
                    }
                };
                let left: Vec<u64> = cell.get().map(|it| number(it)).into_iter().collect();
                writeln!(out, "{} {name} {a} = {} {}", $kind, shown(&answer), shown(&left)).unwrap();
            }
        }
    };
}

cell_run!(unsync_cell, "u", unsync::OnceCell<String>, false);
cell_run!(sync_cell, "s", sync::OnceCell<String>, true);

// The same for the two `Lazy`s. A run ends where `into_value` takes the `Lazy` apart.
macro_rules! lazy_run {
    ($name:ident, $kind:literal, $Lazy:ident) => {
        fn $name(random: &mut Random, calls: usize, out: &mut String) {
            let first = random.below(1000);
            let runs = Cell::new(0);
            let mut lazy = $Lazy::Lazy::new(|| {
                runs.set(runs.get() + 1);
                first
            });
            writeln!(out, "{} new {first} = - -", $kind).unwrap();
            for _ in 0..calls {
                let a = random.below(1000);
                let mut answer: Vec<u64> = Vec::new();
                let name = match random.below(12) {
                    0 | 1 | 2 => {
                        answer.extend($Lazy::Lazy::get(&lazy).copied());
                        "get"
                    }
                    3 | 4 => {
                        answer.extend([*$Lazy::Lazy::force(&lazy), runs.get()]);
                        "force"
                    }
                    5 | 6 => {
                        answer.extend([*lazy, runs.get()]);
                        "deref"
                    }
                    7 | 8 => {
                        let value = $Lazy::Lazy::force_mut(&mut lazy);
                        let old = *value;
                        *value = old + a;
                        answer.extend([old, runs.get()]);
                        "force_mut"
                    }
                    9 | 10 => {
                        if let Some(value) = $Lazy::Lazy::get_mut(&mut lazy) {
                            answer.push(*value);
                            *value += a;
                        }
                        "get_mut"
                    }
                    _ => {
                        match $Lazy::Lazy::into_value(lazy) {
                            Ok(value) => answer.extend([1, value]),
                            Err(init) => answer.extend([0, init()]),
                        }
                        writeln!(out, "{} into_value {a} = {} -", $kind, shown(&answer)).unwrap();
                        return;
                    }
                };
                let left: Vec<u64> = $Lazy::Lazy::get(&lazy).copied().into_iter().collect();
                writeln!(out, "{} {name} {a} = {} {}", $kind, shown(&answer), shown(&left)).unwrap();
            }
        }
    };
}

lazy_run!(unsync_lazy, "ul", unsync);
lazy_run!(sync_lazy, "sl", sync);

fn word_run(random: &mut Random, calls: usize, out: &mut String) {
    let mut cell = OnceNonZeroUsize::new();
    writeln!(out, "nz new 0 = - -").unwrap();
    for _ in 0..calls {
        let a = 1 + random.below(1000);
        let word = NonZeroUsize::new(a as usize).unwrap();
        let mut answer: Vec<u64> = Vec::new();
        let name = match random.below(9) {
            0 | 1 => {
                answer.extend(cell.get().map(|it| it.get() as u64));
                "get"
            }
            2 | 3 => {
                answer.push(cell.set(word).is_ok() as u64);
                "set"
            }
            4 | 5 => {
                let runs = Cell::new(0);
                let value = cell.get_or_init(|| {
                    runs.set(runs.get() + 1);
                    word
                });
                answer.extend([value.get() as u64, runs.get()]);
                "get_or_init"
            }
            6 | 7 => {
                let runs = Cell::new(0);
                let outcome = cell.get_or_try_init(|| {
                    runs.set(runs.get() + 1);
                    if a % 3 == 0 { Err(a) } else { Ok(word) }
                });
                match outcome {
                    Ok(value) => answer.extend([1, value.get() as u64, runs.get()]),
                    Err(error) => answer.extend([0, error, runs.get()]),
                }
                "get_or_try_init"
            }
            _ => {
                cell = OnceNonZeroUsize::new();
                "new"
            }
        };
        let left: Vec<u64> = cell.get().map(|it| it.get() as u64).into_iter().collect();
        writeln!(out, "nz {name} {a} = {} {}", shown(&answer), shown(&left)).unwrap();
    }
}

fn bool_run(random: &mut Random, calls: usize, out: &mut String) {
    let mut cell = OnceBool::new();
    writeln!(out, "b new 0 = - -").unwrap();
    for _ in 0..calls {
        let a = random.below(1000);
        let flag = a % 2 == 1;
        let mut answer: Vec<u64> = Vec::new();
        let name = match random.below(9) {
            0 | 1 => {
                answer.extend(cell.get().map(|it| it as u64));
                "get"
            }
            2 | 3 => {
                answer.push(cell.set(flag).is_ok() as u64);
                "set"
            }
            4 | 5 => {
                let runs = Cell::new(0);
                let value = cell.get_or_init(|| {
                    runs.set(runs.get() + 1);
                    flag
                });
                answer.extend([value as u64, runs.get()]);
                "get_or_init"
            }
            6 | 7 => {
                let runs = Cell::new(0);
                let outcome = cell.get_or_try_init(|| {
                    runs.set(runs.get() + 1);
                    if a % 3 == 0 { Err(a) } else { Ok(flag) }
                });
                match outcome {
                    Ok(value) => answer.extend([1, value as u64, runs.get()]),
                    Err(error) => answer.extend([0, error, runs.get()]),
                }
                "get_or_try_init"
            }
            _ => {
                cell = OnceBool::new();
                "new"
            }
        };
        let left: Vec<u64> = cell.get().map(|it| it as u64).into_iter().collect();
        writeln!(out, "b {name} {a} = {} {}", shown(&answer), shown(&left)).unwrap();
    }
}

fn box_run(random: &mut Random, calls: usize, out: &mut String) {
    let mut cell: OnceBox<u64> = OnceBox::new();
    writeln!(out, "bx new 0 = - -").unwrap();
    for _ in 0..calls {
        let a = random.below(1000);
        let mut answer: Vec<u64> = Vec::new();
        let name = match random.below(11) {
            0 | 1 => {
                answer.extend(cell.get().copied());
                "get"
            }
            2 | 3 => {
                match cell.set(Box::new(a)) {
                    Ok(()) => answer.push(1),
                    Err(back) => answer.extend([0, *back]),
                }
                "set"
            }
            4 | 5 => {
                let runs = Cell::new(0);
                let value = *cell.get_or_init(|| {
                    runs.set(runs.get() + 1);
                    Box::new(a)
                });
                answer.extend([value, runs.get()]);
                "get_or_init"
            }
            6 | 7 => {
                let runs = Cell::new(0);
                let outcome = cell.get_or_try_init(|| {
                    runs.set(runs.get() + 1);
                    if a % 3 == 0 { Err(a) } else { Ok(Box::new(a)) }
                });
                match outcome {
                    Ok(value) => answer.extend([1, *value, runs.get()]),
                    Err(error) => answer.extend([0, error, runs.get()]),
                }
                "get_or_try_init"
            }
            8 => {
                cell = OnceBox::with_value(Box::new(a));
                "with_value"
            }
            _ => {
                cell = OnceBox::new();
                "new"
            }
        };
        let left: Vec<u64> = cell.get().copied().into_iter().collect();
        writeln!(out, "bx {name} {a} = {} {}", shown(&answer), shown(&left)).unwrap();
    }
}

// What the Rust crate does when the function that makes a cell's value fills the cell itself. With the
// argument `panics`, this prints one line for each case of tests/reentrant: its name and the panic's message.
fn panics() {
    let message = |run: fn()| -> String {
        match std::panic::catch_unwind(run) {
            Ok(()) => "the call returned".to_string(),
            Err(panic) => match panic.downcast_ref::<&str>() {
                Some(text) => text.to_string(),
                None => panic.downcast_ref::<String>().cloned().unwrap_or_default(),
            },
        }
    };
    std::panic::set_hook(Box::new(|_| {}));
    let by_set = message(|| {
        let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
        cell.get_or_init(|| {
            let _ = cell.set(1);
            2
        });
    });
    println!("set: {by_set}");
    let by_get_or_init = message(|| {
        let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
        cell.get_or_init(|| *cell.get_or_init(|| 1) + 1);
    });
    println!("get_or_init: {by_get_or_init}");
    let by_get_or_try_init = message(|| {
        let cell: unsync::OnceCell<u64> = unsync::OnceCell::new();
        let _: Result<&u64, u8> = cell.get_or_try_init(|| {
            let _ = cell.set(1);
            Ok(2)
        });
    });
    println!("get_or_try_init: {by_get_or_try_init}");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panics") {
        panics();
        return;
    }
    let mut random = Random(20261220);
    let mut out = String::new();
    for _ in 0..1500 {
        unsync_cell(&mut random, 12, &mut out);
        sync_cell(&mut random, 12, &mut out);
        unsync_lazy(&mut random, 8, &mut out);
        sync_lazy(&mut random, 8, &mut out);
        word_run(&mut random, 8, &mut out);
        bool_run(&mut random, 8, &mut out);
        box_run(&mut random, 8, &mut out);
    }
    print!("{out}");
}
