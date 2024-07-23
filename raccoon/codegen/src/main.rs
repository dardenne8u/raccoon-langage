use clap::Parser;
use codegen::assembler::*;
use elf::{
    symbol::{Symbol, SymbolBinding, SymbolType},
    writer::ElfWriter,
};
use std::fs;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = String::from("a.out"))]
    output: String,

    #[arg(long = "exp", default_value_t = false)]
    experimental: bool,

    #[arg(long = "v2", default_value_t = false)]
    v2: bool,

    file: String,
}

fn main() {
    let args = Args::parse();

    if !args.experimental {
        nasm_assemble(&args.file, &args.output);
    } else {
        let text = [
            0xb8, 0x01, 0x00, 0x00, 0x00, 0xbf, 0x01, 0x00, 0x00, 0x00, 0x48, 0xbe, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xba, 0x06, 0x00, 0x00, 0x00, 0x0f, 0x05, 0xb8,
            0x3c, 0x00, 0x00, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x05,
        ];
        let data = b"hello\n";

        let mut w = ElfWriter::new();
        w.new_fh(1, 0, 0, 0x40);
        w.new_shstrtab_sh(0, 0x246);
        w.new_progdata_sh(".text", &text, 0x6, 0, 0x200, 0x40);
        w.new_progdata_sh(".data", data, 0x3, 0, 0x240, 0x40);
        let strtab_index = w.new_strtab_sh(0, 0x2cd);
        w.new_symtab(strtab_index as u32, 0, 0x26d);
        Symbol::add(
            &mut w,
            Some("_start"),
            0,
            SymbolType::NoType,
            SymbolBinding::Global,
        );
        let buf = w.write();

        fs::write(&args.file, buf).unwrap();
    }
}
