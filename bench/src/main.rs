// Copyright 2026 The snap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use std::hint::black_box;
use std::time::Instant;

fn frames(kind: &str) {
    let data = times::input(kind, 1048576);
    let mut best = u64::MAX;
    for _ in 0..times::RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            black_box(snap::frame::compress_vec(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    times::report("frame compress", kind, "1 MiB", best, 1048576, 10);

    let stream = snap::frame::compress_vec(&data);
    let mut best = u64::MAX;
    for _ in 0..times::RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            let _ = black_box(snap::frame::decompress_vec(black_box(&stream)));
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
