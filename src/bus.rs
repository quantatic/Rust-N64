use byteorder::{BigEndian, ByteOrder};

use crate::{
    peripheral_interface::PeripheralInterface, pif::Pif, r4300::Register, rdp::Rdp, rdram::Rdram,
    rsp::Rsp, serial_interface::SerialInterface,
};

#[derive(Debug)]
pub struct Bus {
    rsp: Rsp,
    rdp: Rdp,
    pi: PeripheralInterface,
    pif: Pif,
    serial_interface: SerialInterface,
    rdram: Rdram,
}

impl Bus {
    pub fn new() -> Bus {
        Self {
            rsp: Rsp::new(),
            rdp: Rdp::new(),
            pi: PeripheralInterface::new(),
            pif: Pif::new(),
            serial_interface: SerialInterface::new(),
            rdram: Rdram::new(),
        }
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

    // https://n64brew.dev/wiki/Memory_map
    const PIF_MEMORY_START: u32 = 0x1FC00000;
    const PIF_MEMORY_END: u32 = 0x1FC007FF;

    const RSP_MEMORY_START: u32 = 0x04000000;
    const RSP_MEMORY_END: u32 = 0x040BFFFF;

    const RDP_MEMORY_START: u32 = 0x04100000;
    const RDP_MEMORY_END: u32 = 0x041FFFFF;

    const VI_MEMORY_START: u32 = 0x04400000;
    const VI_MEMORY_END: u32 = 0x044FFFFF;

    const AI_MEMORY_START: u32 = 0x04500000;
    const AI_MEMORY_END: u32 = 0x045FFFFF;

    const PI_CONTROL_MEMORY_START: u32 = 0x04600000;
    const PI_CONTROL_MEMORY_END: u32 = 0x046FFFFF;

    const PI_EXTERNAL_BUS_MEMORY_START: u32 = 0x05000000;
    const PI_EXTERNAL_BUS_MEMORY_END: u32 = 0x1FBFFFFF;

    const RI_MEMORY_START: u32 = 0x04700000;
    const RI_MEMORY_END: u32 = 0x047FFFFF;

    const SI_MEMORY_START: u32 = 0x04800000;
    const SI_MEMORY_END: u32 = 0x048FFFFF;

    fn read_u32_physical(&self, physical_address: u32) -> u32 {
        // All reads must be 32-bit aligned
        assert!(physical_address % 4 == 0);

        let result = match physical_address {
            Self::PIF_MEMORY_START..=Self::PIF_MEMORY_END => {
                self.pif.read_u32_physical(physical_address)
            }
            Self::RSP_MEMORY_START..=Self::RSP_MEMORY_END => {
                self.rsp.read_u32_physical(physical_address)
            }
            Self::RDP_MEMORY_START..=Self::RDP_MEMORY_END => {
                self.rdp.read_u32_physical(physical_address)
            }
            Self::PI_CONTROL_MEMORY_START..=Self::PI_CONTROL_MEMORY_END
            | Self::PI_EXTERNAL_BUS_MEMORY_START..=Self::PI_EXTERNAL_BUS_MEMORY_END => {
                self.pi.read_u32_physical(physical_address)
            }
            Self::RI_MEMORY_START..=Self::RI_MEMORY_END => {
                self.rdram.read_u32_physical(physical_address)
            }
            Self::SI_MEMORY_START..=Self::SI_MEMORY_END => {
                self.serial_interface.read_u32_physical(physical_address)
            }
            _ => todo!("unmapped physical address read {physical_address:#010X}"),
        };

        log::debug!("reading value {result:08X} <- physical address {physical_address:08X}");
        result
    }

    fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        // All writes must be 32-bit aligned
        assert!(physical_address % 4 == 0);

        log::debug!("writing value {value:08X} -> physical address {physical_address:08X}");
        match physical_address {
            Self::PIF_MEMORY_START..=Self::PIF_MEMORY_END => {
                self.pif.write_u32_physical(physical_address, value);
            }
            Self::RSP_MEMORY_START..=Self::RSP_MEMORY_END => {
                self.rsp.write_u32_physical(physical_address, value);
            }
            Self::RDP_MEMORY_START..=Self::RDP_MEMORY_END => {
                self.rdp.write_u32_physical(physical_address, value);
            }
            Self::VI_MEMORY_START..=Self::VI_MEMORY_END => {
                log::warn!("ignoring write of {value:08X} -> VI memory {physical_address:08X}");
            }
            Self::AI_MEMORY_START..=Self::AI_MEMORY_END => {
                log::warn!("ignoring write of {value:08X} -> AI memory {physical_address:08X}");
            }
            Self::PI_CONTROL_MEMORY_START..=Self::PI_CONTROL_MEMORY_END
            | Self::PI_EXTERNAL_BUS_MEMORY_START..=Self::PI_EXTERNAL_BUS_MEMORY_END => {
                self.pi.write_u32_physical(physical_address, value)
            }
            Self::RI_MEMORY_START..=Self::RI_MEMORY_END => {
                self.rdram.write_u32_physical(physical_address, value)
            }
            _ => todo!("unmapped physical address write {value:08X} -> {physical_address:#018X}"),
        }
    }
}
