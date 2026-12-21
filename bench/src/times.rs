// Copyright 2026 The snap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the raw format. This file also compiles against the Rust crate `snap`, with which it compares: see README.md.
// `frames` in main.rs times the framing format, whose interface differs.

use snap::raw::{max_compress_len, Decoder, Encoder};
use std::hint::black_box;
use std::time::Instant;

pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> usize {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 40) as usize
    }
}

pub const KINDS: [&str; 3] = ["text", "random", "runs"];

pub fn input(kind: &str, len: usize) -> Vec<u8> {
    let mut random = Random { state: 20261221 };
    let mut data: Vec<u8> = Vec::new();
    // 512 words of 2 to 9 letters
    let mut words: Vec<u8> = Vec::new();
    for _ in 0..512 * 8 {
        words.push(b"etaoinshrdlucmfw"[random.next() % 16]);
    }
    while data.len() < len {
        if kind == "random" {
            data.push(random.next() as u8);
        } else if kind == "text" {
            // Some words are far more frequent than others.
            let word = (random.next() % 512) * (random.next() % 512) / 512;
            let letters = 2 + word % 8;
            for i in 0..letters {
                data.push(words[word * 8 + i % 8]);
            }
            data.push(b' ');
        } else {
            let byte = random.next() as u8;
            for _ in 0..4 + random.next() % 60 {
                data.push(byte);
            }
        }
    }
    data.truncate(len);
    data
}

// `best` is the time of all rounds together.
pub fn report(name: &str, kind: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 100 / best;
    println!(
        "{:<18} {:<7} {:<8} {:>9}.{} ns {:>4}.{:02} GB/s",
        name, kind, size, tenths / 10, tenths % 10, speed / 100, speed % 100
    );
}

pub const RUNS: usize = 9;

fn one(kind: &str, size: &str, len: usize, rounds: usize) {
    let data = input(kind, len);
    let mut room: Vec<u8> = Vec::new();
    room.resize(max_compress_len(len), 0);
    let mut back: Vec<u8> = Vec::new();
    back.resize(len, 0);
    let mut encoder = Encoder::new();
    let mut decoder = Decoder::new();

    let mut best = u64::MAX;
    let mut written = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            written = match encoder.compress(black_box(&data), &mut room) {
                Ok(n) => n,
                Err(_) => 0,
            };
            black_box(&room);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("compress", kind, size, best, len, rounds);

    room.truncate(written);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(decoder.decompress(black_box(&room), &mut back));
            black_box(&back);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decompress", kind, size, best, len, rounds);
}

pub fn all() {
    for kind in KINDS {
        one(kind, "100 B", 100, 200000);
        one(kind, "4 KiB", 4096, 5000);
        one(kind, "1 MiB", 1048576, 20);
    }
}
