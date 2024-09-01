use clap::Parser;
use codegen::assembler::*;
use elf::{
    symbol::{Binding, Symbol, Type},
    writer::Elf,
};
use iced_x86::code_asm::*;
use lexer::source_code::SourceCode;
use parser::{
    abstract_syntax_tree::VariableType, parser::Parser as RaccoonParser,
    statement::Statement::VariableDeclarationStatement,
};
use std::fs;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = String::from("a.out"))]
    output: String,

    #[arg(long = "exp", default_value_t = false)]
    experimental: bool,

    file: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let content = fs::read_to_string("./test.rc").expect("File not found!");
    let binding = SourceCode {
        source_code: content.clone(),
        source_name: "test.rc".to_string(),
        new_line_ranges: vec![],
    };
    let mut parser = RaccoonParser::new(&binding);
    let mut ta = CodeAssembler::new(64).unwrap();

    let prog = parser.parse_program().expect("Failed to parse something!");
    if parser.have_error() {
        parser.print_error();
    }

    let mut stack = Stack::new();

    for statement in prog.declarations {
        println!("{:?}\n", statement);
        match statement {
            VariableDeclarationStatement {
                identifier,
                variable_type,
                expression,
            } => {
                let identifier = identifier.unwrap();
                let vtype = variable_type.unwrap();
                let expression = expression.unwrap();

                match vtype {
                    VariableType::Integer => {
                        eval_int(&ta, expression.clone());
                        let val = Integer::new(&identifier, eval_int(&ta, expression.clone()));
                        println!("{:?}\n", val);
                        stack.push(Box::new(val.clone()));
                        ta.push(val.value)?;
                    }
                    // VariableType::Float => {
                    //     let val = Float::new(&identifier, eval_float(expression));
                    //     stack.push(Box::new(val));
                    // }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    if !args.experimental {
        nasm_assemble(&args.file, &args.output);
    } else {
        // let text = [
        //     0xb8, 0x01, 0x00, 0x00, 0x00, 0xbf, 0x01, 0x00, 0x00, 0x00, 0x48, 0xbe, 0x00, 0x00,
        //     0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xba, 0x06, 0x00, 0x00, 0x00, 0x0f, 0x05, 0xb8,
        //     0x3c, 0x00, 0x00, 0x00, 0xbf, 0x02, 0x00, 0x00, 0x00, 0x0f, 0x05,
        // ];
        let ip = 0;
        let text = ta.assemble(ip).unwrap();
        let data = b"hello\n";

        let mut w = Elf::new();
        w.new_fh(1, 0, 0);
        w.new_shstrtab_sh(0);
        let text_ndx = w.new_progdata_sh(".text", &text, 0x6, 0, 0x40);
        w.new_progdata_sh(".data", data, 0x3, 0, 0x40);
        let strtab_index = w.new_strtab_sh(0);
        w.new_symtab(strtab_index as u32, 0);
        w.new_relatab(".rela.text", 0);
        Symbol::add(
            &mut w,
            Some("_start"),
            text_ndx,
            Type::NoType,
            Binding::Global,
        );
        let buf = w.write();

        fs::write(&args.file, buf).unwrap();
    }
    Ok(())
}
