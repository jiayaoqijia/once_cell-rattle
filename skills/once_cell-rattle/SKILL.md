---
name: once_cell-rattle
description: "Use once_cell-rattle, cells that are written once and lazy values for Rattle, with proved contracts. Use when Rattle code (.rt files) needs a value that is set once through a shared reference or made at its first use, when porting Rust code that uses the `once_cell` crate, `OnceCell`, `OnceLock`, `Lazy` or `LazyLock`, or when a proof has to say what is read from such a cell."
license: GPL-3.0-only
---

# once_cell-rattle

`OnceCell` and `Lazy` for one thread (`unsync`) and for many (`sync`), and the small cells of `race`. Its contracts
are proved, so your own proofs can build on them. Read "What a contract knows" before you write one.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `once_cell-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/once_cell-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "once_cell_rattle")
   local_path_override(module_name = "once_cell_rattle", path = "../once_cell-rattle")
   ```

3. Add `"@once_cell_rattle//once_cell"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use once_cell::unsync::{Lazy, OnceCell};

let cell: OnceCell<u64> = OnceCell::new();
let value = *cell.get_or_init(|| 92);        // 92, and the function ran
let back = cell.set(7);                      // Err(7): the cell is full
let held = cell.get();                       // Some(&92)

let lazy = Lazy::new(|| 6 * 7);
let answer = *lazy;                          // 42, and the function runs here, once
```

- **Give the cell's type.** Write `let cell: OnceCell<u64> = OnceCell::new()`. The cell has a second parameter, the
  law, and `new` and `with_value` fix it to `Any`.
- **`sync` has the same names**, and `wait`. Its writers wait for each other.
- **No statics.** A build refuses `static CELL: OnceCell<..>` and `static X: Lazy<..>` of this library so far. Make
  the cell in `main` and pass a `&`.
- **`T: Drop` is needed** for `get_mut`, `into_inner`, `Lazy::into_value`, `Lazy::force_mut` and
  `OnceBox::get_or_init`, and the function of `get_or_init` has to be `Drop` too. A closure that captures only `&` and
  `Copy` values is.
- **A function that fills its own cell** ends the program: `reentrant init` in `unsync`, and a deadlock in `sync`.
- **A panic can't be caught**, so there is no poisoned `Lazy` to handle.
- **`get_mut`, `force_mut` and `*lazy += 1` need a cell without a law**, so `OnceCell<T>` and not
  `OnceCell<T, MyLaw>`.

## What a contract knows

A clause sees a cell as an `Option T`: what its owner knows.

| The cell is seen as | Meaning |
|:--|:--|
| `Some x` | It holds `x`. It was made by `with_value(x)`, or its owner saw `x` through `get_mut` or `force_mut` |
| `None` | Nothing is known. It may be empty, or a call through a `&` may have filled it |

So after `cell.set(1)` on a cell from `new`, no contract says that `cell.get()` is `Some(&1)`. Don't try to prove
that. There are two ways to know what a reader finds:

1. **Own the cell.** `OnceCell::with_value(x)` is known to hold `x`, and so is a cell after `get_mut` gave `Some`.
   `take` leaves it known as `None`, which here still says nothing.
2. **Give the cell a law.** Every value in an `OnceCell<T, L>` keeps `L`, whoever stored it:

   ```rattle
   use once_cell::Law;

   pub struct IsTheSum;

   impl Law<u64> for IsTheSum {
       ghost holds = { λ it. it ≡ 5050 };
   }

   pub fn the_sum(cell: &OnceCell<u64, IsTheSum>) -> u64
       ensures { result ≡ 5050 }
       total_if { ⊤ }
       panics_only_if { ⊤ }
   {
       *cell.get_or_init(|| ensures { result ≡ 5050 } { sum_to(100) })
   }
   ```

   Make such a cell with `OnceCell::lawful()` or `OnceCell::lawful_with(value)`, and a `Lazy` with
   `Lazy::lawful(function)`. Each call that stores a value has to show that it keeps the law. For a closure, write its
   `ensures` as above.

`Rattle.once_cell.specs` has the words of the contracts:

| Word | Meaning |
|:--|:--|
| `Known known got` | If `known` is `Some x`, then `got ≡ Some x` |
| `Lawful law got` | If `got` is `Some x`, then `law x` |
| `Found law known got` | Both, as a pair: `.0` is `Known`, `.1` is `Lawful` |

| After | The fact is |
|:--|:--|
| `let got = cell.get()` | `Found L-Law.holds cell.now (the value in got, if any)` |
| `let it = cell.get_or_init(f)` | `Found L-Law.holds cell.now (Some it.now)`, and `f` was dropped unrun if the cell is known to be full |
| `let back = cell.set(value)` | `back ≡ Err value` if the cell is known to be full, and else `Ok tt` or `Err value` |
| `let old = cell.take()` | `Found L-Law.holds cell.old old`, and `cell.new ≡ None` |
| `let it = Lazy::force(&lazy)` | `Found L-Law.holds lazy.now (Some it.now)` |

`Rattle.once_cell.specs.Lemmas` has `found_known`, `found_same`, `found_lawful` and `found_in_unknown`, which take
these pairs apart. The default tactic mostly does that itself.

`get_or_init` allows a panic on a cell that isn't known to be full, because its function may fill the cell. A caller
with a `panics_only_if` has to allow that too, as `the_sum` does.

`OnceNonZeroUsize` and `OnceBool` have no contract about their value. Don't build a proof on what they hold.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
