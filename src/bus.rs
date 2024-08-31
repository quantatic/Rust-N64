use byteorder::{BigEndian, ByteOrder};

use crate::{r4300::Register, rsp::Rsp};

const PIF_ROM: &[u8] = include_bytes!("../bios.bin");

#[derive(Debug)]
pub struct Bus {
    rsp: Rsp,
}

impl Bus {
    pub fn new() -> Bus {
        Self { rsp: Rsp::new() }
    }

    const USER_SEGMENT_START: u32 = 0x00000000;
    const USER_SEGMENT_END: u32 = 0x7FFFFFFF;

    const KERNEL_SEGMENT_0_START: u32 = 0x80000000;
    const KERNEL_SEGMENT_0_END: u32 = 0x9FFFFFFF;

    const KERNEL_SEGMENT_1_START: u32 = 0xA0000000;
    const KERNEL_SEGMENT_1_END: u32 = 0xBFFFFFFF;

    const KERNEL_SUPERVISOR_SEGMENT_START: u32 = 0xC0000000;
    const KERNEL_SUPERVISOR_SEGMENT_END: u32 = 0xDFFFFFFF;

    const KERNEL_SEGMENT_3_START: u32 = 0xE0000000;
    const KERNEL_SEGMENT_3_END: u32 = 0xFFFFFFFF;

    fn virtual_to_physical(&self, virtual_address: u32) -> u32 {
        match virtual_address {
            Self::USER_SEGMENT_START..=Self::USER_SEGMENT_END => todo!("user segment"),
            Self::KERNEL_SEGMENT_0_START..=Self::KERNEL_SEGMENT_0_END => todo!("kernel segment 0"),
            Self::KERNEL_SEGMENT_1_START..=Self::KERNEL_SEGMENT_1_END => {
                virtual_address - Self::KERNEL_SEGMENT_1_START
            }
            Self::KERNEL_SUPERVISOR_SEGMENT_START..=Self::KERNEL_SUPERVISOR_SEGMENT_END => {
                todo!("kernel supervisor segment")
            }
            Self::KERNEL_SEGMENT_3_START..=Self::KERNEL_SEGMENT_3_END => todo!("kernel segment 3"),
            _ => todo!("unmapped virtual address {virtual_address:#018X}"),
        }
    }

    pub fn read_u32_virtual(&self, virtual_address: u32) -> u32 {
        let physical_address = self.virtual_to_physical(virtual_address);
        self.read_u32_physical(physical_address)
    }

    pub fn write_u32_virtual(&mut self, virtual_address: u32, value: u32) {
        let physical_address = self.virtual_to_physical(virtual_address);
        self.write_u32_physical(physical_address, value);
    }

    const PIF_BOOT_ROM_START: u32 = 0x1FC00000;
    const PIF_BOOT_ROM_END: u32 = 0x1FC007BF;

    const RSP_REGISTERS_START: u32 = 0x04040000;
    const RSP_REGISTERS_END: u32 = 0x0410001C;

    fn read_u32_physical(&self, physical_address: u32) -> u32 {
        // All reads must be 32-bit aligned
        assert!(physical_address % 4 == 0);

        let result = match physical_address {
            Self::PIF_BOOT_ROM_START..=Self::PIF_BOOT_ROM_END => {
                let offset = usize::try_from(physical_address - Self::PIF_BOOT_ROM_START).unwrap();
                BigEndian::read_u32(&PIF_ROM[offset..])
            }
            Self::RSP_REGISTERS_START..=Self::RSP_REGISTERS_END => {
                let register_idx =
                    u8::try_from((physical_address - Self::RSP_REGISTERS_START) / 4).unwrap();

                self.rsp.read_register(Register(register_idx))
            }
            _ => todo!("unmapped physical address read {physical_address:#018X}"),
        };

        log::debug!("reading value {result:08X} <- physical address {physical_address:08X}");
        result
    }

    fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        // All writes must be 32-bit aligned
        assert!(physical_address % 4 == 0);

        match physical_address {
            Self::RSP_REGISTERS_START..=Self::RSP_REGISTERS_END => {
                let register_idx =
                    u8::try_from((physical_address - Self::RSP_REGISTERS_START) / 4).unwrap();

                self.rsp.write_register(Register(register_idx), value)
            }
            _ => todo!("unmapped physical address read {physical_address:#018X}"),
        }
    }
}
