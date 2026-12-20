<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">once_cell-rattle</h1>

<p align="center">
  <strong>Cells that are written once, with proved contracts</strong>
  <br />
  The Rust crate <a href="https://github.com/matklad/once_cell"><code>once_cell</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20once__cell%201.21.4-112%2C261%20checks-blue" alt="tested against once_cell 1.21.4: 112,261 checks" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/matklad/once_cell"><img src="https://img.shields.io/badge/port%20of-once__cell-dea584?logo=rust&amp;logoColor=white" alt="port of: once_cell" /></a>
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
> **The main promise of a once cell is tested here, not proved.** That a value set through a `&` is the one that
> later calls find, that a second `set` fails, and that of several threads exactly one fills the cell: a contract in
> Rattle can't say these, because it can't see inside a cell that a `&` may change. What is proved is less: what a
> cell's owner knows of it, a law that every stored value keeps, and that no built program has undefined behaviour.
> Cells in a `static`, the main use of `Lazy` in Rust, [don't build yet](#what-is-missing).

A `OnceCell` is empty or holds one value. It can be filled through a shared reference, but only once, so a reader may
keep a plain `&T` to what is inside. A `Lazy` is a cell with the function that fills it at the first use. This library
has both for one thread and for many, and three small cells that never put a thread to sleep.

A contract in Rattle can't see inside a cell that a `&` may change. So these cells tell a contract two things that
don't depend on who else holds a `&`: what the owner itself put in, and a law that every value in the cell keeps.

```rust
use once_cell::unsync::{Lazy, OnceCell};

let cell: OnceCell<u64> = OnceCell::new();
assert!(cell.get().is_none());
assert!(*cell.get_or_init(|| 92) == 92);
assert!(cell.set(7) == Err(7));              // it is full, so the 7 comes back
assert!(cell.get() == Some(&92));
assert!(cell.into_inner() == Some(92));

let lazy = Lazy::new(|| 6 * 7);
assert!(Lazy::get(&lazy).is_none());
assert!(*lazy == 42);                        // the function runs here, once
```

| Claim | Basis |
|:--|:--|
| A reader finds exactly the value that the cell's owner put in or last saw, `set` on such a cell gives its value back, and the function of `get_or_init` isn't run on it | **Proved**, for every type and value |
| Every value that is found in a cell keeps the cell's law, whoever filled it and on whichever thread | **Proved** |
| `take` and `into_inner` give the known value, and after `take` the cell is no longer known to hold it | **Proved** |
| No program built here has a data race or other undefined behaviour, on any thread schedule | **Proved**, for each program |
| A value that came in through a `&` is the one that later calls find, a cell is empty after `take`, and of several threads that race to fill a cell exactly one wins | **Tested**, not proved |
| It gives the same answers as the Rust crate, in 112,261 checks | **Tested** |
| How long a call takes, and that a thread which waits is woken | **No claim** |

**Related work.** Rattle's own library has these cells already:
[`core::cell::OnceCell` and `LazyCell`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/third_party/once_cell/core/src/cell)
and
[`std::sync::OnceLock` and `LazyLock`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/third_party/once_cell/std/src/sync),
which follow the Rust crate too, and
[`core::sync::SetOnce` and `TakeOnce`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/sync)
beneath them. They are written with `unsafe` code, which is covered by the proofs of Rattle's library, and a contract
sees nothing of their value. This library is built on them and has no `unsafe` of its own. It adds the names of the
crate (`set`, `try_insert`, `get_or_try_init`, `wait`, `Lazy::into_value`, `force_mut`, the module `race`), and
contracts that say something about the value. A search of GitHub found no other port of `once_cell` to Rattle, and
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/437a87d689f5748787d9bd4d9b800ae7b10e2f87) has none.

## Features

- **Contracts that say something of the value**, which the cells of Rattle's library don't: what the owner knows is
  what a reader finds.
- **A law for each cell**, as a type parameter. A function that gets a `&OnceCell<u64, IsTheSum>` from anywhere can
  prove that it reads 5050.
- **No `unsafe`**: the code is safe Rattle on top of the library's cells, locks and atomics, and every proof is found by
  the default tactic.
- **Cells for one thread, for many threads, and without waiting**: `unsync`, `sync` and `race`.
- **The panics of the Rust crate**, with the same messages, for a function that fills its own cell.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/once_cell-rattle.git
cd once_cell-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/once_cell.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/once_cell.txt

# A function that fills its own cell: the Rust crate's panics, and then the same three cases here.
# Each of the three runs has to die with "reentrant init".
(cd tests/oracle && cargo run --release -- panics)
for which in set get_or_init get_or_try_init; do
    if bazel run //tests/reentrant -- $which; then echo "$which: did not die"; false; fi
done
```

The vector test ends with `N passed, 0 failed`. Each of the last three commands is meant to end with the message
`reentrant init` and a failing exit status.

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "once_cell_rattle")
local_path_override(module_name = "once_cell_rattle", path = "../once_cell-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@once_cell_rattle//once_cell",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a cell as an
`Option T`, which is what its owner knows of it. `Some x` says that the cell holds `x`. `None` says nothing: the cell
may be empty, or a call through a `&` may have filled it. These are the three definitions that the contracts rest on,
from [`once_cell/specs/Lib.antt`](once_cell/specs/Lib.antt):

```
-- A value that is there keeps the cell's law.
Lawful law got = elim got [ Some value ↦ law value | None ↦ ⊤ ]

-- A known value is found as it is.
Known known got = elim known [ Some value ↦ got ≡ Some value | None ↦ ⊤ ]

-- What a reader may find in a cell that is known as `known`, under the law `law`.
Found law known got = Known known got × Lawful law got
```

The law is a type parameter of the cell, `L`, with a ghost member `holds : T → Type 0`. The default is `Any`, whose
`holds` is always true, so `OnceCell<T>` is a cell as in Rust. A law of your own is a few lines:

```rust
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

Every value that enters such a cell has to keep the law, which `set`, `try_insert`, `get_or_init` and `lawful_with`
ask of their caller. Whoever reads the cell gets the law back. That is how "what the first caller stored is what every
later caller sees" can be said at all: the law pins down what any caller may store.

```mermaid
flowchart LR
    src["<b>once_cell/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>once_cell/specs</b><br/>what a reader may find"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>once_cell/proofs</b><br/>the default tactic"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

For `unsync::OnceCell`, `sync::OnceCell` and `race::OnceBox`, where `known` is the cell as its contract sees it:

| Function | Promise |
|:--|:--|
| `new`, `lawful` | The cell is known as `None` |
| `with_value`, `lawful_with`, `from` | The cell is known as `Some value` |
| `get` | `Found law known result`: if the cell is known to hold `x`, the result is `Some(&x)`, and any value that is found keeps the law |
| `set` | On a cell that is known to be full, the result is `Err(value)` with the same value. On any other cell it is `Ok(())` or `Err(value)` |
| `try_insert` | `Err((held, back))` has `back ≡ value`, and `held` is the known value if there is one. `Ok(held)` only comes from a cell that isn't known to be full. Both `held` keep the law |
| `get_or_init`, `get_or_try_init` | The value that is found is the known one if there is one, and keeps the law. On a cell that is known to be full, the function isn't run but dropped, and the call can only panic if that drop does. An `Err` is the function's own, and only comes from a cell that isn't known to be full |
| `wait` | As `get`, with a value |
| `take` | The result is `Found law known`, and afterwards the cell is known as `None`, which doesn't say that it is empty |
| `into_inner` | The result is `Found law known` |
| `get_mut` | The value that is lent is the known one if there is one. Afterwards the cell is known as whatever the borrower left there |

For `Lazy`, of both kinds:

| Function | Promise |
|:--|:--|
| `new`, `lawful` | Nothing is known of the value yet. `lawful` asks that the function's results keep the law |
| `force`, `Deref` | The value is the known one if there is one, and keeps the law. It can only panic if nothing is known |
| `get` | As `OnceCell::get` |
| `force_mut`, `get_mut`, `DerefMut` | As `OnceCell::get_mut`, and after `force_mut` the value is known |
| `into_value` | An `Ok` is `Found law known`. An `Err` only comes from a `Lazy` of which nothing is known, and so does a panic, unless a `drop` that it is given panics |

Every function of `unsync` ends if the functions that it is given do, and so do `get`, `take`, `into_inner`, `get_mut`
and `Lazy::into_value` of `sync`. `get`, `set`, `try_insert`, `wait`, `take`, `into_inner`, `get_mut` and the
constructors never panic. The other functions of `sync` and `OnceBox::get_or_init` may wait, so they are marked
`#[partial]` and nothing says that they end. `Deref` and `DerefMut` are `#[partial]` too, since a trait's function
can't state its condition.

[`once_cell/specs/Lemmas.antt`](once_cell/specs/Lemmas.antt) has five short laws for callers, such as `found_same`: a
value found in a cell that is known to hold `x` is `x`.

### What is not proved

Read this list before you rely on a contract here.

- **What a `&` put in.** After `cell.set(1)` through a `&`, no contract says that `cell.get()` gives `Some(&1)`, or
  that a second `set` fails. A clause in Rattle sees nothing inside a cell that a `&` may change, and what it sees of a
  value behind a `&` is fixed for the whole borrow. The tests check these, and the law is the proved way to say what a
  later reader finds.
- **Threads.** It is proved that the programs here have no data race, and that a value read on any thread keeps the
  law. It is not proved that of two threads that race in `sync::OnceCell::get_or_init` only one runs its function, that
  all threads see the same value, or that a waiting thread wakes. The tests let four threads race 2,000 times for each.
- **`OnceNonZeroUsize` and `OnceBool`.** They are one atomic word, and a contract sees nothing of an atomic. Their
  functions are proved to be safe and to end, and `get_or_try_init` to pass on the function's own error. That `true` is
  stored as 1 and read back from 1 is proved for the two private helpers.
- **A `Lazy` that was poisoned.** `force`, `force_mut` and `into_value` on a `Lazy` of which nothing is known may
  panic, by contract. Whether its function is still there is hidden in a cell.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the three definitions above, and the contracts in
  [`once_cell/src`](once_cell/src).
- **Rattle's own cells.** The values live in `core::cell::OnceCell`, `core::sync::SetOnce`, `std::sync::OnceLock`,
  `std::sync::Mutex` and `AtomicUsize` of Rattle's library, whose `unsafe` code is covered by Rattle's own proofs.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack, heap or threads
left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 791 | 180 | 21 |

The proofs are short because the default tactic finds every one of them, and the only lines written by hand are five
small laws for callers. The work was in the design: what a contract can honestly say of a cell whose inside it can't
see, and how to write the code so that each fact is carried by a type's invariant instead of by a proof.

## Design

Each cell has two rooms. `first` is a plain `Option<T>`, which only the owner can write, with a `&mut` or by value. A
contract sees it. `late` is one of the library's cells, which a `&` can fill once. A contract sees nothing of it.

```mermaid
flowchart LR
    owner["<b>the owner</b><br/>with_value, get_mut, take"] -- "writes" --> first["<b>first</b>: Option&lt;T&gt;<br/>seen by contracts"]
    shared["<b>anyone with a &amp;</b><br/>set, try_insert, get_or_init"] -- "fills once,<br/>while first is empty" --> late["<b>late</b>: the library's cell<br/>hidden, but lawful"]
    first -- "Some(x)" --> get["<b>get</b> gives &amp;x"]
    first -- "None" --> late
    late --> get2["<b>get</b> gives what is there,<br/>and it keeps the law"]
    classDef seen fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef hidden fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class first,get seen
    class late,get2 hidden
```

A reader looks in `first`, and then in `late`. A writer with a `&` gives up if `first` is full, and else tries `late`.
`get_mut` moves a value from `late` to `first`, so from then on the owner knows it. At most one room is full.

The law travels with the value. In `late` a value is wrapped in a private struct whose invariant is the law, and
`first` is covered by an invariant of the cell. The function of a `Lazy` is wrapped with the fact that its results
keep the law. So no proof has to remember who stored what.

`sync::OnceCell` adds a mutex that a writer holds while it makes and stores the value, so only one thread runs its
function and the others wait. A `sync::Lazy` keeps its function in a second mutex until a thread
takes it. `OnceBox` has no mutex: each thread makes a box, one is stored, and the others drop
theirs. `OnceNonZeroUsize` is one atomic word that a compare-and-exchange fills, as in the Rust crate.

### A function that fills its own cell

The Rust crate's `unsync` cell panics with `reentrant init` if the function of `get_or_init` fills the cell that it is
called for. So does this one, with the same message, and the contract allows a panic only on a cell that isn't known to
be full. A panic in Rattle ends the program, and can't be caught. The Rust crate's `sync` cell deadlocks in that case,
and its documentation calls the outcome unspecified. This one deadlocks too.

## API

| Part | Available |
|:--|:--|
| `unsync::OnceCell<T, L>` | `new`, `with_value`, `lawful`, `lawful_with`, `get`, `get_mut`, `set`, `try_insert`, `get_or_init`, `get_or_try_init`, `take`, `into_inner`, `Default`, `From<T>` |
| `unsync::Lazy<T, F, L>` | `new`, `lawful`, `force`, `force_mut`, `get`, `get_mut`, `into_value`, `Deref`, `DerefMut` |
| `sync::OnceCell<T, L>` | The same as in `unsync`, and `wait` |
| `sync::Lazy<T, F, L>` | The same as in `unsync` |
| `race::OnceNonZeroUsize`, `race::OnceBool` | `new`, `get`, `set`, `get_or_init`, `get_or_try_init`, `Default` |
| `race::OnceBox<T, L>` | `new`, `with_value`, `lawful`, `lawful_with`, `get`, `set`, `get_or_init`, `get_or_try_init`, `Default` |
| `Law<T>`, `Any` | The trait of laws, and the law that says nothing |

### How it differs from the Rust crate

- **A third type parameter, `L`.** It defaults to `Any`. `new` and `with_value` make cells with `Any`, and `lawful` and
  `lawful_with` make them with a law of your choice.
- **`get_mut`, `force_mut` and `DerefMut` need `Any`.** A value that is lent for writing could come back breaking the
  law.
- **`T: Drop` and `F: Drop` in some places.** Rattle doesn't drop a value unless its type says that it can be dropped.
  `get_mut`, `into_inner`, `into_value`, `force_mut` and `OnceBox::get_or_init` ask it of `T`, and `get_or_init` asks it
  of the function.
- **The cells are larger.** A cell has two rooms, and the one in `sync` has a mutex too. `OnceBox` is not one pointer.
- **`sync::OnceCell::set` and `try_insert` wait** for a thread that is filling the cell, as in the crate, and here they
  take the mutex also when nobody is.
- **A thread that loses the race in `OnceBox::get_or_init` spins** for the moment in which the winner stores its box.
  In the crate no thread ever waits there.
- **A panic ends the program.** So a `Lazy` can't be seen poisoned after a panic, as it can in Rust with
  `catch_unwind`. The message of the second `force` inside the first is the same, `Lazy instance has previously been
  poisoned`.

### What is missing

- **Cells in a `static`**, which is the main use of `sync::Lazy` in Rust. A build refuses such a static so far: Rattle
  generates no proof for its first value, and two attempts to describe that value by hand didn't get through. Make the
  cell in `main` and pass a `&`.
- `race::OnceRef`, and `OnceNonZeroUsize::get_unchecked`.
- `Clone`, `PartialEq`, `Eq` and `Debug` for the cells, `Default` for `Lazy`, and `From<T>` for `OnceBox`.
- The features `critical-section`, `parking_lot`, `portable-atomic`, and a `no_std` build.

## Use it with an AI model

[`skills/once_cell-rattle`](skills/once_cell-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what a contract can't know of a cell, and how to use a law in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/once_cell-rattle
/plugin install once_cell-rattle@once_cell-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/once_cell-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the configuration once, keep it in a cell with a law that says it was checked, and prove that every reader
> gets a checked one.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`once_cell/src`](once_cell/src) | The code, with its contracts |
| [`once_cell/specs`](once_cell/specs) | What a reader may find, and laws for callers |
| [`once_cell/proofs`](once_cell/proofs) | The line that names the default tactic |
| [`example`](example) | A small program with contracts and a law of its own, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and lets threads race |
| [`tests/reentrant`](tests/reentrant) | A proved program in which a function fills its own cell |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 100,248 calls in random runs, and compares what each gives, and what `get` finds
afterwards, with what the Rust crate 1.21.4 gave. The runs are on cells of `String` for `unsync` and `sync`, on both
kinds of `Lazy`, and on the three cells of `race`. They start empty or full, and mix every function of the table
above, among them `get_mut` and `take` after a value came in through a `&`, and functions that fail.

Then four threads race to fill one cell, 2,000 times for each of six kinds: `get_or_init` and `try_insert` of
`sync::OnceCell`, `sync::Lazy::force`, and `get_or_init` of the three cells of `race`. Each time all four have to see
one value, and for the first and the third exactly one function may have run. With 13 more checks of what the
runs leave out, that is 112,261 in all. The [quickstart](#quickstart) has the commands.

`tests/reentrant` fills a cell from inside its own function in three ways. Each has to end the program with the
message that the Rust crate's panic has, which the oracle writes with `-- panics`.

<details>
<summary><b>Forty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. Each
was refused with an open goal of a contract:

- `unsync`: get forgets the known value
- `unsync`: set takes a full cell for an empty one
- `unsync`: try_insert forgets the known value
- `unsync`: get_or_init runs f on a full cell
- `unsync`: get_or_try_init runs f on a full cell
- `unsync`: take leaves the known value
- `unsync`: into_inner drops the known value
- `unsync`: get_mut lends nothing
- `unsync`: force makes a known value again
- `unsync`: into_value gives the function of a full Lazy
- `unsync`: Lazy::get gives nothing
- `unsync`: Lazy::get_mut gives nothing
- `unsync`: Lazy::lawful takes a function that breaks the law
- `sync`: get forgets the known value
- `sync`: wait forgets the known value
- `sync`: set takes a full cell for an empty one
- `sync`: try_insert forgets the known value
- `sync`: get_or_init runs f on a full cell
- `sync`: get_or_try_init runs f on a full cell
- `sync`: take leaves the known value
- `sync`: into_inner drops the known value
- `sync`: get_mut lends nothing
- `sync`: into_value gives the function of a full Lazy
- `sync`: Lazy::get gives nothing
- OnceBool stores true as false
- OnceBool reads 2 as true
- OnceNonZeroUsize takes 1 for the empty word
- OnceBox get forgets the known value
- OnceBox set takes a full cell for an empty one
- OnceBox get_or_init runs f on a full cell
- OnceBox get_or_try_init runs f on a full cell
- `unsync`: force_mut makes a known value again
- `sync`: force_mut makes a known value again
- `sync`: force panics on a full Lazy
- `sync`: Lazy::lawful takes a function that breaks the law
- `unsync`: lawful_with takes a value that breaks the law
- `sync`: set stores a value that breaks the law
- OnceBox lawful_with takes a value that breaks the law
- `unsync`: take panics on a full cell
- `unsync`: into_value panics on a full Lazy
- `sync`: into_value panics on a full Lazy
- OnceBox get_or_init panics on a full cell

</details>

<details>
<summary><b>Five planted bugs that the build accepted</b></summary>

These are bugs in what happens to a value that came in through a `&`, or in a `Lazy` that isn't known to be full. No
contract can see them, as [What is not proved](#what-is-not-proved) says, so the build accepts them. The tests against
the Rust crate cover them instead:

- `unsync`: get_mut drops the value it finds
- `unsync`: force_mut drops the value it made
- `sync`: force_mut drops the value it made
- `unsync`: get finds no late value
- OnceNonZeroUsize gives its own value when it loses the race

A harmless twin was built as well, to see that a refusal means something: `sync::OnceCell::get_or_init` without its
first look at the cell, which is only there for speed. The build accepted it. Two more bugs didn't compile, so they
aren't counted: a `force` that drops the function, and one that fills another cell.

</details>

## Benchmarks

Nanoseconds for one call, and the lower the better. `Rust` is `once_cell` 1.21.4, compiled by rustc 1.97 with LTO.
Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Cell | Calls | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `unsync::OnceCell` | `get` | 1.06 | **0.72** | 0.73 |
|  | `get_or_init`, on a full cell | 2.16 | **1.43** | **1.43** |
|  | `new`, `set` and `take` | 3.15 | **2.14** | **2.14** |
| `unsync::Lazy` | `*lazy`, after the first | 2.13 | 0.72 | **0.70** |
| `sync::OnceCell` | `get` | 1.19 | **0.70** | **0.70** |
|  | `get_or_init`, on a full cell | 2.53 | **0.72** | 0.74 |
|  | `new`, `set` and `take` | **6.62** | 26.33 | 26.22 |
| `sync::Lazy` | `*lazy`, after the first | 2.13 | 0.62 | **0.61** |
| `race::OnceNonZeroUsize` | `get_or_init`, on a full cell | **0.70** | 0.72 | 0.71 |
| `race::OnceBool` | `get_or_init`, on a full cell | 1.79 | **0.89** | **0.89** |
| `race::OnceBox` | `get_or_init`, on a full cell | 2.09 | **0.71** | 0.72 |
|  | `new`, `set`, `get` and drop | **13.47** | 26.55 | 26.71 |

These are the best of nine runs on a shared cloud machine (Intel Xeon at 2.2 GHz), with a `u64` in each cell. Reading
a full cell is slower here than in Rust, by 1.5 to 3.5 times, which is 0.3 to 1.8 ns for a call. A reader here looks
in two rooms, and the second is a cell of Rattle's library with a state of its own, where the Rust crate tests one word.
`OnceNonZeroUsize` is one word in both, and costs the same. Filling a fresh cell is faster here for `sync::OnceCell`
and `OnceBox`. For the box that may be the allocator and not the cell. `bazel run //bench` and `cargo run --release`
in `bench/rust` time the same source.

## FAQ

### Why can't a contract say that `get` returns what `set` stored?

Because the `set` went through a `&`. Rattle lets a clause speak of a value behind a `&` only by what stays the same
for the whole borrow, and the inside of a cell doesn't. Other holders of a `&` could have filled the cell first, so
even at run time the answer of `set` isn't known in advance. What can be said is in the cell's type: the law. If you
own the cell, `with_value` and `get_mut` give you a known value.

### Is the law checked at run time?

No. It is a ghost: it exists only in the proofs, and the executable has no trace of it. `OnceCell<T, L>` is laid out
as `OnceCell<T>`.

### Why not just use the cells of Rattle's library?

Do, if you need no contract about the value and no `try_insert`, `get_or_try_init`, `wait` or `race`. They are
smaller and faster, and these are built on them.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `once_cell` there, or
`std::sync::OnceLock` and `LazyLock`.

### Do I have to read the proofs?

There is nothing to read: the default tactic finds them. Each build checks them, and refuses a proof with a hole or
with an axiom that the build file doesn't list. None is listed here. Read the contracts in `src` and the definitions in
`specs`.

### What happens if I change the code?

The build fails until the contracts hold again. `bazel run //once_cell:once_cell.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/once_cell-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

RustSec has one advisory for the Rust crate,
[RUSTSEC-2019-0017](https://rustsec.org/advisories/RUSTSEC-2019-0017.html): before version 1.0.1, a panic while a
`Lazy` made its value could lead to undefined behaviour. The proof rules that out for the programs built here, since
each of them is proved to have no undefined behaviour, and a panic in Rattle ends the program.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

once_cell-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`once_cell`](https://github.com/matklad/once_cell) by Aleksey Kladov and its contributors, which
is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port. The values are kept in
the cells of [Rattle](https://github.com/anthropics/rattle)'s library. [THIRD_PARTY.md](THIRD_PARTY.md) says what
comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
