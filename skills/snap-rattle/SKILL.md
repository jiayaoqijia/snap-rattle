---
name: snap-rattle
description: "Use snap-rattle, proved Snappy compression for Rattle. Use when Rattle code (.rt files) reads or writes Snappy data, raw blocks or framed streams, when porting Rust code that uses the `snap` crate, or when a proof has to say what compressed bytes stand for."
license: GPL-3.0-only
---

# snap-rattle

Snappy's raw format and its framing format. The contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `snap-rattle`. If there is none, clone `https://github.com/jiayaoqijia/snap-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "snap_rattle")
   local_path_override(module_name = "snap_rattle", path = "../snap-rattle")
   ```

3. Add `"@snap_rattle//snap"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use snap::raw::{Decoder, Encoder, decompress_len, max_compress_len};
use snap::{Error, frame};

let text = b"a rose is a rose is a rose is a rose";
let small = Encoder::new().compress_vec(text).unwrap();
let size = decompress_len(&small);                          // Ok(36)
let back = Decoder::new().decompress_vec(&small);           // Ok, with the bytes of text

let stream = frame::compress_vec(text);                     // chunks with checksums
let again = frame::decompress_vec(&stream);                 // Ok, with the bytes of text
```

- **Raw or framed?** The two aren't interchangeable. A stream starts with `ff 06 00 00 73 4e 61 50 70 59`. A raw block
  has no such mark and no checksum, so it can be damaged and still decompress to something.
- **Into a slice**: `encoder.compress(input, &mut output)` needs `max_compress_len(input.len())` bytes of room, even if
  fewer are written. `decoder.decompress(input, &mut output)` needs the stated length. Both return how many bytes they
  wrote.
- **Limit what strangers send.** A few bytes can state a length of 4 GiB, and `decompress_vec` allocates it. Look at
  `decompress_len` first, as [`example/src/main.rt`](../../example/src/main.rt) does.
- **There are no readers and writers.** For `FrameEncoder` and `FrameDecoder` of the Rust crate, collect the whole data
  and use `frame::compress_vec` and `frame::decompress_vec`.
- **`decompress_len` of no bytes is `Ok(0)`**, but decompressing them is `Err(Error::Empty)`. An empty stream is fine,
  and is what `frame::compress_vec` gives for no data.
- **Reuse an `Encoder`** for many calls, since it keeps its table.
- `frame::decompress_vec` gives a `FrameError`, which is `Snap(Error)` or `UnexpectedEof`.

## Prove with it

`Rattle.snap.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `decompress bytes` | `Some` of the data of a raw block, or `None` |
| `unframed bytes` | The same for a stream |
| `preamble bytes` | `Some (length, size)`: the stated length, and how many bytes state it |
| `stated_length bytes` | That length, or 0 |
| `max_compress_len size` | The bound, or 0 if it doesn't fit in 32 bits |
| `crc32c bytes`, `checksum bytes` | CRC-32C, without and with Snappy's mask |

| After | The fact is |
|:--|:--|
| `encoder.compress_vec(input)` | `known.compress_vec.ensures.encodes out is : (decompress out ≡ Some input.now) × (length out ≤ max_compress_len (length input.now))`, for `is : result ≡ Ok out` |
| `decoder.decompress_vec(input)` | `known.decompress_vec.ensures.decodes out is : decompress input.now ≡ Some out`, for `is : result ≡ Ok out` |
| | `known.decompress_vec.ensures.refuses e is : decompress input.now ≡ None`, for `is : result ≡ Err e` |
| `decompress_len(input)` | `known.decompress_len.ensures.stated it is : result ≡ Ok it.0`, for `is : preamble input.now ≡ Some it` |
| `frame::compress_vec(input)` | `known.compress_vec.ensures.value : unframed result ≡ Some input.now` |

So after compressing and decompressing, `Some` of the result and `Some` of the input are both equal to `decompress` of
the same bytes, and `cc` closes the goal.

`Rattle.snap.specs.Lemmas` has laws for callers:

| Lemma | Says |
|:--|:--|
| `decompress-sized bytes out is` | A pair `it` with `preamble bytes ≡ Some it` and `length out ≡ it.0`, if `decompress bytes ≡ Some out` |
| `decompress-stated bytes out is` | `stated_length bytes ≡ length out` |
| `decompress-small bytes out is` | `length out ≤ 4294967295` |
| `decompress-nil` | `decompress [] ≡ None` |
| `register-append crc xs ys` | A checksum can be computed in pieces |

`decompress`, `unframed` and `preamble` are `unfoldable`. A proof that has to look inside needs the line
`unfolding decompress` under its signature, and most don't. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt)
shows how to use a contract after a `match`, together with `decompress-sized`.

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
