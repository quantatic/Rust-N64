use bitvec::{
    order::Msb0,
    ptr::{BitRef, Mut},
    view::BitView as _,
};

use crate::r4300::Register;

#[derive(Debug)]
pub struct Rsp {
    sp_status: u16,
    rsp_interrupt_pending: bool,
}

impl Rsp {
    pub fn new() -> Rsp {
        Self {
            sp_status: 0x0001,            // On power-up, this register contains 0x0001
            rsp_interrupt_pending: false, // controlled via status register, but not written directly via status register
        }
    }

    pub fn read_register(&self, register: Register) -> u32 {
        let register_value = match register {
            Register(4) => u32::from(self.read_status()),
            Register(5) => u32::from(self.get_dma_full()), // Report whether there is a pending DMA transfer (mirror of DMA_FULL bit of SP_STATUS)
            Register(6) => u32::from(self.get_dma_busy()), // Report whether there is a DMA transfer in progress (mirror of DMA_BUSY bit of SP_STATUS)
            _ => todo!("read RSP register {register:?}"),
        };
        log::debug!("reading value {register_value:08X} <- RSP {register:?}");

        register_value
    }

    pub fn write_register(&mut self, register: Register, value: u32) {
        match register {
            Register(4) => self.write_status(value),
            _ => todo!("write RSP register {register:?}"),
        };
    }
}

impl Rsp {
    const RSP_HALTED_BIT_INDEX: usize = 0;
    const RSP_BROKE_BIT_INDEX: usize = 1;
    const DMA_BUSY_BIT_INDEX: usize = 2;
    const DMA_FULL_BIT_INDEX: usize = 3;
    const IO_FULL_BIT_INDEX: usize = 4;
    const SINGLE_STEP_MODE_BIT_INDEX: usize = 5;
    const INTERRUPT_ON_BREAK_BIT_INDEX: usize = 6;
    const SIGNAL_0_SET_BIT_INDEX: usize = 7;
    const SIGNAL_1_SET_BIT_INDEX: usize = 8;
    const SIGNAL_2_SET_BIT_INDEX: usize = 9;
    const SIGNAL_3_SET_BIT_INDEX: usize = 10;
    const SIGNAL_4_SET_BIT_INDEX: usize = 11;
    const SIGNAL_5_SET_BIT_INDEX: usize = 12;
    const SIGNAL_6_SET_BIT_INDEX: usize = 13;
    const SIGNAL_7_SET_BIT_INDEX: usize = 14;

    fn read_status(&self) -> u16 {
        self.sp_status
    }

    fn write_status(&mut self, value: u32) {
        const CLEAR_HALT_BIT_INDEX: usize = 0;
        const SET_HALT_BIT_INDEX: usize = 1;
        const CLEAR_BROKE_BIT_INDEX: usize = 2;
        const CLEAR_INTERRUPT_BIT_INDEX: usize = 3;
        const SET_INTERRUPT_BIT_INDEX: usize = 4;
        const CLEAR_SINGLE_STEP_BIT_INDEX: usize = 5;
        const SET_SINGLE_STEP_BIT_INDEX: usize = 6;
        const CLEAR_INTERRUPT_ON_BREAK_BIT_INDEX: usize = 7;
        const SET_INTERRUPT_ON_BREAK_BIT_INDEX: usize = 8;

        const CLEAR_SIGNAL_0_BIT_INDEX: usize = 9;
        const SET_SIGNAL_0_BIT_INDEX: usize = 10;
        const CLEAR_SIGNAL_1_BIT_INDEX: usize = 11;
        const SET_SIGNAL_1_BIT_INDEX: usize = 12;
        const CLEAR_SIGNAL_2_BIT_INDEX: usize = 13;
        const SET_SIGNAL_2_BIT_INDEX: usize = 14;
        const CLEAR_SIGNAL_3_BIT_INDEX: usize = 15;
        const SET_SIGNAL_3_BIT_INDEX: usize = 16;
        const CLEAR_SIGNAL_4_BIT_INDEX: usize = 17;
        const SET_SIGNAL_4_BIT_INDEX: usize = 18;
        const CLEAR_SIGNAL_5_BIT_INDEX: usize = 19;
        const SET_SIGNAL_5_BIT_INDEX: usize = 20;
        const CLEAR_SIGNAL_6_BIT_INDEX: usize = 21;
        const SET_SIGNAL_6_BIT_INDEX: usize = 22;
        const CLEAR_SIGNAL_7_BIT_INDEX: usize = 23;
        const SET_SIGNAL_7_BIT_INDEX: usize = 24;

        log::debug!("before status write of {value:08X}: {self:?}");
        let mut handle_update =
            |clear: bool, set: bool, handle_update: fn(&mut Self, value: bool)| {
                // Skip updating if _either_ clear and set are both true or both false.
                if clear && !set {
                    handle_update(self, false);
                } else if set && !clear {
                    handle_update(self, true);
                }
            };

        let write_bits = value.view_bits::<Msb0>();

        handle_update(
            write_bits[CLEAR_HALT_BIT_INDEX],
            write_bits[SET_HALT_BIT_INDEX],
            Self::set_rsp_halted,
        );
        handle_update(
            write_bits[CLEAR_BROKE_BIT_INDEX],
            false,
            Self::set_rsp_broke,
        );
        handle_update(
            write_bits[CLEAR_INTERRUPT_BIT_INDEX],
            write_bits[SET_INTERRUPT_BIT_INDEX],
            Self::set_interrupt,
        );
        handle_update(
            write_bits[CLEAR_SINGLE_STEP_BIT_INDEX],
            write_bits[SET_SINGLE_STEP_BIT_INDEX],
            Self::set_single_step_mode,
        );
        handle_update(
            write_bits[CLEAR_INTERRUPT_ON_BREAK_BIT_INDEX],
            write_bits[SET_INTERRUPT_ON_BREAK_BIT_INDEX],
            Self::set_interrupt_on_break,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_0_BIT_INDEX],
            write_bits[SET_SIGNAL_0_BIT_INDEX],
            Self::set_signal_0_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_1_BIT_INDEX],
            write_bits[SET_SIGNAL_1_BIT_INDEX],
            Self::set_signal_1_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_2_BIT_INDEX],
            write_bits[SET_SIGNAL_2_BIT_INDEX],
            Self::set_signal_2_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_3_BIT_INDEX],
            write_bits[SET_SIGNAL_3_BIT_INDEX],
            Self::set_signal_3_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_4_BIT_INDEX],
            write_bits[SET_SIGNAL_4_BIT_INDEX],
            Self::set_signal_4_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_5_BIT_INDEX],
            write_bits[SET_SIGNAL_5_BIT_INDEX],
            Self::set_signal_5_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_6_BIT_INDEX],
            write_bits[SET_SIGNAL_6_BIT_INDEX],
            Self::set_signal_6_set,
        );
        handle_update(
            write_bits[CLEAR_SIGNAL_7_BIT_INDEX],
            write_bits[SET_SIGNAL_7_BIT_INDEX],
            Self::set_signal_7_set,
        );

        log::debug!("after status write of {value:08X}: {self:?}");
    }
}

impl Rsp {
    fn get_rsp_halted(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::RSP_HALTED_BIT_INDEX]
    }

    fn get_rsp_broke(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::RSP_BROKE_BIT_INDEX]
    }

    fn get_dma_busy(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::DMA_BUSY_BIT_INDEX]
    }

    fn get_dma_full(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::DMA_FULL_BIT_INDEX]
    }

    fn get_io_full(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::IO_FULL_BIT_INDEX]
    }

    fn get_single_step_mode(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SINGLE_STEP_MODE_BIT_INDEX]
    }

    fn get_interrupt_on_break(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::INTERRUPT_ON_BREAK_BIT_INDEX]
    }

    fn get_signal_0_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_0_SET_BIT_INDEX]
    }

    fn get_signal_1_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_1_SET_BIT_INDEX]
    }

    fn get_signal_2_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_2_SET_BIT_INDEX]
    }

    fn get_signal_3_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_3_SET_BIT_INDEX]
    }

    fn get_signal_4_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_4_SET_BIT_INDEX]
    }

    fn get_signal_5_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_5_SET_BIT_INDEX]
    }

    fn get_signal_6_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_6_SET_BIT_INDEX]
    }

    fn get_signal_7_set(&self) -> bool {
        self.sp_status.view_bits::<Msb0>()[Self::SIGNAL_7_SET_BIT_INDEX]
    }
}

impl Rsp {
    fn set_rsp_halted(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::RSP_HALTED_BIT_INDEX, flag)
    }

    fn set_rsp_broke(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::RSP_BROKE_BIT_INDEX, flag)
    }

    fn set_dma_busy(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::DMA_BUSY_BIT_INDEX, flag)
    }

    fn set_dma_full(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::DMA_FULL_BIT_INDEX, flag)
    }

    fn set_io_full(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::IO_FULL_BIT_INDEX, flag)
    }

    fn set_single_step_mode(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SINGLE_STEP_MODE_BIT_INDEX, flag)
    }

    fn set_interrupt_on_break(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::INTERRUPT_ON_BREAK_BIT_INDEX, flag)
    }

    fn set_signal_0_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_0_SET_BIT_INDEX, flag)
    }

    fn set_signal_1_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_1_SET_BIT_INDEX, flag)
    }

    fn set_signal_2_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_2_SET_BIT_INDEX, flag)
    }

    fn set_signal_3_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_3_SET_BIT_INDEX, flag)
    }

    fn set_signal_4_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_4_SET_BIT_INDEX, flag)
    }

    fn set_signal_5_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_5_SET_BIT_INDEX, flag)
    }

    fn set_signal_6_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_6_SET_BIT_INDEX, flag)
    }

    fn set_signal_7_set(&mut self, flag: bool) {
        self.sp_status
            .view_bits_mut::<Msb0>()
            .set(Self::SIGNAL_7_SET_BIT_INDEX, flag)
    }

    fn set_interrupt(&mut self, flag: bool) {
        self.rsp_interrupt_pending = flag;
    }
}
