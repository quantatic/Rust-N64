#[derive(Debug)]
pub struct Rdp {
    status: u16,
}

impl Rdp {
    pub fn new() -> Rdp {
        Self { status: 0x0000 }
    }
}

impl Rdp {
    const RDP_STATUS_ADDR: u32 = 0x0410_000C;

    pub fn read_u32_physical(&self, physical_address: u32) -> u32 {
        match physical_address {
            Self::RDP_STATUS_ADDR => u32::from(self.status),
            _ => todo!("RDP read {physical_address:08X}"),
        }
    }

    pub fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        match physical_address {
            Self::RDP_STATUS_ADDR => todo!("write {value:08X} -> RDP status"),
            _ => todo!("RDP write {value:08X} -> {physical_address:08X}"),
        }
    }
}
