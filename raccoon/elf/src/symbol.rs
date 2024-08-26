use crate::utils::get_section_index;

use super::utils::get_sym_info;
use super::write::Write;
use super::writer::Elf;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Symbol {
    pub st_name: u32,
    pub st_info: u8,
    pub st_other: u8,
    pub st_shndx: u16,
    pub st_value: u64,
    pub st_size: u64,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Type {
    NoType,
    Object,
    Func,
    Section,
    File,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Binding {
    Local,
    Global,
    Weak,
}

impl<'a, 'b> Symbol {
    pub fn null() -> Symbol {
        Symbol {
            st_name: 0,
            st_info: 0,
            st_other: 0,
            st_shndx: 0,
            st_value: 0,
            st_size: 0,
        }
    }

    pub fn add(
        w: &mut Elf<'a, 'b>,
        name: Option<&'a str>,
        shndx: u16,
        sym_type: Type,
        binding: Binding,
    ) {
        w.sym_list.push(Symbol {
            st_name: match name {
                Some(name) => {
                    w.strtab.push(name);
                    let index = w.strtab.len() - 1;
                    index as u32
                }
                None => 0,
            },
            st_info: get_sym_info(sym_type, binding),
            st_other: 0,
            st_shndx: shndx,
            st_value: 0,
            st_size: 0,
        });
        let symtab_ndx = get_section_index(w, ".symtab");
        if binding == Binding::Global && w.sh_list[symtab_ndx].sh_info == 0 {
            w.sh_list[symtab_ndx].sh_info = w.sym_list.len() as u32 - 1;
        }
    }
}

impl Write for Symbol {
    fn write(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&self.st_name.to_le_bytes());
        buf.extend_from_slice(&self.st_info.to_le_bytes());
        buf.extend_from_slice(&self.st_other.to_le_bytes());
        buf.extend_from_slice(&self.st_shndx.to_le_bytes());
        buf.extend_from_slice(&self.st_value.to_le_bytes());
        buf.extend_from_slice(&self.st_size.to_le_bytes());
        buf
    }
}

impl Default for Symbol {
    fn default() -> Self {
        Symbol::null()
    }
}
