<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">snap-rattle</h1>

<p align="center">
  <strong>Snappy compression, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/rust-snappy"><code>snap</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20snap%201.1.2-153%2C518%20cases-blue" alt="tested against snap 1.1.2: 153,518 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/rust-snappy"><img src="https://img.shields.io/badge/port%20of-snap-dea584?logo=rust&amp;logoColor=white" alt="port of: snap" /></a>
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
> **Tested, but not proved:** that the compressed bytes, and so their size, are those of the Rust crate, and which
> error a damaged input gives. It is proved that there is an error, and when.
> **Missing:** the framing format is here as two functions over whole slices. The Rust crate's `FrameEncoder` and
> `FrameDecoder`, which work on readers and writers, [aren't here](#what-is-missing).

[Snappy](https://github.com/google/snappy) makes data smaller at high speed. Databases, file formats and network
protocols use it. A decoder reads lengths and distances from data that anybody may have written, and copies bytes
accordingly. Here it is proved that it never reads or writes outside its slices, that it gives exactly the bytes which
the format defines, and that it refuses exactly what stands for none. Whatever the encoder writes decodes to its input.

```rust
use snap::frame;
use snap::raw::{Decoder, Encoder, decompress_len, max_compress_len};

let text = b"a rose is a rose is a rose is a rose";
let small = Encoder::new().compress_vec(text).unwrap();
assert!(small.len() < text.len() && small.len() <= max_compress_len(text.len()));
assert!(decompress_len(&small) == Ok(36));
assert!(Decoder::new().decompress_vec(&small).unwrap().as_slice() == text);

// A stream of chunks, each with a checksum
let stream = frame::compress_vec(text);
assert!(frame::decompress_vec(&stream).unwrap().as_slice() == text);
```

| Claim | Basis |
|:--|:--|
| Decompression computes the function that the format defines, and gives an error exactly where that has no value | **Proved**, for every input |
| What the encoder writes decodes to its input, and isn't longer than `max_compress_len` | **Proved**, for every input |
| It gives the same bytes and errors as the Rust crate, in 153,518 cases | **Tested** |
| The Rust crate is faster in most cases. This port takes 0.8 to 2.6 times as long | **Measured**, on one machine |

**Related work.** These have to do with Snappy in Rattle too:

- [eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/e3d86744bb941200adf5d0cd535cc03ee5f58338/crates/snappy),
  by the same author, has a Snappy of its own in Rust that Rattle compiles, with proofs that every function ends and
  that none panics.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/crc32c)
  has a CRC-32C with exact contracts, also for Snappy's mask and for undoing it.
- [ryogrid/JomoDB_rattle](https://github.com/ryogrid/JomoDB_rattle/blob/18f444705e906d57cd1f9da5ed534c457c90856b/crates/jomodb/src/crc32c.rt)
  has a CRC-32C with contracts, for the pages of a database.

This one has contracts for what the compressed bytes stand for, in both formats, and was tested against the crate.

## Features

- **Proved from the format's definition**, for data of every length.
- **Safe on hostile input**: a wrong length, distance or checksum gives an error, and nothing is written past the
  length that the data states for itself.
- **Compression that can be undone**, whatever the encoder's hash table holds.
- **Both formats**: raw blocks, and streams of chunks with checksums.
- **The Rust crate's raw interface and errors**, and the same compressed bytes in every test.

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
git clone https://github.com/jiayaoqijia/snap-rattle.git
cd snap-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/snap.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/snap.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about two minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "snap_rattle")
local_path_override(module_name = "snap_rattle", path = "../snap-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@snap_rattle//snap",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`snap/specs/Lib.antt`](snap/specs/Lib.antt), which follows the
[description of the format](https://github.com/google/snappy/blob/main/format_description.txt) and knows nothing of the
code. This is its core, where bytes are lists of numbers:

```
-- The output after a copy of `count` bytes from `offset` back
copied zero _ out = out
copied (suc count) offset out =
    let so_far = copied count offset out in
    so_far ++ [ get_or so_far (length so_far - offset) 0 ]

element tag rest out = …           -- what is left of the input, and the output, after a literal or a copy

elements _ [] out = Some out
elements (suc fuel) (tag ∷ rest) out =
    elim (element tag rest out) [ None ↦ None | Some next ↦ elements fuel next.0 next.1 ]

decompress bytes =
    elim (preamble bytes) [
      None ↦ None
    | Some stated ↦
        elim (run (drop stated.1 bytes) []) [
          None ↦ None
        | Some out ↦ cond (eqb (length out) stated.0) (Some out) None
        ]
    ]
```

```mermaid
flowchart LR
    src["<b>snap/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>snap/specs</b><br/>what compressed bytes stand for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>snap/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `raw::decompress_len` | The length that the data states, or an error if that is no number below 2³². It is 0 for no data at all, as in the Rust crate |
| `raw::Decoder::decompress` | `Ok(n)` only if the first `n` bytes of the output are `decompress input`. An error only if that has no value, or if the output is shorter than the stated length, which is then `BufferTooSmall` with both numbers. Nothing after the stated length changes |
| `raw::Decoder::decompress_vec` | The same in a new `Vec`, so an error means that the input stands for nothing |
| `raw::max_compress_len` | 32 + n + n / 6, or 0 where that doesn't fit in 32 bits |
| `raw::Encoder::compress`, `compress_vec` | The result decompresses to the input, and is at most `max_compress_len` bytes long. There is an error only if the input is too large or the output slice is smaller than that bound, and the contract says which error with which numbers |
| `frame::compress_vec` | The stream stands for the input |
| `frame::decompress_vec` | `Ok` only with the data that the stream stands for, and an error only if it stands for none |

For a stream, the definition says that a chunk with a wrong checksum, a wrong length, a wrong stream identifier or a
reserved kind makes it stand for nothing, and that a chunk which may be skipped adds nothing. The checksum is defined
one bit at a time, and the code takes 16 bytes at once.

Nothing panics, and every call ends. [`snap/specs/Lemmas.antt`](snap/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `decompress-sized` | If a block can be decompressed, then its stated length can be read, and the data has that length |
| `decompress-stated` | The same for `stated_length` |
| `decompress-small` | The data of a block has less than 2³² bytes |
| `register-append` | A checksum can be computed in pieces |

[`example`](example) uses the first one. Its function refuses messages whose data would be too large before it allocates
memory for them, and it is proved to refuse no others but the invalid ones.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`snap/src`](snap/src), and the definition above. The proof
  checker also computes [known values](snap/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how small the result is beyond the bound, or about how long a call takes and what can be
learnt from its timing. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,157 | 312 | 3,580 |

Of the code, 411 lines are the table for the checksum. Most of the proofs are about bytes that are written at one place
while all others stay as they were, and about the copy that runs into its own output. The encoder's hash table took
hardly any work. The code compares the bytes before it writes a copy, so a wrong entry can cost size but not
correctness.

## Design

**Decompression.** A tag says what comes next: bytes to take from the input, or a distance to go back in the output. A
copy may be longer than its distance, and then repeats what it has just written:

```mermaid
flowchart LR
    tag{"tag"} -- "literal" --> lit["<b>take bytes</b><br/>from the input"]
    tag -- "copy" --> check{"distance fits?"}
    check -- "yes" --> cp["<b>repeat bytes</b><br/>of the output"]
    check -- "no" --> err["error"]
    lit -- "next" --> tag
    cp -- "next" --> tag
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class lit,cp step
    class err bad
```

Where there is room, both move 16 bytes at a time and may write too many, which the next element writes over. A copy
from fewer than 16 bytes back doubles that distance after each step, since what repeats after 3 bytes also repeats after 6.

**Compression.** The encoder takes blocks of 64 KiB. A table has the last place of each hash of four bytes. If the four
bytes there are the same, then as many as possible become a copy:

```mermaid
flowchart LR
    hash["<b>hash</b><br/>four bytes"] --> look["<b>look up</b><br/>an earlier place"]
    look --> same{"same bytes?"}
    same -- "no: go on, faster and faster" --> hash
    same -- "yes" --> extend["<b>extend</b><br/>8 bytes at a time"]
    extend --> emit["literal, then copy"]
    emit --> hash
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class hash,look,extend step
    class emit done
```

**Streams.** Each chunk has at most 64 KiB of data and the checksum of it. If compression saves less than an eighth, the
data is stored as it is.

## API

| Part | Available |
|:--|:--|
| `raw` | `Encoder` with `new`, `compress`, `compress_vec`, `Decoder` with `new`, `decompress`, `decompress_vec`, `decompress_len`, `max_compress_len` |
| `frame` | `compress_vec`, `decompress_vec`, `FrameError` |
| `Error` | The 14 kinds of the Rust crate with their fields, and `Clone`, `Debug`, `Display`, `PartialEq`, `std::error::Error` |

`FrameError` is `Snap(Error)`, or `UnexpectedEof` for a stream that ends inside a chunk, where the Rust crate gives an
`io::Error` of that kind.

### What is missing

- `write::FrameEncoder`, `read::FrameEncoder`, `read::FrameDecoder` and `write::IntoInnerError`. Rattle's `Read` and
  `Write` let each type say what its reads and writes mean, and by default they say nothing. A contract over any reader
  could therefore not say which data comes out, so the functions here take and give whole slices.
- `From<Error> for io::Error`.

It also differs in this:

- After a damaged chunk, `frame::decompress_vec` gives only the error. The Rust crate's reader has handed out the data
  of the chunks before it by then.
- The framing format allows chunks of up to 16 MiB if they hold no data. The Rust crate refuses any that is longer than
  76,490 bytes, and so does this port. The definition has the same limit.
- An empty stream gives no data and no error, as in the Rust crate. The format wants a stream identifier at the start.
- If a compressed chunk ends inside its stated length, the Rust crate reads on in what an earlier chunk left in its
  buffer, so its error can be of another kind. Both refuse the stream.

## Use it with an AI model

[`skills/snap-rattle`](skills/snap-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/snap-rattle
/plugin install snap-rattle@snap-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/snap-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Store each record as a Snappy block, and prove that reading it gives back the record that was written.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`snap/src`](snap/src) | The code, with its contracts |
| [`snap/specs`](snap/specs) | The definition of both formats, and laws for callers |
| [`snap/proofs`](snap/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 153,518 cases, and compares each with what the Rust crate 1.1.2 gave: the compressed bytes,
the data, or the error with its numbers and its message. Among them are

- data of all lengths below 300 and around 4, 64 and 128 KiB, of six kinds from random to constant, compressed to both
  formats, decompressed again, and each of the shorter ones damaged in 20 ways;
- 30,000 blocks of elements that the encoder never writes, some with wrong lengths and distances, and 20,000 of random
  bytes;
- copies of each length with distances up to 34, at different places from the end;
- output slices that are too short, just right and too long;
- streams with each of the 256 kinds of chunk, with wrong checksums, and cut short.

Where the Rust crate's error depends on what is left in its buffer, only the refusal is compared. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time.

In decompression:

- a stated length above 2³² − 1 is taken
- a stated length of more than five bytes is taken
- `BufferTooSmall` names a wrong number of bytes
- data that is shorter than stated is taken
- a literal is one byte longer than its tag says
- a literal's length of three bytes is read wrongly
- the length of a short copy starts at 3 instead of 4
- the high bits of a short copy's distance count half
- a distance of 0, or one before the start of the output, is taken
- a copy past the end of the output is taken
- a copy that overlaps itself repeats the wrong bytes

In compression:

- `max_compress_len` divides by 7 instead of 6
- a digit of the stated length is one too small
- the encoder doesn't compare the bytes of its first guess
- it doesn't compare them for a guess right after a copy
- a copy goes on for up to twice as many bytes as are the same
- a long literal has the tag of a shorter one
- the last byte is left out if it stands alone

In the checksum and the streams:

- the mask adds a number that is one too large
- the mask rotates by 16 bits
- the checksum looks up a byte in the wrong row of its table
- an entry of the table has a wrong bit
- a wrong checksum is taken
- a chunk of the reserved kind 2 is taken
- a chunk that may be skipped is refused
- a wrong stream identifier is taken
- a stream without an identifier is taken as empty
- a chunk that is cut short is taken
- data that was stored as it is gets the kind of compressed data
- the length of a written chunk is one too small
- the length of the written stream identifier is 7

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. Sixteen more were refused only because a step had another name.
They aren't counted.

The build accepts these four, because no contract speaks of them, and the test against the Rust crate finds each:
another multiplier in the hash, another limit from which on a chunk is stored as it is, `Empty` in place of `Header`,
and another text for an error.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `snap` 1.1.2, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too. `text` is made of words, `random` can't be
compressed, and `runs` has the same byte up to 63 times.

| Call | Length | Data | This crate | Rust | Rust with AVX2 |
|:--|:--|:--|--:|--:|--:|
| `Encoder::compress` | 100 bytes | text | 143 ns | **111 ns** | 112 ns |
| | 100 bytes | random | 142 ns | 112 ns | **109 ns** |
| | 100 bytes | runs | 74.1 ns | 54.8 ns | **54.6 ns** |
| | 4 KiB | text | 8.4 µs | 6.58 µs | **6.44 µs** |
| | 4 KiB | random | 560 ns | 434 ns | **420 ns** |
| | 4 KiB | runs | 2.81 µs | 1.9 µs | **1.89 µs** |
| | 1 MiB | text | 3.01 ms | 2.78 ms | **2.72 ms** |
| | 1 MiB | random | 86.6 µs | **82.1 µs** | 83.7 µs |
| | 1 MiB | runs | 1.49 ms | 1.31 ms | **1.24 ms** |
| `Decoder::decompress` | 100 bytes | text | **16.5 ns** | 20.3 ns | 22.5 ns |
| | 100 bytes | random | **16.6 ns** | 20.9 ns | 22.5 ns |
| | 100 bytes | runs | **111 ns** | 123 ns | 126 ns |
| | 4 KiB | text | 3.77 µs | 2.37 µs | **2.34 µs** |
| | 4 KiB | random | **67 ns** | 70.5 ns | 70 ns |
| | 4 KiB | runs | 3.38 µs | 3.29 µs | **3.18 µs** |
| | 1 MiB | text | 2.33 ms | 930 µs | **908 µs** |
| | 1 MiB | random | 74.2 µs | **62.9 µs** | 63.6 µs |
| | 1 MiB | runs | 1.16 ms | **825 µs** | 844 µs |
| Framed, compress | 1 MiB | text | 3.56 ms | 2.97 ms | **2.9 ms** |
| | 1 MiB | random | 555 µs | 282 µs | **274 µs** |
| | 1 MiB | runs | 1.9 ms | **1.46 ms** | 1.46 ms |
| Framed, decompress | 1 MiB | text | 2.45 ms | 1.24 ms | **1.21 ms** |
| | 1 MiB | random | 483 µs | 347 µs | **336 µs** |
| | 1 MiB | runs | 1.51 ms | **1.09 ms** | 1.13 ms |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were using at the time, so
small differences mean little. The Rust crate is faster in most rows, by up to 2.6 times. It is furthest ahead on long
text, where most of the work is short copies, and in framed streams, where it uses the processor's instruction for
CRC-32C and this port has a table. This port is ahead for 100 bytes of any kind when it decompresses.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I decompress data from strangers?

The proofs cover it: no input makes the decoder panic, run forever, or touch memory that it shouldn't. A short block can
state a length of up to 4 GiB, and `decompress_vec` allocates that before it looks at the rest. Call `decompress_len`
first and refuse what is too large, as [`example`](example) does. The next answer still holds.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `snap` there.

### Does a stream's checksum protect against forgery?

No. CRC-32C finds accidental damage. Anyone can compute it for other data.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //snap:snap.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/snap-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

snap-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface, the errors and the encoder's choices follow [`snap`](https://github.com/BurntSushi/rust-snappy), copyright
2011, The Snappy-Rust Authors, which is under the [BSD 3-Clause license](licenses/snap/COPYING). Its authors have no
part in this port. The format is Google's. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
