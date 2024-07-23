use super::utils::get_str_from_offset;
use super::writer::ElfWriter;
use std::fs;

#[test]
fn hello() {
    let text = [
        0xb8, 0x01, 0x00, 0x00, 0x00, 0xbf, 0x01, 0x00, 0x00, 0x00, 0x48, 0xbe, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xba, 0x06, 0x00, 0x00, 0x00, 0x0f, 0x05, 0xb8, 0x3c, 0x00,
        0x00, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x05,
    ];
    let data = b"hello\n";
    assert_eq!(text.len(), 0x27);
    assert_eq!(data.len(), 0x6);

    let mut w = ElfWriter::new();
    w.new_fh(1, 0, 0, 0x40);
    w.new_shstrtab_sh(0, 0x246);
    w.new_progdata_sh(".text", &text, 0x6, 0, 0x200, 0x40);
    w.new_progdata_sh(".data", data, 0x3, 0, 0x240, 0x40);
    let buf = w.write();
    //assert_eq!(buf.len(), 64 + 4 * 64 + 1 + ".shstrtab".len() + 1);
    //assert_eq!(w.shstrtab, ["", ".shstrtab", ".text", ".data"]);

    fs::write("./test.o", buf).unwrap();
}

#[test]
fn get_str_from_offset_test() {
    let strtab = vec!["", ".shstrtab", ".text", ".data"];

    assert_eq!(get_str_from_offset(1, &strtab), ".shstrtab");
    assert_eq!(get_str_from_offset(0x11, &strtab), ".data");
}
