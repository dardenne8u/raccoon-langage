use super::write::Write;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct FileHeader {
    pub ei_magic: [u8; 4],
    pub ei_class: u8,
    pub ei_data: u8,
    pub ei_version: u8,
    pub ei_osabi: u8,
    pub ei_abiversion: u8,
    pub e_type: u16,
    pub e_machine: u16,
    pub e_version: u32,
    pub e_entry: u64,
    pub e_phoff: u64,
    pub e_shoff: u64,
    pub e_flags: u32,
    pub e_ehsize: u16,
    pub e_phentsize: u16,
    pub e_phnum: u16,
    pub e_shentsize: u16,
    pub e_shnum: u16,
    pub e_shstrndx: u16,
}

impl FileHeader {
    pub fn new(
        e_type: u16,
        e_entry: u64,
        e_phoff: u64,
        e_shoff: u64,
        e_phnum: u16,
        e_shnum: u16,
    ) -> FileHeader {
        FileHeader {
            ei_magic: [0x7F, 0x45, 0x4c, 0x46],
            ei_class: 2,
            ei_data: 1,
            ei_version: 1,
            ei_osabi: 0,
            ei_abiversion: 0,
            e_type,
            e_machine: 0x3E,
            e_version: 1,
            e_entry,
            e_phoff,
            e_shoff,
            e_flags: 0,
            e_ehsize: 0x40,
            e_phentsize: 0x38,
            e_phnum,
            e_shentsize: 0x40,
            e_shnum,
            e_shstrndx: 0,
        }
    }

    pub fn null() -> FileHeader {
        FileHeader {
            ei_magic: [0, 0, 0, 0],
            ei_class: 0,
            ei_data: 0,
            ei_version: 0,
            ei_osabi: 0,
            ei_abiversion: 0,
            e_type: 0,
            e_machine: 0,
            e_version: 0,
            e_entry: 0,
            e_phoff: 0,
            e_shoff: 0,
            e_flags: 0,
            e_ehsize: 0,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: 0,
            e_shnum: 0,
            e_shstrndx: 0,
        }
    }
}

impl Write for FileHeader {
    fn write(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&self.ei_magic);
        buf.extend_from_slice(&self.ei_class.to_le_bytes());
        buf.extend_from_slice(&self.ei_data.to_le_bytes());
        buf.extend_from_slice(&self.ei_version.to_le_bytes());
        buf.extend_from_slice(&self.ei_osabi.to_le_bytes());
        buf.extend_from_slice(&self.ei_abiversion.to_le_bytes());
        buf.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
        buf.extend_from_slice(&self.e_type.to_le_bytes());
        buf.extend_from_slice(&self.e_machine.to_le_bytes());
        buf.extend_from_slice(&self.e_version.to_le_bytes());
        buf.extend_from_slice(&self.e_entry.to_le_bytes());
        buf.extend_from_slice(&self.e_phoff.to_le_bytes());
        buf.extend_from_slice(&self.e_shoff.to_le_bytes());
        buf.extend_from_slice(&self.e_flags.to_le_bytes());
        buf.extend_from_slice(&self.e_ehsize.to_le_bytes());
        buf.extend_from_slice(&self.e_phentsize.to_le_bytes());
        buf.extend_from_slice(&self.e_phnum.to_le_bytes());
        buf.extend_from_slice(&self.e_shentsize.to_le_bytes());
        buf.extend_from_slice(&self.e_shnum.to_le_bytes());
        buf.extend_from_slice(&self.e_shstrndx.to_le_bytes());
        buf
    }
}

impl Default for FileHeader {
    fn default() -> Self {
        FileHeader::null()
    }
}
