#![no_main]

use dram_core::ScriptLanguage;
use dram_format::parse_fdx_xml;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(xml) = std::str::from_utf8(data) {
        let _ = parse_fdx_xml(xml, ScriptLanguage::Tr);
    }
});
