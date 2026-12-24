> Last updated: Dec 14, 2026

# Problem

Oh boy, I wish I could just load my files into memory!

* I wish I wouldn't have to worry about managing its liftime!
* I wish it would not block my game, **async** is my enemy!
* I wish that even if the place it's stored in dies, I would safely know!
* I wish it would be type safe!
* I wish for a modular design that separates IO from actually parsing the files.
* I wish random access to it would still be fast.

I just seem to always forget my assets :(

# Solution

Amnesia is an asset manager.

It aims to solve all of the hurdles of asset management from loading to using, to freeing.

# Safety

Amnesia's performance proved to be impossible without `unsafe` code.

> TODO: Discuss safety testing.

# Design

It is very similar to ZAVE's Amy.
Though Amnesia's design is a result of quite some trial and error from ZAVE on egonomics,
efficiency, and simplicity.

It comes with tradeoffs thanks to and not thanks to Rust's own design.

## Worker Threads

Pros:
* Doesn't block the main thread.
Cons:
* One thread can get saturated very fast.
* Completely incompatible with `WASM` as of its design.

## Stream vs Parsing

> TODO: Discuss decoupling reasons and the fact that parsers can access the shared
> loader state to make recursive loading possible.

## `Asset<T>`

After the asset handle is returned, you no longer need to be aware of the
loader it came from as long as all you care about is that asset alone.

This is done by injecting a pointer to the only structure it needs.

Cons:
* It bleeds into the rest of RAVE(E.g. `hawk::Object` stores `Asset<Mesh>`),
  this is due to various reasons, but if there even exists a world where
  `Asset<T>` can be replaced by `&'static T` or something then it would be
  to the benefit of RAVE's attempt at decoupling its modules.

## `Storage<T>`

> TODO: Discuss disatvantage for hot-reloading due to usage of `OnceLock` and that it was
> still chosen because `RwLock` can tank performance in high contention.

# Benchmarks

> TODO: Discuss speed claims, cache locality compared to plain Arc<T>(if there proved to be any).

# Ideas Moving Forward

## Load Groups

Waitable groups of assets. Right now it's a quality of life feature since it is
still possible to simply emulate it via:

```rust
let a = l.load("a");
let b = l.load("b");
// ...
let z = l.load("z");
z.wait();
```

A useful design would look something like:

```rust
let a = l.load("a");
let group = l.load_group(["b", "c", "d", "e", "f", "g"]);
let b = l.load("h");
group.wait();
```
