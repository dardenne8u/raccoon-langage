use super::file_header::FileHeader;
use super::section_header::SectionHeader;
use super::symbol::{Binding, Symbol, Type};
use super::utils::{
    calculate_shstrtab_size, calculate_strtab_size, get_next_align, get_section_index,
    get_str_from_offset,
};
use super::write::Write;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Elf<'a, 'b> {
    pub fh: FileHeader,
    pub sh_list: Vec<SectionHeader>,
    pub sym_list: Vec<Symbol>,
    pub shstrtab: Vec<&'a str>,
    pub strtab: Vec<&'a str>,
    pub prog_data: Vec<(&'b [u8], usize, usize)>,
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

    pub fn new_fh(&mut self, e_type: u16, e_entry: u64, e_phoff: u64) {
        self.fh = FileHeader::new(e_type, e_entry, e_phoff, 0, 0, 0);
    }

    pub fn new_shstrtab_sh(&mut self, sh_addr: u64) {
        let index = SectionHeader::add(self, ".shstrtab", 3, 0, sh_addr, 0, 0, 0, 0, 1, 0);
        self.fh.e_shstrndx = index;
    }

    pub fn new_strtab_sh(&mut self, sh_addr: u64) -> u16 {
        SectionHeader::add(self, ".strtab", 3, 0, sh_addr, 0, 0, 0, 0, 1, 0)
    }

    pub fn new_symtab(&mut self, strtab_index: u32, sh_addr: u64) {
        SectionHeader::add(
            self,
            ".symtab",
            2,
            0,
            sh_addr,
            0,
            0,
            strtab_index,
            0,
            0x8,
            0x18,
        );
    }

    pub fn new_relatab(&mut self, name: &'a str, sh_addr: u64) {
        SectionHeader::add(self, name, 4, 2, sh_addr, 0, 0, 0, 0, 0x8, 0x18);
    }

    pub fn new_progdata_sh(
        &mut self,
        name: &'a str,
        data: &'b [u8],
        sh_flags: u64,
        sh_addr: u64,
        sh_addralign: u64,
    ) -> u16 {
        let index = SectionHeader::add(
            self,
            name,
            1,
            sh_flags,
            sh_addr,
            0,
            data.len() as u64,
            0,
            0,
            sh_addralign,
            0,
        );
        self.prog_data.push((data, index as usize, 0));
        Symbol::add(self, None, index, Type::Section, Binding::Local);
        index
    }
}

impl<'a, 'b> Elf<'a, 'b> {
    pub fn write(&mut self) -> Vec<u8> {
        let mut buf = Vec::new();
        self.fh.e_shnum = self.sh_list.len() as u16;
        self.offset += 0x40;
        self.fh.e_shoff = self.offset as u64;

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
            self.offset += 0x40;
        }

        for data in &mut self.prog_data {
            let next_align = get_next_align(self.offset as u64, 0x40);
            let padding = next_align - self.offset as u64;
            if padding > 0 {
                self.offset += padding as usize;
            }
            self.sh_list[data.1].sh_offset = self.offset as u64;
            data.2 = padding as usize;
            self.offset += data.0.len();
        }

        let index = get_section_index(self, ".shstrtab");
        self.sh_list[index].sh_offset = self.offset as u64;
        for s in &self.shstrtab {
            self.offset += s.len() + 1;
        }

        let index = get_section_index(self, ".symtab");
        self.sh_list[index].sh_offset = self.offset as u64;
        for _sym in &self.sym_list {
            self.offset += 0x18;
        }

        let index = get_section_index(self, ".strtab");
        self.sh_list[index].sh_offset = self.offset as u64;
        for s in &self.strtab {
            self.offset += s.len() + 1;
        }

        println!("e_shoff: 0x{:02x} expected 0x40", self.fh.e_shoff);
        println!(
            ".text offset: 0x{:02x} expected 0x1c0",
            self.sh_list[get_section_index(self, ".text")].sh_offset
        );
        println!(
            ".data offset: 0x{:02x} expected 0x200",
            self.sh_list[get_section_index(self, ".data")].sh_offset
        );
        println!(
            ".shstrtab offset: 0x{:02x} expected 0x206",
            self.sh_list[self.fh.e_shstrndx as usize].sh_offset
        );
        println!(
            ".symtab offset: 0x{:02x} expected 0x22d, size: 0x{:02x}, n_sym: {}",
            self.sh_list[get_section_index(self, ".symtab")].sh_offset,
            self.sh_list[get_section_index(self, ".symtab")].sh_size,
            self.sym_list.len()
        );
        println!(
            ".strtab offset: 0x{:02x} expected 0x28d, size:0x{:02x}, n_str: {}",
            self.sh_list[get_section_index(self, ".strtab")].sh_offset,
            self.sh_list[get_section_index(self, ".strtab")].sh_size,
            self.strtab.len()
        );

        buf.extend(self.fh.write());
        for sh in &mut self.sh_list {
            buf.extend(sh.write());
        }
        for data in &self.prog_data {
            buf.extend(vec![0; data.2]);
            buf.extend_from_slice(data.0);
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
