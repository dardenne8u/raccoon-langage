use super::file_header::FileHeader;
use super::section_header::SectionHeader;
use super::symbol::{Binding, Symbol, Type};
use super::utils::{calculate_shstrtab_size, calculate_strtab_size, get_str_from_offset};
use super::write::Write;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Elf<'a, 'b> {
    pub fh: FileHeader,
    pub sh_list: Vec<SectionHeader>,
    pub sym_list: Vec<Symbol>,
    pub shstrtab: Vec<&'a str>,
    pub strtab: Vec<&'a str>,
    pub prog_data: Vec<(&'b [u8], usize)>,
    pub offset: usize,
}

impl<'a, 'b> Elf<'a, 'b> {
    pub fn new() -> Self {
        Elf {
            fh: FileHeader::null(),
            sh_list: vec![SectionHeader::null()],
            sym_list: vec![Symbol::null()],
            shstrtab: vec![""],
            strtab: vec![""],
            prog_data: Vec::new(),
            offset: 0,
        }
    }

    pub fn new_fh(&mut self, e_type: u16, e_entry: u64, e_phoff: u64, e_shoff: u64) {
        self.fh = FileHeader::new(e_type, e_entry, e_phoff, e_shoff, 0, 0);
    }

    pub fn new_shstrtab_sh(&mut self, sh_addr: u64, sh_offset: u64) {
        let index = SectionHeader::add(self, ".shstrtab", 3, 0, sh_addr, sh_offset, 0, 0, 0, 1, 0);
        self.fh.e_shstrndx = index;
    }

    pub fn new_strtab_sh(&mut self, sh_addr: u64, sh_offset: u64) -> u16 {
        SectionHeader::add(self, ".strtab", 3, 0, sh_addr, sh_offset, 0, 0, 0, 1, 0)
    }

    pub fn new_symtab(&mut self, strtab_index: u32, sh_addr: u64, sh_offset: u64) {
        SectionHeader::add(
            self,
            ".symtab",
            2,
            0,
            sh_addr,
            sh_offset,
            0,
            strtab_index,
            0,
            0x8,
            0x18,
        );
    }

    pub fn new_progdata_sh(
        &mut self,
        name: &'a str,
        data: &'b [u8],
        sh_flags: u64,
        sh_addr: u64,
        sh_offset: u64,
        sh_addralign: u64,
    ) {
        let index = SectionHeader::add(
            self,
            name,
            1,
            sh_flags,
            sh_addr,
            sh_offset,
            data.len() as u64,
            0,
            0,
            sh_addralign,
            0,
        );
        self.prog_data.push((data, index as usize));
        Symbol::add(self, None, index, Type::Section, Binding::Local);
    }
}

impl<'a, 'b> Elf<'a, 'b> {
    pub fn write(&mut self) -> Vec<u8> {
        let mut buf = Vec::new();
        self.fh.e_shnum = self.sh_list.len() as u16;
        buf.extend(self.fh.write());
        self.offset += 64;
        for sh in &mut self.sh_list {
            if get_str_from_offset(sh.sh_name as usize, &self.shstrtab) == ".shstrtab" {
                sh.sh_size = calculate_shstrtab_size(&self.shstrtab);
            }
            if get_str_from_offset(sh.sh_name as usize, &self.shstrtab) == ".strtab" {
                sh.sh_size = calculate_strtab_size(&self.strtab);
            }
            if get_str_from_offset(sh.sh_name as usize, &self.shstrtab) == ".symtab" {
                sh.sh_size = self.sym_list.len() as u64 * 0x18;
            }
            buf.extend(sh.write());
            self.offset += 64;
        }
        for data in &self.prog_data {
            let offset = self.sh_list[data.1].sh_offset;
            let padding = offset - self.offset as u64;
            if padding > 0 {
                buf.extend(vec![0; padding as usize]);
                self.offset += padding as usize;
            }
            buf.extend_from_slice(data.0);
            self.offset += data.0.len();
        }
        for s in &self.shstrtab {
            buf.extend([s.as_bytes(), &[0u8]].concat());
        }
        for sym in &self.sym_list {
            buf.extend(sym.write());
        }
        for s in &self.strtab {
            buf.extend([s.as_bytes(), &[0u8]].concat());
        }
        buf
    }
}

impl<'a, 'b> Default for Elf<'a, 'b> {
    fn default() -> Self {
        Elf::new()
    }
}
