#[derive(Debug)]
pub struct SerialInterface {}

/// Technically all reads/writes to the PIF go through this type, but we keep them separate for now for simplicity.
impl SerialInterface {
    pub fn new() -> SerialInterface {
        Self {}
    }
}

impl SerialInterface {
    const SI_STATUS_ADDR: u32 = 0x0480_0018;

    pub fn read_u32_physical(&self, physical_address: u32) -> u32 {
        match physical_address {
            // https://n64brew.dev/wiki/Serial_Interface#0x0480_0018_-_SI_STATUS
            Self::SI_STATUS_ADDR => 0x00000000, // We mock out this field for now.
            _ => todo!("SI read from {physical_address:08X}"),
        }
    }
}
