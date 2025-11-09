use bitvec::{order::Msb0, view::BitView};
use byteorder::{BigEndian, ByteOrder};

const CARTRIDGE_ROM: &[u8] = include_bytes!("../namco_museum.z64");

#[derive(Debug, Default)]
struct DomainInfo {
    /// The "LATch" value is the number of RCP cycles, minus one, after the address has been sent (falling edge of ALE_L)
    /// and before the first read or write may start (falling edge of /RD or /WR)
    latch: u8,

    /// The "Pulse WiDth" value is the number of RCP cycles, minus one, the /RD or /WR signals are held low
    pulse_width: u8,

    /// The "PaGe Size" value configures how many bytes can be sequentially read/written on the bus before sending the
    /// next base address (Size = 2^(PGS+2) bytes)
    page_size: u8,

    /// The "ReLeaSe" value is the number of RCP cycles, minus one, that the /RD or /WR signals are held high between
    ///each 16-bits of data
    release: u8,
}

impl DomainInfo {
    fn new() -> DomainInfo {
        Self {
            latch: 0x00,
            pulse_width: 0x00,
            page_size: 0x00,
            release: 0x00,
        }
    }
}

/// https://n64brew.dev/wiki/Peripheral_Interface
/// Handles cartridge read/writes.
#[derive(Debug)]
pub struct PeripheralInterface {
    pi_status: u8,
    domain_one_info: DomainInfo,
    domain_two_info: DomainInfo,
}

impl PeripheralInterface {
    pub fn new() -> PeripheralInterface {
        Self {
            pi_status: 0x00,
            domain_one_info: DomainInfo::new(),
            domain_two_info: DomainInfo::new(),
        }
    }
}

impl PeripheralInterface {
    const PI_STATUS_ADDR: u32 = 0x0460_0010;

    const DOMAIN_ONE_LATCH_ADDR: u32 = 0x0460_0014;
    const DOMAIN_ONE_PULSE_WIDTH_ADDR: u32 = 0x0460_0018;
    const DOMAIN_ONE_PAGE_SIZE_ADDR: u32 = 0x0460_001C;
    const DOMAIN_ONE_RELEASE_ADDR: u32 = 0x0460_0020;

    const DOMAIN_TWO_LATCH_ADDR: u32 = 0x0460_0024;
    const DOMAIN_TWO_PULSE_WIDTH_ADDR: u32 = 0x0460_0028;
    const DOMAIN_TWO_PAGE_SIZE_ADDR: u32 = 0x0460_002C;
    const DOMAIN_TWO_RELEASE_ADDR: u32 = 0x0460_0030;

    const CARTRIDGE_ROM_START_ADDR: u32 = 0x1000_0000;
    const CARTRIDGE_ROM_END_ADDR: u32 = 0x1FBF_FFFF;

    pub fn read_u32_physical(&self, physical_address: u32) -> u32 {
        let result = match physical_address {
            Self::PI_STATUS_ADDR => u32::from(self.get_status()),

            Self::DOMAIN_ONE_LATCH_ADDR => u32::from(self.domain_one_info.latch),
            Self::DOMAIN_ONE_PULSE_WIDTH_ADDR => u32::from(self.domain_one_info.pulse_width),
            Self::DOMAIN_ONE_PAGE_SIZE_ADDR => u32::from(self.domain_one_info.page_size),
            Self::DOMAIN_ONE_RELEASE_ADDR => u32::from(self.domain_one_info.release),

            Self::DOMAIN_TWO_LATCH_ADDR => u32::from(self.domain_two_info.latch),
            Self::DOMAIN_TWO_PULSE_WIDTH_ADDR => u32::from(self.domain_one_info.pulse_width),
            Self::DOMAIN_TWO_PAGE_SIZE_ADDR => u32::from(self.domain_two_info.page_size),
            Self::DOMAIN_TWO_RELEASE_ADDR => u32::from(self.domain_two_info.release),

            Self::CARTRIDGE_ROM_START_ADDR..=Self::CARTRIDGE_ROM_END_ADDR => {
                let cartridge_offset = physical_address - Self::CARTRIDGE_ROM_START_ADDR;

                let result = BigEndian::read_u32(
                    &CARTRIDGE_ROM[usize::try_from(cartridge_offset).unwrap()..],
                );

                log::debug!("Cartrige read {result:08X} <- {cartridge_offset:08X}");

                result
            }

            _ => todo!("read PI address {physical_address:08X}"),
        };
        log::debug!("reading value {result:08X} <- PI physical address {physical_address:08X}");
        result
    }

    pub fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        log::debug!("writing value {value:08X} -> PI physical address {physical_address:08X}");
        match physical_address {
            Self::PI_STATUS_ADDR => self.set_status(value as u8),

            Self::DOMAIN_ONE_LATCH_ADDR => {
                self.domain_one_info.latch = value as u8;
            }
            Self::DOMAIN_ONE_PULSE_WIDTH_ADDR => self.domain_one_info.pulse_width = value as u8,
            Self::DOMAIN_ONE_PAGE_SIZE_ADDR => {
                self.domain_one_info.page_size = (value as u8) & 0b111;
            }
            Self::DOMAIN_ONE_RELEASE_ADDR => {
                self.domain_one_info.release = (value as u8) & 0b11;
            }

            Self::DOMAIN_TWO_LATCH_ADDR => self.domain_two_info.latch = value as u8,
            Self::DOMAIN_TWO_PULSE_WIDTH_ADDR => self.domain_two_info.pulse_width = value as u8,
            Self::DOMAIN_TWO_PAGE_SIZE_ADDR => {
                self.domain_two_info.page_size = (value as u8) & 0b111
            }
            Self::DOMAIN_TWO_RELEASE_ADDR => self.domain_two_info.release = (value as u8) & 0b11,

            _ => todo!("write {value:08X} -> PI address {physical_address:08X}"),
        }
    }
}

impl PeripheralInterface {
    fn get_status(&self) -> u8 {
        self.pi_status
    }

    fn set_status(&mut self, value: u8) {
        const RESET_DMA_CONTROLLER_BIT_INDEX: usize = 0;
        const CLEAR_INTERRUPT_BIT_INDEX: usize = 1;

        let write_bits = value.view_bits::<Msb0>();
        if write_bits[RESET_DMA_CONTROLLER_BIT_INDEX] {
            self.reset_dma_controller();
        }

        if write_bits[CLEAR_INTERRUPT_BIT_INDEX] {
            self.set_interrupt(false);
        }
    }
}

impl PeripheralInterface {
    const DMA_BUSY_BIT_INDEX: usize = 0;
    const IO_BUSY_BIT_INDEX: usize = 1;
    const DMA_ERROR_BIT_INDEX: usize = 2;
    const INTERRUPT_BIT_INDEX: usize = 3;

    fn get_dma_busy(&self) -> bool {
        self.pi_status.view_bits::<Msb0>()[Self::DMA_BUSY_BIT_INDEX]
    }

    fn get_io_busy(&self) -> bool {
        self.pi_status.view_bits::<Msb0>()[Self::IO_BUSY_BIT_INDEX]
    }

    fn get_dma_error(&self) -> bool {
        self.pi_status.view_bits::<Msb0>()[Self::DMA_ERROR_BIT_INDEX]
    }

    fn get_interrupt(&self) -> bool {
        self.pi_status.view_bits::<Msb0>()[Self::INTERRUPT_BIT_INDEX]
    }
}

impl PeripheralInterface {
    fn set_interrupt(&mut self, flag: bool) {
        self.pi_status
            .view_bits_mut::<Msb0>()
            .set(Self::INTERRUPT_BIT_INDEX, flag);
    }

    fn reset_dma_controller(&mut self) {
        let status_bits_mut = self.pi_status.view_bits_mut::<Msb0>();

        status_bits_mut.set(Self::DMA_ERROR_BIT_INDEX, false);
        status_bits_mut.set(Self::IO_BUSY_BIT_INDEX, false);
        status_bits_mut.set(Self::DMA_BUSY_BIT_INDEX, false);
    }
}
