use super::asm::Asm;
use super::symbol::Symbol;
use iced_x86::code_asm::*;

pub fn test_stack(a: &mut CodeAssembler) -> Result<Asm, IcedError> {
    let mut start = a.create_label();
    a.set_label(&mut start)?;

    a.push(60)?;
    a.push(9)?;
    a.mov(rax, ptr(rsp + 8))?;
    a.mov(rbx, ptr(rsp))?;
    a.add(rax, rbx)?;
    a.push(rax)?;

    a.mov(rax, 1u64)?;
    a.mov(rdi, 1u64)?;
    a.mov(rsi, rsp)?;
    a.mov(rdx, 1u64)?;
    a.syscall()?;

    a.mov(eax, 60)?;
    a.mov(edi, 0)?;
    a.syscall()?;

    let asm = Asm::new(a, &start, None);
    Ok(asm)
}

pub fn hello_world(a: &mut CodeAssembler) -> Result<Asm, IcedError> {
    let mut start = a.create_label();
    let mut data = a.create_label();
    let mut hello = a.create_label();
    let mut hello_sym = Symbol::new("hello", "data");

    a.set_label(&mut start)?;
    a.mov(eax, 1)?;
    a.mov(edi, 1)?;
    hello_sym.add_pos(a);
    a.mov(esi, 0)?;
    a.mov(edx, 15)?;
    a.syscall()?;
    a.mov(eax, 1)?;
    a.mov(edi, 1)?;
    hello_sym.add_pos(a);
    a.mov(esi, 0)?;
    a.mov(edx, 15)?;
    a.syscall()?;
    a.mov(eax, 60)?;
    a.mov(edi, 69)?;
    a.syscall()?;

    a.set_label(&mut data)?;
    a.zero_bytes()?;
    a.set_label(&mut hello)?;
    a.db("Hello, World !\n".as_bytes())?;

    let mut asm = Asm::new(a, &start, Some(&data));
    asm.add_symbol(&hello, hello_sym);
    //println!("{:?}", asm);
    //println!("{:?}", asm.instructions[10]);

    Ok(asm)
}
