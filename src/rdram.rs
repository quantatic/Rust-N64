#[derive(Debug)]
pub struct Rdram {}

impl Rdram {
    pub fn new() -> Rdram {
        Self {}
    }

    const RI_MODE_ADDRESS: u32 = 0x0470_0000;
    const RI_CONFIG_ADDRESS: u32 = 0x0470_0004;
    const RI_CURRENT_LOAD_ADDRESS: u32 = 0x0470_0008;
    const RI_SELECT_ADDRESS: u32 = 0x0470_000C;
    const RI_REFRESH_ADDRESS: u32 = 0x0470_0010;
    const RI_LATENCY_ADDRESS: u32 = 0x0470_0014;
    const RI_ERROR_ADDRESS: u32 = 0x0470_0018;
    const RI_BANK_STATUS_ADDRESS: u32 = 0x0470_001C;

    pub fn read_u32_physical(&self, physical_address: u32) -> u32 {
        match physical_address {
            Self::RI_MODE_ADDRESS => 0x00,
            Self::RI_CONFIG_ADDRESS => 0x00,
            Self::RI_CURRENT_LOAD_ADDRESS => 0x00,
            Self::RI_SELECT_ADDRESS => 0x00,
            Self::RI_REFRESH_ADDRESS => 0x00,
            Self::RI_LATENCY_ADDRESS => 0x00,
            // These appear to be the only registers with meaningful effects on emulation.
            Self::RI_ERROR_ADDRESS => todo!("read RI error register"),
            Self::RI_BANK_STATUS_ADDRESS => todo!("read RI bank status register"),
            _ => todo!("RDRAM read <- {physical_address:08X}"),
        }
    }

    pub fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        match physical_address {
            Self::RI_MODE_ADDRESS => {}
            Self::RI_CONFIG_ADDRESS => {}
            Self::RI_CURRENT_LOAD_ADDRESS => {}
            Self::RI_SELECT_ADDRESS => {}
            Self::RI_REFRESH_ADDRESS => {}
            Self::RI_LATENCY_ADDRESS => {}
            // These appear to be the only registers with meaningful effects on emulation.
            Self::RI_ERROR_ADDRESS => todo!("write {value:08X} -> RI error register"),
            Self::RI_BANK_STATUS_ADDRESS => todo!("write {value:08X} -> RI bank status register"),
            _ => todo!("RDRAM write {value:08X} -> {physical_address:08X}"),
        }
    }
}
