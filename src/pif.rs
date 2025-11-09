use bitvec::{
    order::{Lsb0, Msb0},
    view::BitView,
};
use byteorder::{BigEndian, ByteOrder};

const PIF_ROM: &[u8] = include_bytes!("../bios.bin");

const EXPECTED_IPL2_CHECKSUM: u64 = 0xA536C0F1D859;

#[derive(Debug, PartialEq, Eq)]
enum Ipl2ChecksumState {
    Waiting,
    Acquired(u64),
    Validated,
}

#[derive(Debug)]
pub struct Pif {
    ram: [u8; 0x3F],
    rom_accessible: bool, // writing 0x10 to command byte locks ROM access
    command_byte: u8,
    ipl2_checksum: Ipl2ChecksumState,
}

impl Pif {
    pub fn new() -> Pif {
        // D7, FC, 79, 5D, DC, 2
        let mut ram = [0x00; 0x3F];
        BigEndian::write_u32(&mut ram[0x24..], 0x3F);

        Self {
            ram,
            rom_accessible: true,
            command_byte: 0x00,
            ipl2_checksum: Ipl2ChecksumState::Waiting,
        }
    }
}

// https://n64brew.dev/wiki/Peripheral_Interface
impl Pif {
    const PIF_ROM_START: u32 = 0x1FC00000;
    const PIF_ROM_END: u32 = 0x1FC007BF;

    const PIF_RAM_START: u32 = 0x1FC007C0;
    const PIF_RAM_END: u32 = 0x1FC007FF;

    pub fn read_u32_physical(&self, physical_address: u32) -> u32 {
        match physical_address {
            Self::PIF_ROM_START..=Self::PIF_ROM_END => {
                assert!(
                    self.rom_accessible,
                    "attempted to read PIF rom after locking"
                );

                let rom_offset = physical_address - Self::PIF_ROM_START;
                BigEndian::read_u32(&PIF_ROM[usize::try_from(rom_offset).unwrap()..])
            }
            Self::PIF_RAM_START..=Self::PIF_RAM_END => {
                let ram_offset = physical_address - Self::PIF_RAM_START;

                // Command byte RAM write
                if ram_offset == 0x3C {
                    u32::from_be_bytes([
                        self.ram[0x3C],
                        self.ram[0x3D],
                        self.ram[0x3E],
                        self.command_byte,
                    ])
                } else {
                    let result =
                        BigEndian::read_u32(&self.ram[usize::try_from(ram_offset).unwrap()..]);
                    result
                }
            }
            _ => unimplemented!("PIF read from {physical_address:08X}"),
        }
    }

    pub fn write_u32_physical(&mut self, physical_address: u32, value: u32) {
        match physical_address {
            Self::PIF_RAM_START..=Self::PIF_RAM_END => {
                let ram_offset = physical_address - Self::PIF_RAM_START;

                // Command byte RAM write
                // https://github.com/GenericHeroGuy/pif-sm5-rom/blob/main/cmodel.c#L464
                //
                // Technically, the logic is a bit more complex here (but we ignore that for now).
                if ram_offset == 0x3C {
                    let [byte_one, byte_two, byte_three, mut new_command_byte] =
                        value.to_be_bytes();

                    log::info!("got command byte write of 0x{new_command_byte:02X}");
                    log::info!("current ram contents: {:02X?}", self.ram);

                    self.ram[0x3C] = byte_one;
                    self.ram[0x3D] = byte_two;
                    self.ram[0x3E] = byte_three;

                    const CONFIGURE_JOYBUS_COMMAND_BIT_IDX: usize = 0;
                    const CHALLENGE_RESPONSE_BIT_IDX: usize = 1;
                    const TERMINATE_BOOT_PROCESS_BIT_IDX: usize = 3;
                    const ROM_LOCKOUT_BIT_IDX: usize = 4;
                    const ACQUIRE_CHECKSUM_BIT_IDX: usize = 5;
                    const RUN_CHECKSUM_BIT_IDX: usize = 6;
                    const PIF_ACK_BIT_IDX: usize = 7; // Set after command 0x20 is processed

                    // "6 byte checksum at offset 0x32 in PIF-RAM"
                    const IPL2_CHECKSUM_OFFSET: usize = 0x32;

                    let new_command_byte_view = new_command_byte.view_bits_mut::<Lsb0>();
                    let old_command_byte_view = self.command_byte.view_bits::<Lsb0>();

                    if new_command_byte_view[CONFIGURE_JOYBUS_COMMAND_BIT_IDX]
                        && !old_command_byte_view[CONFIGURE_JOYBUS_COMMAND_BIT_IDX]
                    {
                        todo!("PIF configure joybus");
                    }

                    if new_command_byte_view[CHALLENGE_RESPONSE_BIT_IDX]
                        && !old_command_byte_view[CHALLENGE_RESPONSE_BIT_IDX]
                    {
                        todo!("PIF challenge response");
                    }

                    if new_command_byte_view[TERMINATE_BOOT_PROCESS_BIT_IDX]
                        && !old_command_byte_view[TERMINATE_BOOT_PROCESS_BIT_IDX]
                    {
                        todo!("PIF terminate boot process");
                    }

                    if new_command_byte_view[ROM_LOCKOUT_BIT_IDX]
                        && !old_command_byte_view[ROM_LOCKOUT_BIT_IDX]
                    {
                        log::warn!("locking out PIF ROM");
                        self.rom_accessible = false;
                    }

                    if new_command_byte_view[ACQUIRE_CHECKSUM_BIT_IDX]
                        && !old_command_byte_view[ACQUIRE_CHECKSUM_BIT_IDX]
                    {
                        assert_eq!(self.ipl2_checksum, Ipl2ChecksumState::Waiting);

                        let acquired_checksum_value =
                            BigEndian::read_u48(&self.ram[IPL2_CHECKSUM_OFFSET..]);
                        log::warn!("Acquired IPL checksum value {acquired_checksum_value:06X}");
                        self.ipl2_checksum = Ipl2ChecksumState::Acquired(acquired_checksum_value);
                        new_command_byte_view.set(PIF_ACK_BIT_IDX, true); // Once acquire checksum has completed, set the 0x80 (ACK) bit high.
                    }

                    if new_command_byte_view[RUN_CHECKSUM_BIT_IDX]
                        && !old_command_byte_view[RUN_CHECKSUM_BIT_IDX]
                    {
                        let &Ipl2ChecksumState::Acquired(acquired_checksum_value) =
                            &self.ipl2_checksum
                        else {
                            panic!("attempting to run IPL2 checksum validation when checksum bit has not yet been acquired");
                        };

                        assert_eq!(acquired_checksum_value, EXPECTED_IPL2_CHECKSUM);
                        log::warn!("validated PIF checksum value of {EXPECTED_IPL2_CHECKSUM:06X}");

                        // Clear the high nibble of the command byte.
                        new_command_byte_view.set(ACQUIRE_CHECKSUM_BIT_IDX, false); // ACK acquire checksum
                        new_command_byte_view.set(ROM_LOCKOUT_BIT_IDX, false); // ACK rom lockout
                        new_command_byte_view.set(RUN_CHECKSUM_BIT_IDX, false); // ACK checksum run
                        new_command_byte_view.set(PIF_ACK_BIT_IDX, false); // Once run checksum has been initiated, clear the 0x80 (ACK) bit.
                    }

                    self.command_byte = new_command_byte;
                } else {
                    BigEndian::write_u32(
                        &mut self.ram[usize::try_from(ram_offset).unwrap()..],
                        value,
                    )
                }
            }
            _ => unimplemented!("PIF write of {value:08X} -> {physical_address:08X}"),
        }
    }
}
