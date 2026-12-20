// Copyright 2026 The once_cell-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Fills a cell from inside the function that is making its value. Each case has to end the program with the
// panic that tests/oracle saw the Rust crate raise. The first argument picks the case.

use once_cell::unsync::OnceCell;

fn main() {
    let case = std::env::args().nth(1).unwrap_or(String::new());
    let cell: OnceCell<u64> = OnceCell::new();
    if case == "set" {
        cell.get_or_init(|| {
            let _ = cell.set(1);
            2
        });
    } else if case == "get_or_init" {
        cell.get_or_init(|| *cell.get_or_init(|| 1) + 1);
    } else if case == "get_or_try_init" {
        let _: Result<&u64, u8> = cell.get_or_try_init(|| {
            let _ = cell.set(1);
            Ok(2)
        });
    } else {
        println!("no such case");
        std::process::exit(2);
    }
    println!("the call returned");
}
