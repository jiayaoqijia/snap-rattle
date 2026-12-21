# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Decompression computes the function that the format defines.** It gives `Ok` only with the bytes that the function
gives, and an error only if the function has no value or if the output slice is too short. The contracts are in
[`snap/src/decompress.rt`](snap/src/decompress.rt), and the function is `decompress` in
[`snap/specs/Lib.antt`](snap/specs/Lib.antt).

**It writes nothing after the stated length** in the output slice, also if there is an error.

**Compression can be undone.** The result decompresses to the input, for every input of up to 3,681,400,511 bytes, and
is at most `max_compress_len` bytes long. For a larger input there is an error, as in the Rust crate.

**Streams are read and written as the framing format says**, up to the length of a chunk, for which the definition has
the Rust crate's limit. A stream with a wrong checksum, length, identifier or kind of chunk is refused, and a chunk that
may be skipped adds nothing.

**The checksum is CRC-32C with Snappy's mask**, defined one bit at a time.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are the compressed bytes, and so their size, those of the Rust crate? | They are in every test. The contracts say only that they can be decompressed, and give the bound |
| Is it the right kind of error? | The tests compare it with that of the Rust crate. For decompression, the contracts say only when there is one, and give the kind only for `BufferTooSmall` |
| Is an error's message right? | The tests compare it too. It has no contract |
| Does the time depend on the data? | Yes, and so does the size of what is compressed. If an attacker can choose a part of the data and see the size, they can learn about the rest |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the formats.** It is about 140 lines.
  [`snap/proofs/Examples.antt`](snap/proofs/Examples.antt) has known values that the proof checker computes from it,
  some of them from the description of the format.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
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
