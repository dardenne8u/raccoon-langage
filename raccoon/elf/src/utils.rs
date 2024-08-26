use super::writer::Elf;
use std::str::from_utf8;

use super::symbol::{Binding, Type};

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
        + 1
}

pub fn get_shstr_offset(index: usize, strtab: &[&str]) -> u64 {
    strtab[..index]
        .iter()
        .fold(0, |sum, str| sum + str.len() as u64 + 1)
}

pub fn get_section_index(elf: &Elf, name: &str) -> usize {
    for i in 0..elf.shstrtab.len() {
        let s = elf.shstrtab[i];
        if s == name {
            return i;
        }
    }
    0
}

pub fn get_next_align(offset: u64, alignment: u64) -> u64 {
    if offset % alignment == 0 {
        return offset;
    }
    let mut i = 1;
    while i < offset {
        i *= 2;
    }
    i
}

pub fn get_str_offset(index: usize, strtab: &[&str]) -> u64 {
    if index == 0 {
        0
    } else {
        strtab[..index]
            .iter()
            .filter(|s| !s.is_empty())
            .fold(0, |sum, str| sum + str.len() as u64 + 1)
            + 1
    }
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

pub fn get_sym_info(sym_type: Type, binding: Binding) -> u8 {
    let type_bytes: u8 = match sym_type {
        Type::NoType => 0,
        Type::Object => 1,
        Type::Func => 2,
        Type::Section => 3,
        Type::File => 4,
    };

    let binding_bytes: u8 = match binding {
        Binding::Local => 0,
        Binding::Global => 1,
        Binding::Weak => 2,
    };

    binding_bytes << 4 | type_bytes
}
