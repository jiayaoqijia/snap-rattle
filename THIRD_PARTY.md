# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `snap`

Copyright 2011, The Snappy-Rust Authors, under the [BSD 3-Clause license](licenses/snap/COPYING).

| Files | Follow |
|:--|:--|
| `snap/src/lib.rt` | `src/error.rs` of version 1.1.2: the kinds of `Error`, their fields and their text |
| `snap/src/compress.rt` | `src/compress.rs`: the interface, and the steps of the encoder with its hash, its limits and its constants, so that the bytes are the same |
| `snap/src/decompress.rt` | `src/decompress.rs`: the interface, and the order in which errors are looked for |
| `snap/src/frame.rt` | `src/read.rs`, `src/write.rs` and `src/frame.rs`: what a chunk has, and the order in which errors are looked for |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The format

`snap/specs/Lib.antt` follows `format_description.txt` and `framing_format.txt` from Google's
[Snappy](https://github.com/google/snappy), which is under a BSD 3-Clause license. It copies no text from there. Some
of the examples in `snap/proofs/Examples.antt` are from the first of them, and one is from appendix B.4 of
[RFC 3720](https://www.rfc-editor.org/rfc/rfc3720).

## crc32fast-rattle

`snap/src/crc32.rt`, `snap/proofs/Checksums.antt` and `snap/proofs/Tables.antt` are adapted from
[crc32fast-rattle](https://github.com/jiayaoqijia/crc32fast-rattle), which is by the same author and under the same
license, for another polynomial. Taking 16 bytes at a time with 16 tables is an extension of "slicing by 8", by
Michael E. Kounavis and Frank L. Berry.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
