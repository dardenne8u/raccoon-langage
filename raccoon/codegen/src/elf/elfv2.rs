use object::write::elf::Sym;
use object::write::elf::{FileHeader, SectionHeader, Writer};
use object::Endianness;
use std::error::Error;

pub struct ElfObject {
    pub buf: Vec<u8>,
}

impl ElfObject {
    pub fn new() -> Result<ElfObject, Box<dyn Error>> {
        let mut buf: Vec<u8> = Vec::new();
        let mut w = Writer::new(Endianness::Little, true, &mut buf);

        let fh = FileHeader {
            os_abi: 0,
            abi_version: 0,
            e_type: 1,
            e_machine: 0x3E,
            e_entry: 0,
            e_flags: 0,
        };

        let text_sh = SectionHeader {
            name: Some(w.add_section_name(".text".as_bytes())),
            sh_type: 1,
            sh_flags: 0x4 + 0x2,
            sh_addr: 0,
            sh_offset: 0x200,
            sh_size: 0x27,
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 2u64.pow(4),
            sh_entsize: 0,
        };

        let data_sh = SectionHeader {
            name: Some(w.add_section_name(".data".as_bytes())),
            sh_type: 1,
            sh_flags: 0x1 + 0x2,
            sh_addr: 0,
            sh_offset: 0x230,
            sh_size: 0x6,
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 2u64.pow(2),
            sh_entsize: 0,
        };

        w.reserve_file_header();
        let _text_si = w.reserve_section_index(); // .text
        let data_si = w.reserve_section_index(); // .data
        w.reserve_shstrtab_section_index();
        let symtab_si = w.reserve_symtab_section_index();
        w.reserve_strtab_section_index();
        w.reserve_section_headers();

        //w.reserve_shstrtab();
        //
        //w.reserve_symbol_index(Some(symtab_si));
        //let hello = Sym {
        //    name: Some(w.add_string("hello".as_bytes())),
        //    section: Some(data_si),
        //    st_info: 0,
        //    st_other: 0,
        //    st_shndx: data_si.0 as u16,
        //    st_value: 0,
        //    st_size: 0,
        //};
        //w.reserve_symtab();
        //
        //w.reserve_strtab();

        w.write_file_header(&fh)?;
        w.pad_until(0x80);
        w.write_section_header(&text_sh);
        w.write_section_header(&data_sh);
        w.write_shstrtab_section_header();
        w.write_symtab_section_header(1);
        w.write_strtab_section_header();

        w.pad_until(0x200);
        w.write(
            "b801000000bf0100000048be0000000000000000ba060000000f05b83c000000bf000000000f05"
                .as_bytes(),
        );
        w.pad_until(0x230);
        w.write("hello\n".as_bytes());
        //
        //w.write_shstrtab();
        //w.write_symbol(&hello);
        //w.write_strtab();
        //
        Ok(ElfObject { buf })
    }
}
