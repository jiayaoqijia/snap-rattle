// Copyright 2026 The snap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use std::hint::black_box;
use std::io::{Read, Write};
use std::time::Instant;

fn compress(data: &[u8]) -> Vec<u8> {
    let mut writer = snap::write::FrameEncoder::new(Vec::new());
    writer.write_all(data).unwrap();
    writer.into_inner().unwrap()
}

fn frames(kind: &str) {
    let data = times::input(kind, 1048576);
    let mut best = u64::MAX;
    for _ in 0..times::RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            black_box(compress(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    times::report("frame compress", kind, "1 MiB", best, 1048576, 10);

    let stream = compress(&data);
    let mut best = u64::MAX;
    for _ in 0..times::RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            let mut out = Vec::new();
            snap::read::FrameDecoder::new(black_box(&stream[..])).read_to_end(&mut out).unwrap();
            black_box(out);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    times::report("frame decompress", kind, "1 MiB", best, 1048576, 10);
}

fn main() {
    times::all();
    for kind in times::KINDS {
        frames(kind);
    }
}
