use clap::Parser;
use codegen::assembler::*;
use codegen::elf::*;
use codegen::linker::*;
use iced_x86::code_asm::CodeAssembler;
use std::fs;
use std::os::unix::fs::PermissionsExt;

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

    if args.experimental == false {
        nasm_assemble(&args.file, &args.output);
    } else if args.v2 == true {
        let obj = ElfObject::new().unwrap();
        fs::write(&args.file, obj.buf).unwrap();
    } else {
        let mut a = CodeAssembler::new(64).unwrap();
        let link_opts = LinkOpts {
            base_addr: 0x400000,
            alignment: 0x1000,
        };

        let mut asm = test_stack(&mut a).unwrap();
        let mut object = Elf::new(&asm, &link_opts);
        link_elf(&mut asm, &mut object, &link_opts);

        fs::write(&args.file, object.buf).unwrap();
        let mut perms = fs::metadata(&args.file).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&args.file, perms).unwrap();
    }
}
