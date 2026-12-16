#![no_main]

use dram_core::ScriptLanguage;
use dram_format::fadein::read_fadein_from_reader;
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|data: &[u8]| {
    let _ = read_fadein_from_reader(Cursor::new(data), ScriptLanguage::Tr);
});
