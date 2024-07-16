use iced_x86::code_asm::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub section: String,
    pub offset: u64,
    pub address: u64,
    pub positions: Vec<CodeLabel>,
    pub position_offsets: Vec<usize>,
}

impl Symbol {
    pub fn new(name: &str, section: &str) -> Symbol {
        Symbol {
            name: String::from(name),
            section: String::from(section),
            offset: 0,
            address: 0,
            positions: Vec::new(),
            position_offsets: Vec::new(),
        }
    }

    pub fn add_pos(&mut self, a: &mut CodeAssembler) {
        let mut label = a.create_label();
        a.set_label(&mut label).unwrap();
        self.positions.push(label);
        a.zero_bytes().unwrap();
    }
}
