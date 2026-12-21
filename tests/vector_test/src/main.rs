// Copyright 2026 The snap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use snap::Error;
use snap::frame::{self, FrameError};
use snap::raw::{Decoder, Encoder, decompress_len, max_compress_len};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn text(error: &Error) -> (usize, Vec<u8>) {
    (1, format!("{}{:?}", error, error).into_bytes())
}

fn whole(result: Result<Vec<u8>, Error>) -> (usize, Vec<u8>) {
    match result {
        Ok(bytes) => (0, bytes),
        Err(error) => text(&error),
    }
}

// What this library gives for a case.
fn answer(kind: u8, room: usize, input: &[u8]) -> (usize, Vec<u8>) {
    match kind {
        b'c' => {
            let result = Encoder::new().compress_vec(input);
            if let Ok(bytes) = &result {
                match Decoder::new().decompress_vec(bytes) {
                    Ok(back) => {
                        if back.as_slice() != input {
                            return (9, Vec::new());
                        }
                    }
                    Err(_) => return (9, Vec::new()),
                }
            }
            whole(result)
        }
        b'p' => {
            let mut slice: Vec<u8> = vec![0; room];
            match Encoder::new().compress(input, &mut slice) {
                Ok(n) => {
                    slice.truncate(n);
                    (0, slice)
                }
                Err(error) => text(&error),
            }
        }
        b'r' => whole(Decoder::new().decompress_vec(input)),
        b's' => {
            let mut slice: Vec<u8> = vec![170; room];
            match Decoder::new().decompress(input, &mut slice) {
                Ok(_) => (0, slice),
                Err(error) => text(&error),
            }
        }
        b'l' => match decompress_len(input) {
            Ok(n) => (0, format!("{}", n).into_bytes()),
            Err(error) => text(&error),
        },
        b'm' => (0, format!("{}", max_compress_len(room)).into_bytes()),
        b'f' => (0, frame::compress_vec(input)),
        _ => match frame::decompress_vec(input) {
            Ok(bytes) => (0, bytes),
            Err(FrameError::Snap(error)) => text(&error),
            Err(FrameError::UnexpectedEof) => (2, Vec::new()),
        },
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (room, next) = number(&data, from + 2);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let (code, bytes) = answer(kind, room, &data[start..middle]);
        if code == status && (kind == b'h' || bytes.as_slice() == &data[middle..end]) {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: the case at byte {}, of kind {}", from, kind as char);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
