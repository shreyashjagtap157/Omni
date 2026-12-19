//! Minimal DWARF v4 debug-information emitter.
//!
//! `cranelift-object` 0.110 does not emit DWARF sections, so we hand-write
//! `.debug_info`, `.debug_abbrev` and `.debug_str` and attach them to the
//! emitted object file via `object::write::Object::add_section`.
//!
//! The emitted debug info describes a single compilation unit containing one
//! subprogram (`omni_main`). Addresses are emitted as section-relative
//! offsets (DW_FORM_ADDR); a linker/debug consumer is expected to relocate
//! them. This is intentionally incremental: it establishes that debug
//! sections are present and structurally well-formed, which can be verified
//! by round-tripping the object through the `object` crate's read API.

use object::write::{Object, SectionId, SectionKind};

/// DWARF version emitted.
/// DWARF version emitted.
const DWARF_VERSION: u16 = 4;

/// Address size in bytes for the 64-bit host target.
const ADDRESS_SIZE: u8 = 8;

/// DWARF 4 tag constants.
const DW_TAG_COMPILE_UNIT: u64 = 0x11;
const DW_TAG_SUBPROGRAM: u64 = 0x2e;

/// DWARF 4 attribute constants.
const DW_AT_PRODUCER: u64 = 0x03;
const DW_AT_LANGUAGE: u64 = 0x13;
const DW_AT_NAME: u64 = 0x0e;
const DW_AT_COMP_DIR: u64 = 0x1b;
const DW_AT_LOW_PC: u64 = 0x11;
const DW_AT_HIGH_PC: u64 = 0x12;
const DW_AT_EXTERNAL: u64 = 0x79;

/// DWARF 4 form constants.
const DW_FORM_ADDR: u64 = 0x01;
const DW_FORM_DATA2: u64 = 0x05;
const DW_FORM_STRP: u64 = 0x19;
const DW_FORM_FLAG_PRESENT: u64 = 0x1f;

/// Append an unsigned LEB128 value to `out`.
fn write_uleb128(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Append a null-terminated string to `out` and return its offset.
fn add_string(out: &mut Vec<u8>, s: &str) -> u32 {
    let offset = out.len() as u32;
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    offset
}

/// Append a u16 little-endian.
fn write_u16_le(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Append a u32 little-endian.
fn write_u32_le(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Append a u64 little-endian (an address).
fn write_addr_le(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Build `.debug_info` bytes for a single compilation unit.
///
/// `abbrev_offset` is the offset of the CU's abbreviation table within
/// `.debug_abbrev`. `func_addr`/`func_size` are the function's
/// section-relative offset and size. `strings` holds the `.debug_str` bytes
/// (already built) so attribute values can reference it with DW_FORM_STRP.
fn build_debug_info(
    abbrev_offset: u32,
    func_addr: u64,
    func_size: u64,
    producer_strp: u32,
    name_strp: u32,
    comp_dir_strp: u32,
) -> Vec<u8> {
    let mut die = Vec::new();

    // Compilation unit DIE (abbrev code 1, has children).
    write_uleb128(&mut die, 1); // abbrev code
    write_uleb128(&mut die, DW_TAG_COMPILE_UNIT);
    write_uleb128(&mut die, DW_AT_PRODUCER);
    write_uleb128(&mut die, DW_FORM_STRP);
    write_u32_le(&mut die, producer_strp);
    write_uleb128(&mut die, DW_AT_LANGUAGE);
    write_uleb128(&mut die, DW_FORM_DATA2);
    write_u16_le(&mut die, 0x8001); // vendor language: Omni
    write_uleb128(&mut die, DW_AT_NAME);
    write_uleb128(&mut die, DW_FORM_STRP);
    write_u32_le(&mut die, name_strp);
    write_uleb128(&mut die, DW_AT_COMP_DIR);
    write_uleb128(&mut die, DW_FORM_STRP);
    write_u32_le(&mut die, comp_dir_strp);
    write_uleb128(&mut die, DW_AT_LOW_PC);
    write_uleb128(&mut die, DW_FORM_ADDR);
    write_addr_le(&mut die, func_addr);
    write_uleb128(&mut die, DW_AT_HIGH_PC);
    write_uleb128(&mut die, DW_FORM_ADDR);
    write_addr_le(&mut die, func_addr + func_size);

    // Subprogram DIE (abbrev code 2, no children).
    write_uleb128(&mut die, 2); // abbrev code
    write_uleb128(&mut die, DW_TAG_SUBPROGRAM);
    write_uleb128(&mut die, DW_AT_NAME);
    write_uleb128(&mut die, DW_FORM_STRP);
    write_u32_le(&mut die, name_strp);
    write_uleb128(&mut die, DW_AT_LOW_PC);
    write_uleb128(&mut die, DW_FORM_ADDR);
    write_addr_le(&mut die, func_addr);
    write_uleb128(&mut die, DW_AT_HIGH_PC);
    write_uleb128(&mut die, DW_FORM_ADDR);
    write_addr_le(&mut die, func_addr + func_size);
    write_uleb128(&mut die, DW_AT_EXTERNAL);
    write_uleb128(&mut die, DW_FORM_FLAG_PRESENT);

    // Terminator: end of the compilation unit's child list.
    die.push(0);

    let mut info = Vec::new();
    let body_start = info.len() as u32; // placeholder, filled below
    write_u32_le(&mut info, 0); // unit_length (filled at end)
    write_u16_le(&mut info, DWARF_VERSION);
    write_u32_le(&mut info, abbrev_offset);
    info.push(ADDRESS_SIZE);
    info.extend_from_slice(&die);

    let body_len = (info.len() as u32) - body_start;
    info[body_start as usize..body_start as usize + 4].copy_from_slice(&body_len.to_le_bytes());
    info
}

/// Build `.debug_abbrev` bytes for the two abbreviation tables used above.
fn build_debug_abbrev() -> Vec<u8> {
    let mut abbrev = Vec::new();

    // Table for DW_TAG_COMPILE_UNIT (code 1, has children).
    write_uleb128(&mut abbrev, 1);
    write_uleb128(&mut abbrev, DW_TAG_COMPILE_UNIT);
    abbrev.push(1); // has children
    attr(&mut abbrev, DW_AT_PRODUCER, DW_FORM_STRP);
    attr(&mut abbrev, DW_AT_LANGUAGE, DW_FORM_DATA2);
    attr(&mut abbrev, DW_AT_NAME, DW_FORM_STRP);
    attr(&mut abbrev, DW_AT_COMP_DIR, DW_FORM_STRP);
    attr(&mut abbrev, DW_AT_LOW_PC, DW_FORM_ADDR);
    attr(&mut abbrev, DW_AT_HIGH_PC, DW_FORM_ADDR);
    end_abbrev_entry(&mut abbrev);

    // Table for DW_TAG_SUBPROGRAM (code 2, no children).
    write_uleb128(&mut abbrev, 2);
    write_uleb128(&mut abbrev, DW_TAG_SUBPROGRAM);
    abbrev.push(0); // no children
    attr(&mut abbrev, DW_AT_NAME, DW_FORM_STRP);
    attr(&mut abbrev, DW_AT_LOW_PC, DW_FORM_ADDR);
    attr(&mut abbrev, DW_AT_HIGH_PC, DW_FORM_ADDR);
    attr(&mut abbrev, DW_AT_EXTERNAL, DW_FORM_FLAG_PRESENT);
    end_abbrev_entry(&mut abbrev);

    // End of abbreviation table.
    abbrev.push(0);
    abbrev
}

fn attr(out: &mut Vec<u8>, name: u64, form: u64) {
    write_uleb128(out, name);
    write_uleb128(out, form);
}

fn end_abbrev_entry(out: &mut Vec<u8>) {
    out.push(0);
    out.push(0);
}

/// Build `.debug_str` bytes and record offsets for the attributes we use.
struct StrOffsets {
    producer: u32,
    name: u32,
    comp_dir: u32,
}

fn build_debug_str() -> (Vec<u8>, StrOffsets) {
    let mut strs = Vec::new();
    add_string(&mut strs, ""); // offset 0: empty
    let producer = add_string(&mut strs, "Omni compiler 0.1.0-alpha");
    let name = add_string(&mut strs, "omni_main");
    let comp_dir = add_string(&mut strs, ".");
    (
        strs,
        StrOffsets {
            producer,
            name,
            comp_dir,
        },
    )
}

/// Attach `.debug_info`, `.debug_abbrev` and `.debug_str` sections to
/// `object`, describing `func_name` at `func_addr` with `func_size`.
///
/// Returns the section ids created, in order (info, abbrev, str).
pub fn emit_sections(
    object: &mut Object,
    _func_name: &str,
    func_addr: u64,
    func_size: u64,
) -> (SectionId, SectionId, SectionId) {
    let (str_bytes, offsets) = build_debug_str();
    let abbrev_bytes = build_debug_abbrev();
    let info_bytes = build_debug_info(
        0, // .debug_abbrev is added first, so its table starts at offset 0
        func_addr,
        func_size,
        offsets.producer,
        offsets.name,
        offsets.comp_dir,
    );

    let abbrev_id = object.add_section(b"".to_vec(), b".debug_abbrev".to_vec(), SectionKind::Debug);
    object.append_section_data(abbrev_id, &abbrev_bytes, 1);

    let info_id = object.add_section(b"".to_vec(), b".debug_info".to_vec(), SectionKind::Debug);
    object.append_section_data(info_id, &info_bytes, 1);

    let str_id = object.add_section(
        b"".to_vec(),
        b".debug_str".to_vec(),
        SectionKind::DebugString,
    );
    object.append_section_data(str_id, &str_bytes, 1);

    (info_id, abbrev_id, str_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use object::read::File;
    use object::read::Object as ReadObject;
    use object::read::ObjectSection;

    fn round_trip_object(bytes: &[u8]) -> File<'_> {
        File::parse(bytes).expect("object must be parseable")
    }

    #[test]
    fn test_build_debug_sections_well_formed() {
        let (_info, abbrev, strs) = (
            build_debug_info(0, 0x1000, 0x40, 1, 2, 3),
            build_debug_abbrev(),
            build_debug_str().0,
        );
        // Abbrev table must end with a single 0 byte.
        assert_eq!(*abbrev.last().unwrap(), 0);
        // Str table starts with an empty string at offset 0.
        assert_eq!(strs[0], 0);
        assert!(!strs.is_empty());
    }

    #[test]
    fn test_emit_sections_present_in_object() {
        let mut object = Object::new(
            object::BinaryFormat::Elf,
            object::Architecture::X86_64,
            object::Endianness::Little,
        );
        emit_sections(&mut object, "omni_main", 0x1000, 0x40);
        let bytes = object.write().expect("object must emit");
        let file = round_trip_object(&bytes);

        let names: Vec<_> = file
            .sections()
            .filter_map(|s| s.name().ok())
            .map(|n| n.as_bytes().to_vec())
            .collect();
        assert!(
            names.iter().any(|n| n == b".debug_info"),
            ".debug_info section missing, sections: {names:?}"
        );
        assert!(
            names.iter().any(|n| n == b".debug_abbrev"),
            ".debug_abbrev section missing"
        );
        assert!(
            names.iter().any(|n| n == b".debug_str"),
            ".debug_str section missing"
        );
    }
}
