// Copyright 2026 The snap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `snap` 1.1.2.
//!
//! A case is a line `KIND ROOM INPUT STATUS OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are numbers of bytes:
//! those of the input follow the line, then those of the output, and then a line break. The kinds are:
//!
//! - `c`: `raw::Encoder::compress_vec`
//! - `p`: `raw::Encoder::compress` with a slice of ROOM bytes. The output is what was written.
//! - `r`: `raw::Decoder::decompress_vec`
//! - `s`: `raw::Decoder::decompress` with a slice of ROOM bytes that are all 170. The output is the whole slice.
//! - `l`: `raw::decompress_len`, as text
//! - `m`: `raw::max_compress_len` of ROOM, as text
//! - `f`: `write::FrameEncoder`, and `read::FrameEncoder` gives the same
//! - `g`: `read::FrameDecoder`
//! - `h`: the same, where only the status is compared
//!
//! STATUS is 0 for `Ok`, 1 for one of the crate's errors, and 2 for an input that ends too early. For an error, the
//! output is its text, and then what `{:?}` gives for it.

use snap::raw::{decompress_len, max_compress_len, Decoder, Encoder};
use std::io::{Read, Write};

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// Data of several kinds: random, constant, with a short period, words, and pieces that were there before.
    fn data(&mut self, len: usize) -> Vec<u8> {
        match self.below(6) {
            0 => self.bytes(len),
            1 => vec![self.next() as u8; len],
            2 => {
                let period = 1 + self.below(40);
                let unit = self.bytes(period);
                (0..len).map(|i| unit[i % period]).collect()
            }
            3 => {
                let words = ["the ", "snappy ", "format ", "has ", "literals ", "and ", "copies. ", "\n"];
                let mut out = Vec::new();
                while out.len() < len {
                    out.extend_from_slice(words[self.below(words.len())].as_bytes());
                }
                out.truncate(len);
                out
            }
            4 => (0..len).map(|_| self.below(3) as u8).collect(),
            _ => {
                let mut out = Vec::new();
                while out.len() < len {
                    if out.is_empty() || self.below(3) == 0 {
                        let count = 1 + self.below(90);
                        out.extend(self.bytes(count));
                    } else {
                        let from = self.below(out.len());
                        for i in 0..1 + self.below(200) {
                            out.push(out[from + i]);
                        }
                    }
                }
                out.truncate(len);
                out
            }
        }
    }

    /// Changes, removes or adds a few bytes.
    fn damage(&mut self, bytes: &[u8]) -> Vec<u8> {
        let mut out = bytes.to_vec();
        for _ in 0..1 + self.below(3) {
            if out.is_empty() {
                out.push(self.next() as u8);
                continue;
            }
            // Often near the start, where the lengths and the tags are
            let end = if self.below(2) == 0 { out.len().min(12) } else { out.len() };
            let at = self.below(end);
            match self.below(5) {
                0 | 1 => out[at] = self.next() as u8,
                2 => out[at] ^= 1 << self.below(8),
                3 => out.truncate(at),
                _ => out.insert(at, self.next() as u8),
            }
        }
        out
    }

    /// Elements of every kind, that mostly fit. The stated length is right in most cases.
    fn elements(&mut self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        let mut size: usize = 0;
        for _ in 0..self.below(12) {
            let is_wrong = self.below(40) == 0;
            let kind = if size == 0 && !is_wrong { 0 } else { self.below(4) };
            if kind == 0 {
                let len = if self.below(4) == 0 { 1 + self.below(700) } else { 1 + self.below(70) };
                let width = match len - 1 {
                    0..=59 => self.below(5),
                    60..=255 => 1 + self.below(4),
                    _ => 2 + self.below(3),
                };
                if width == 0 {
                    out.push(((len - 1) << 2) as u8);
                } else {
                    out.push(((59 + width) << 2) as u8);
                    out.extend_from_slice(&((len - 1) as u32).to_le_bytes()[..width]);
                }
                let given = if is_wrong { self.below(len) } else { len };
                out.extend(self.bytes(given));
                size += len;
            } else {
                let offset = if is_wrong {
                    if self.below(2) == 0 { 0 } else { size + 1 + self.below(3) }
                } else if self.below(2) == 0 {
                    1 + self.below(size.min(20))
                } else {
                    1 + self.below(size)
                };
                let len = 1 + self.below(64);
                if kind == 1 && offset < 2048 {
                    let len = 4 + len % 8;
                    out.push((offset >> 8 << 5 | (len - 4) << 2 | 1) as u8);
                    out.push(offset as u8);
                    size += len;
                } else if kind == 2 {
                    out.push(((len - 1) << 2 | 2) as u8);
                    out.extend_from_slice(&(offset as u16).to_le_bytes());
                    size += len;
                } else {
                    out.push(((len - 1) << 2 | 3) as u8);
                    out.extend_from_slice(&(offset as u32).to_le_bytes());
                    size += len;
                }
            }
        }
        let stated = match self.below(20) {
            0 => size + 1 + self.below(30),
            1 => size.saturating_sub(1 + self.below(30)),
            _ => size,
        };
        let mut all = varint(stated as u64, if self.below(10) == 0 { 1 + self.below(6) } else { 1 });
        all.extend(out);
        all
    }
}

/// A number in base 128, in at least this many bytes.
fn varint(mut n: u64, least: usize) -> Vec<u8> {
    let mut out = Vec::new();
    while n >= 128 || out.len() + 1 < least {
        out.push(n as u8 | 128);
        n >>= 7;
    }
    out.push(n as u8);
    out
}

/// The masked CRC-32C, a bit at a time.
fn checksum(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0x82f6_3b78 } else { crc >> 1 };
        }
    }
    (!crc).rotate_right(15).wrapping_add(0xa282_ead8)
}

fn chunk(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![kind];
    out.extend_from_slice(&(body.len() as u32).to_le_bytes()[..3]);
    out.extend_from_slice(body);
    out
}

fn with_checksum(sum: u32, stored: &[u8]) -> Vec<u8> {
    let mut out = sum.to_le_bytes().to_vec();
    out.extend_from_slice(stored);
    out
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

fn text(error: &snap::Error) -> Vec<u8> {
    format!("{}{:?}", error, error).into_bytes()
}

impl Cases {
    fn case(&mut self, kind: char, room: usize, input: &[u8], status: u8, output: &[u8]) {
        writeln!(self.out, "{kind} {room} {} {status} {}", input.len(), output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn answer(&mut self, kind: char, room: usize, input: &[u8], answer: Result<Vec<u8>, snap::Error>) {
        match answer {
            Ok(output) => self.case(kind, room, input, 0, &output),
            Err(error) => self.case(kind, room, input, 1, &text(&error)),
        }
    }

    fn raw(&mut self, input: &[u8]) {
        self.answer('r', 0, input, Decoder::new().decompress_vec(input));
    }

    fn slice(&mut self, room: usize, input: &[u8]) {
        let mut slice = vec![170; room];
        let answer = Decoder::new().decompress(input, &mut slice).map(|_| slice);
        self.answer('s', room, input, answer);
    }

    fn compress(&mut self, input: &[u8]) -> Vec<u8> {
        let output = Encoder::new().compress_vec(input).unwrap();
        assert!(Decoder::new().decompress_vec(&output).unwrap() == input);
        self.case('c', 0, input, 0, &output);
        output
    }

    fn frames(&mut self, input: &[u8]) -> Vec<u8> {
        let mut writer = snap::write::FrameEncoder::new(Vec::new());
        writer.write_all(input).unwrap();
        let output = writer.into_inner().unwrap();
        let mut other = Vec::new();
        snap::read::FrameEncoder::new(input).read_to_end(&mut other).unwrap();
        assert!(output == other);
        self.case('f', 0, input, 0, &output);
        output
    }

    fn stream(&mut self, input: &[u8]) {
        let mut output = Vec::new();
        match snap::read::FrameDecoder::new(input).read_to_end(&mut output) {
            Ok(_) => self.case('g', 0, input, 0, &output),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => self.case('g', 0, input, 2, &[]),
            Err(error) => {
                let error = error.into_inner().unwrap().downcast::<snap::Error>().unwrap();
                // For a block whose length is cut short, the crate reads on in what an earlier chunk left in its buffer,
                // and so the error can be another one.
                let kind = match *error {
                    snap::Error::Header | snap::Error::Empty | snap::Error::UnsupportedChunkLength { .. }
                    | snap::Error::TooBig { .. } => 'h',
                    _ => 'g',
                };
                self.case(kind, 0, input, 1, &text(&error));
            }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261221 };

    // Lengths
    for n in (0..400).chain([65535, 65536, 65537, 3681400510, 3681400511, 3681400512, 4294967295, 4294967296, 1 << 40]) {
        cases.case('m', n, &[], 0, max_compress_len(n).to_string().as_bytes());
    }
    let mut starts = vec![vec![]];
    for bits in 0..36 {
        for least in [1, 5, 6, 9] {
            for n in [1u64 << bits, (1u64 << bits) - 1, (1u64 << bits) + 1] {
                starts.push(varint(n, least));
            }
        }
    }
    starts.extend((0..12).map(|len| vec![255; len]));
    starts.extend((0..12).map(|len| vec![128; len]));
    for start in &starts {
        let answer = decompress_len(start).map(|n| n.to_string().into_bytes());
        cases.answer('l', 0, start, answer);
        let answer = Decoder::new().decompress(start, &mut []).map(|_| Vec::new());
        cases.answer('s', 0, start, answer);
    }

    // Compression, and then what it gave, whole and damaged
    let mut inputs: Vec<Vec<u8>> = Vec::new();
    for len in 0..300 {
        for _ in 0..4 {
            inputs.push(random.data(len));
        }
    }
    for len in [1000, 4095, 4096, 4097, 20000, 65535, 65536, 65537, 65552, 65553, 131072, 200000] {
        for _ in 0..8 {
            inputs.push(random.data(len));
        }
    }
    for input in &inputs {
        let raw = cases.compress(input);
        let frames = cases.frames(input);
        cases.raw(&raw);
        cases.stream(&frames);
        let bound = max_compress_len(input.len());
        if input.len() < 1100 {
            for room in [0, bound - 1, bound] {
                let mut slice = vec![0; room];
                let answer = Encoder::new().compress(input, &mut slice).map(|n| slice[..n].to_vec());
                cases.answer('p', room, input, answer);
            }
            cases.slice(input.len(), &raw);
            cases.slice(input.len() + 1 + random.below(40), &raw);
            if !input.is_empty() {
                cases.slice(input.len() - 1, &raw);
            }
            for _ in 0..20 {
                cases.raw(&random.damage(&raw));
                cases.stream(&random.damage(&frames));
            }
        }
    }

    // Elements that the encoder never writes, and random bytes
    for _ in 0..30000 {
        let input = random.elements();
        cases.raw(&input);
        let room = decompress_len(&input).unwrap_or(0).min(100000);
        cases.slice(room + random.below(50), &input);
    }
    for _ in 0..20000 {
        let len = random.below(30);
        let mut input = varint(random.below(80) as u64, 1);
        input.extend(random.bytes(len));
        cases.raw(&input);
    }
    // Copies of every length and of short offsets, at every distance from the end
    for offset in 1..=34 {
        for len in 1..=64 {
            let more = random.below(45);
            let mut input = varint((40 + len + more) as u64, 1);
            input.push(39 << 2);
            input.extend(random.bytes(40));
            input.push(((len - 1) << 2 | 2) as u8);
            input.extend_from_slice(&(offset as u16).to_le_bytes());
            if more > 0 {
                input.push(((more - 1) << 2) as u8);
                input.extend(random.bytes(more));
            }
            cases.raw(&input);
        }
    }

    // Streams of chunks
    let magic = chunk(0xff, b"sNaPpY");
    cases.stream(&[]);
    for kind in 0..=255u8 {
        for len in [0, 3, 4, 5, 6, 7, 76489, 76490, 76491] {
            if len > 100 && kind % 16 != 0 && kind < 254 {
                continue;
            }
            let body = random.bytes(len);
            for is_first in [false, true] {
                let mut input = if is_first { vec![] } else { magic.clone() };
                input.extend(chunk(kind, &body));
                input.extend(chunk(1, &with_checksum(checksum(b"end"), b"end")));
                cases.stream(&input);
            }
        }
    }
    for at in 0..6 {
        for bit in 0..8 {
            let mut body = *b"sNaPpY";
            body[at] ^= 1 << bit;
            cases.stream(&chunk(0xff, &body));
        }
    }
    for len in [0, 1, 65535, 65536, 65537, 70000, 76486] {
        let data = random.data(len);
        let raw = Encoder::new().compress_vec(&data).unwrap();
        for (kind, stored) in [(0, &raw), (1, &data)] {
            for sum in [checksum(&data), checksum(&data) ^ 1, !checksum(&data)] {
                let mut input = magic.clone();
                input.extend(chunk(kind, &with_checksum(sum, stored)));
                cases.stream(&input);
            }
        }
    }
    for _ in 0..6000 {
        let mut input = if random.below(30) == 0 { vec![] } else { magic.clone() };
        for _ in 0..random.below(6) {
            let len = random.below(300);
            let data = random.data(len);
            let raw = Encoder::new().compress_vec(&data).unwrap();
            let sum = if random.below(40) == 0 { random.next() as u32 } else { checksum(&data) };
            input.extend(match random.below(6) {
                0 | 1 => chunk(0, &with_checksum(sum, &raw)),
                2 | 3 => chunk(1, &with_checksum(sum, &data)),
                4 => magic.clone(),
                _ => {
                    let kind = if random.below(20) == 0 { random.next() as u8 } else { 128 | random.below(127) as u8 };
                    chunk(kind, &data)
                }
            });
        }
        if random.below(10) == 0 {
            input.truncate(random.below(input.len() + 1));
        }
        cases.stream(&input);
    }
}
