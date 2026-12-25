> Last updated: Dec 14, 2026

# Problem

Oh boy, I wish I could just load my files into memory!

- I wish I wouldn't have to worry about managing its liftime!
- I wish it would not block my game, **async** is my enemy!
- I wish that even if the place it's stored in dies, I would safely know!
- I wish it would be type safe!
- I wish for a modular design that separates IO from actually parsing the files.
- I wish random access to it would still be fast.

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
- Doesn't block the main thread.

Cons:
- One thread can get saturated very fast.
- Completely incompatible with `WASM` as of its design.

## Stream vs Parsing

We decouple streaming raw data from any source(network, memory, disk, etc.) from parsing it into
managed data structures in engine memory.

Pros:
- You can swap out streamers on the fly.
- Stateful design for each allows them to access globals very easily.

Cons:
- Because both are shared between threads they need to be `Send` and or `Sync`.

### Streamer

A streamer is responsible.

> TODO: Discuss streamers "closing"

### Parser

Parses raw bytes retrieved by a streamer.

## `Asset<T>`

After the asset handle is returned, you no longer need to be aware of the
loader it came from as long as all you care about is that asset alone.

This is done by injecting a pointer to the only structure it needs.

Pros:
- `Send`/`Sync` for `T` allow assets to be used on any thread, encouraging
  modern design.

Cons:
- `Send`/`Sync` for `T` force it to be sharable between threads, which is not
  always easy. 
- It is larger than an `Arc<T>`, potentially requiring more cache fetches.
- It bleeds into the rest of RAVE(E.g. `hawk::Object` stores `Asset<Mesh>`),
  this is due to various reasons, but if there even exists a world where
  `Asset<T>` can be replaced by `&'static T` or something then it would be
  to the benefit of RAVE's attempt at decoupling its modules.

> Implications of `OnceLock` are dicussed in the `Storage<T>` section.

## `Storage<T>`

> TODO: Discuss disatvantage for hot-reloading due to usage of `OnceLock` and that it was
> still chosen because `RwLock` can tank performance in high contention.

## `OnceLock<T>`

A very controversial one(See the `ArcSwap<T>` section).

Pros:
- Near-zero overhead for acquiring shared access to it after loading completes, which is probably
  its strongest advantage over any other technique.
- Very easy way to just `wait()` on the asset, you literally `wait()` on the lock.
  this makes waiting for important assets to load trivial.

Cons:
- Hot reloading is near impossible in safe contexts, we cannot safely gain exclusive access to the
  lock because we have no way of knowing whether it has consumers.
  - Asset-streaming(as in the game concept of loading assets from low LOD to high LOD) is harder
    as one path is to rely on hot-reloading features.

### `ArcSwap<T>` rejected

`ArcSwap<T>` has been considered, if not the crate itself then the concept, because
it helps achieve part of what we came here to do. But it has its own design quirks.

Pros:
- Still very near-zero overhead on the dereferncing part.
- It makes hot-reloading trivial via its swap feature, old consumers still see what they initially
  dereferenced.
  - Asset-streaming(again the game concept) now has an open design door via this hot-reloading.

Cons:
- It does not answer the cache locality issue, as mentioned, some assets can really
  benifit from a packed array.
- I would argue `ArcSwap<T>` is not less bug-prone than the storage approach.
- It will still require `OnceLock`

# Benchmarks

> TODO: Discuss speed claims, cache locality compared to plain Arc<T>(if there proved to be any).

# Nice to Have

## 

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
