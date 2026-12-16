#![no_main]

use dram_core::ScriptLanguage;
use dram_format::parse_fountain;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = parse_fountain(text, ScriptLanguage::Tr);
        let _ = parse_fountain(text, ScriptLanguage::En);
    }
});
