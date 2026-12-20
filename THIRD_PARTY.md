# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `once_cell`

By Aleksey Kladov and the crate's contributors, under the [MIT](licenses/once_cell/LICENSE-MIT) or
[Apache-2.0](licenses/once_cell/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `once_cell/src/unsync.rt`, `once_cell/src/sync.rt`, `once_cell/src/race.rt` | The interface of version 1.21.4, in its `src/lib.rs` and `src/race.rs`: the names, the signatures, what each function does, and the text of its two panics |

The bodies are new, since the crate's cells are written with `unsafe` code and these are built on the cells of
Rattle's library. Some of the short ones still read like the crate's, such as `Lazy::force_mut` and the encoding of a
`bool` as 1 or 2. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in
this repository.

## Rattle's library

The cells here keep their values in `core::cell::OnceCell`, `core::cell::Cell`, `core::sync::SetOnce`,
`std::sync::OnceLock`, `std::sync::Mutex` and `AtomicUsize` of [Rattle](https://github.com/anthropics/rattle), which
is under the Apache License 2.0. Rattle's `OnceCell`, `LazyCell`, `OnceLock` and `LazyLock` themselves follow the Rust
crate `once_cell`. Rattle isn't part of this repository, but a program that you build contains parts of it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has a xorshift generator, after George Marsaglia, "Xorshift RNGs" (2003). It is a well
known technique and no code was copied.
