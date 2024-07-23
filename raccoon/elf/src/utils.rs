use std::str::from_utf8;

use super::symbol::{SymbolBinding, SymbolType};

pub fn calculate_shstrtab_size(strtab: &[&str]) -> u64 {
    strtab
        .iter()
        .flat_map(|s| [s.as_bytes(), &[0]].concat())
        .collect::<Vec<u8>>()
        .len() as u64
}

pub fn calculate_strtab_size(strtab: &[&str]) -> u64 {
    strtab
        .iter()
        .filter(|s| !s.is_empty())
        .flat_map(|s| [s.as_bytes(), &[0]].concat())
        .collect::<Vec<u8>>()
        .len() as u64
}

pub fn get_shstr_offset(index: usize, strtab: &[&str]) -> u64 {
    strtab[..index]
        .iter()
        .fold(0, |sum, str| sum + str.len() as u64 + 1)
}

pub fn get_str_offset(index: usize, strtab: &[&str]) -> u64 {
    strtab[..index]
        .iter()
        .filter(|s| !s.is_empty())
        .fold(0, |sum, str| sum + str.len() as u64 + 1)
        + 1
}

pub fn get_str_from_offset(offset: usize, strtab: &[&str]) -> String {
    let concatenation = strtab.iter().fold(Vec::new(), |v, str| {
        [v.as_ref(), str.as_bytes(), &[0]].concat()
    });
    let start = offset;
    let end = concatenation[start..].iter().position(|x| *x == 0).unwrap();
    from_utf8(&concatenation[start..(start + end)])
        .unwrap()
        .to_owned()
}

pub fn get_sym_info(sym_type: SymbolType, binding: SymbolBinding) -> u8 {
    let type_bytes: u8 = match sym_type {
        SymbolType::NoType => 0,
        SymbolType::Object => 1,
        SymbolType::Func => 2,
        SymbolType::Section => 3,
        SymbolType::File => 4,
    };

    let binding_bytes: u8 = match binding {
        SymbolBinding::Local => 0,
        SymbolBinding::Global => 1,
        SymbolBinding::Weak => 2,
    };

    binding_bytes << 4 | type_bytes
}
