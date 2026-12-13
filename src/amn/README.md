# Design

The design is a result of quite some trial and error from ZAVE on egonomics,
efficiency, and simplicity.

## `Asset<T>`

After the asset handle is returned, you no longer need to be aware of the
loader it came from as long as all you care about is that asset alone.

This is done by injecting a pointer to the only structure it needs.
