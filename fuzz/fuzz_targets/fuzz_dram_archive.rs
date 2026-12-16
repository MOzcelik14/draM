#![no_main]

use dram_format::read_dram_from_reader;
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|data: &[u8]| {
    let _ = read_dram_from_reader(Cursor::new(data));
});
