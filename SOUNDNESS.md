# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What a contract sees of a cell

A clause in Rattle sees nothing inside a cell that a `&` may change, and what it sees of a value behind a `&` is fixed
for as long as the borrow lasts. So no contract can say "after `set(1)` through a `&`, `get` gives 1". The cells here
tell a contract two things that stay true whoever else holds a `&`:

- **What the owner knows.** A cell is seen as an `Option T`. `Some x` says that the cell holds `x`: it was made with
  `x`, or its owner last saw `x` in it through a `&mut`. `None` says nothing, not even that the cell is empty.
- **The law.** A cell's type names a law, and every value that enters the cell has to keep it.

## What is proved

**A known value is found as it is.** On a cell that is known to hold `x`, `get`, `wait`, `get_or_init`,
`get_or_try_init`, `force`, `into_inner`, `into_value` and `take` give `x`, and `get_mut` lends it. `set` gives its
argument back, and `try_insert` gives it back beside `x`. The function of `get_or_init` and of `get_or_try_init` is
dropped without being run, and the call can only panic if that drop does.

**Every value that is found keeps the law**, also one that another caller or another thread stored. With a law that
allows one value only, this says that every reader finds that value.

**`take` leaves a cell that is known as `None`**, and after `get_mut` or `force_mut` the cell is known to hold what the
borrower left. `None` doesn't say that the cell is empty, so that `get` finds nothing after `take` is only tested.

**A failure is the function's own.** An `Err` of `get_or_try_init` is one that the function returned, and it only comes
from a cell that isn't known to be full.

**`unsync` ends.** Each of its functions ends if the functions that it is given do, with one exception: `Deref` and
`DerefMut` are marked `#[partial]`, since a trait's function can't state the condition. In `sync`, the same holds for
`get`, `take`, `into_inner`, `get_mut` and `Lazy::into_value`.

**Panics are limited.** `get`, `set`, `try_insert`, `wait`, `take`, `into_inner`, `get_mut` and the constructors never
panic. `get_or_init`, `get_or_try_init`, `force`, `force_mut` and `into_value` may panic only on a cell that isn't
known to be full, or through a `drop` that they are given.

**Every program that Bazel builds here has no undefined behaviour, whatever its input and on every thread schedule.**
Those are the ones in `example`, `tests/vector_test`, `tests/reentrant` and `bench`. None has a data race, reads or
writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- This library has no `unsafe` block, calls no foreign code, sets no `proved = False`, lists no module as `unproved`
  and adds no axiom. Every proof is found by the default tactic. The cells of Rattle's library that it is built on do
  have `unsafe` code, with proofs by Rattle's authors, and Rattle's `core` and `std` list some modules of their own as
  `unproved`.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `get` find what a `set` through a `&` stored? | Tests against the Rust crate. A contract can't see it, and only gives the law |
| Does a second `set` through a `&` fail? | The same. The contract of `set` allows both answers on a cell that isn't known to be full |
| Does `get_mut` or `take` find a value that came in through a `&`? | The same. A version of `get_mut` that drops such a value was built on purpose, and the build accepted it |
| Does only one thread run the function of `sync::OnceCell::get_or_init`? Do all threads see one value? | A test in which four threads race, 2,000 times for each kind of cell. Nothing is proved |
| Does a waiting thread wake up? Can the `sync` functions deadlock? | Nothing. They are `#[partial]`. A function that fills its own `sync` cell deadlocks, as in the Rust crate |
| What do `OnceNonZeroUsize` and `OnceBool` hold? | Tests. A contract sees nothing of an atomic, so their functions have no contract about the value |
| When does `Lazy::force` panic? | Only if nothing is known of the value, by contract. That the `Lazy` isn't poisoned is hidden, so a `force_mut` that forgets the value it made, and then panics, was accepted by the build too |
| Is a panic's message right? | The tests compare it with that of the Rust crate. It has no contract |
| Does it behave as the Rust crate does? | 112,261 checks give the same answers. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory, stack or threads? | Nothing. Each ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** `Known`, `Lawful` and `Found` in [`once_cell/specs/Lib.antt`](once_cell/specs/Lib.antt) are
  three lines.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want. Here they say
  less than the Rust crate's documentation does, as the table above lists.
- **The cells, locks and atomics of Rattle's library**, and their contracts.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
