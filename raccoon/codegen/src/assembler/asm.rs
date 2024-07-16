use super::symbol::Symbol;
use iced_x86::{code_asm::*, BlockEncoderOptions};

#[derive(Debug)]
pub struct Asm {
    pub start: u64,
    pub data: Option<u64>,
    pub text_size: usize,
    pub data_size: Option<usize>,
    pub symbols: Vec<Symbol>,
    asm_result: Box<CodeAssemblerResult>,
}

pub fn lazy_assemble(_buffer: Vec<u8>) {}

impl Asm {
    pub fn new(a: &mut CodeAssembler, start: &CodeLabel, data: Option<&CodeLabel>) -> Self {
        let result = a
            .assemble_options(0, BlockEncoderOptions::RETURN_NEW_INSTRUCTION_OFFSETS)
            .unwrap();
        let bytes = result.inner.code_buffer.clone();
        let start = result.label_ip(&start).unwrap();

        match data {
            Some(data) => {
                let data = result.label_ip(data).unwrap();
                Asm {
                    start,
                    data: Some(data),
                    text_size: data as usize,
                    data_size: Some(bytes.len() - data as usize),
                    symbols: Vec::new(),
                    asm_result: Box::new(result),
                }
            }
            None => Asm {
                start,
                data: None,
                text_size: bytes.len(),
                data_size: None,
                symbols: Vec::new(),
                asm_result: Box::new(result),
            },
        }
    }

    pub fn get_instructions(&self) -> &Vec<u8> {
        self.asm_result.inner.code_buffer.as_ref()
    }

    pub fn add_symbol(&mut self, label: &CodeLabel, symbol: Symbol) {
        let indexs: Vec<usize> = symbol
            .positions
            .iter()
            .map(|x| self.asm_result.label_ip(&x).unwrap() as usize)
            .collect();
        self.symbols.push(Symbol {
            name: symbol.name,
            section: symbol.section,
            address: 0,
            offset: self.asm_result.label_ip(label).unwrap(),
            positions: symbol.positions,
            position_offsets: indexs,
        });
    }
}
