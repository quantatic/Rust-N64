use bitvec::{bitarr, bits, field::BitField, order::Msb0, slice::BitSlice, view::BitView, BitArr};

use crate::{
    bus::Bus,
    r4300::{
        self, ImmediateInstruction, Instruction, Register, RegisterInstruction, LINK_REGISTER,
    },
};

const POWER_ON_PC: u32 = 0xBFC00000;

#[derive(Debug)]
pub struct Cpu {
    gprs: [u32; 32],
    cop_ctrs: [u32; 32],

    program_counter: u32,
    hi: u32,
    lo: u32,

    bus: Bus,
    /// If the delay slot has a pending jump, we execute the next instruction and _then_ perform the jump.
    delay_slot: Option<u32>,
}

impl Cpu {
    fn read_register(&self, register: Register) -> u32 {
        let register_idx = register.0;

        let result = self.gprs[usize::from(register_idx)];
        log::debug!("reading value {result:08X} <- GPR {register:02X?}");

        if register_idx == 0 {
            assert_eq!(result, 0);
        }

        result
    }

    fn write_register(&mut self, register: Register, value: u32) {
        let register_idx = register.0;

        log::debug!("writing value {value:08X} -> GPR {register:02X?}");
        if register_idx != 0 {
            self.gprs[usize::from(register_idx)] = value;
        }
    }

    fn write_cop_ctr(&mut self, register: Register, value: u32) {
        let register_idx = register.0;

        log::debug!("writing value {value:08X} -> COP CTR {register:?}");

        self.cop_ctrs[usize::from(register_idx)] = value;
    }
}

impl Cpu {
    pub fn new() -> Cpu {
        Self {
            gprs: [0u32; 32],
            cop_ctrs: [0u32; 32],
            program_counter: POWER_ON_PC,
            hi: 0x00000000,
            lo: 0x00000000,

            bus: Bus::new(),
            delay_slot: None,
        }
    }

    pub fn fetch_decode_execute(&mut self) {
        let delay_slot = self.delay_slot.take();

        log::debug!(
            "getting instruction opcode at PC {:08X}",
            self.program_counter
        );
        let instruction_opcode = self.bus.read_u32_virtual(self.program_counter);

        let Some(decoded_instruction) = r4300::decode(instruction_opcode) else {
            panic!("failed to decode instruction with opcode {instruction_opcode:08X}");
        };

        log::info!("decoded {decoded_instruction:08X?} <- {instruction_opcode:08X}");

        self.execute(decoded_instruction);

        // If we had a delay slot pending before the current instruction, that means that the currently executed
        // instruction was the instruction in the delay slot. After this instruction is executed, we have completed the
        // delay slot, and therefore we actually execute the branch.
        if let Some(delay_slot_branch_address) = delay_slot {
            log::debug!("had jump in delay slot, jumping to {delay_slot_branch_address:08X}");
            self.program_counter = delay_slot_branch_address
        } else {
            self.program_counter += 4;
        };
    }

    // https://datasheets.chipdb.org/NEC/Vr-Series/Vr43xx/U10504EJ7V0UMJ1.pdf
    pub fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::RegisterInstruction(register_instruction) => {
                self.execute_register_instruction(register_instruction)
            }
            Instruction::ImmediateInstruction(immediate_instruction) => {
                self.execute_immediate_instruction(immediate_instruction)
            }
            Instruction::JumpInstruction(jump_instruction) => todo!("{jump_instruction:?}"),
        }
    }

    fn execute_register_instruction(&mut self, instruction: RegisterInstruction) {
        match instruction {
            RegisterInstruction::ADD {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::ADDU {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_addu(register_source, register_target, register_destination),
            RegisterInstruction::AND {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_and(register_source, register_target, register_destination),
            RegisterInstruction::CTC0 {
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DADD {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DADDU {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DDIV {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DDIVU {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DSLL {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DSLL32 {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DSLLV {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DSUB {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::DSUBU {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::JR { register_source } => {
                self.execute_register_jr(register_source)
            }
            RegisterInstruction::MFHI {
                register_destination,
            } => self.execute_register_mfhi(register_destination),
            RegisterInstruction::MFLO {
                register_destination,
            } => self.execute_register_mflo(register_destination),
            RegisterInstruction::MTC0 {
                register_target,
                register_destination,
            } => self.execute_register_mct0(register_target, register_destination),
            RegisterInstruction::MTHI { register_source } => todo!(),
            RegisterInstruction::MTLO { register_source } => todo!(),
            RegisterInstruction::MULT {
                register_source,
                register_target,
            } => todo!(),
            RegisterInstruction::MULTU {
                register_source,
                register_target,
            } => self.execute_register_multu(register_source, register_target),
            RegisterInstruction::NOR {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::SLT {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::SLTU {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_sltu(register_destination, register_source, register_target),
            RegisterInstruction::SRL {
                shift_amount,
                register_target,
                register_destination,
            } => self.execute_register_srl(shift_amount, register_target, register_destination),
            RegisterInstruction::SRLV {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_srlv(register_destination, register_target, register_source),
            RegisterInstruction::OR {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_or(register_destination, register_source, register_target),
            RegisterInstruction::SLL {
                shift_amount,
                register_target,
                register_destination,
            } => self.execute_register_sll(shift_amount, register_target, register_destination),
            RegisterInstruction::SLLV {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_sllv(register_destination, register_target, register_source),
            RegisterInstruction::SUB {
                register_source,
                register_target,
                register_destination,
            } => todo!(),
            RegisterInstruction::SUBU {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_subu(register_source, register_target, register_destination),
            RegisterInstruction::XOR {
                register_source,
                register_target,
                register_destination,
            } => self.execute_register_xor(register_destination, register_source, register_target),
        }
    }

    fn execute_register_addu(
        &mut self,
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let result_value = register_source_value.wrapping_add(register_target_value);

        self.write_register(register_destination, result_value);
    }

    fn execute_register_and(
        &mut self,
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let result_value = register_source_value & register_target_value;

        self.write_register(register_destination, result_value);
    }

    fn execute_register_jr(&mut self, register_source: Register) {
        let register_source_value = self.read_register(register_source);

        self.delay_slot = Some(register_source_value);
    }

    fn execute_register_mfhi(&mut self, register_destination: Register) {
        self.write_register(register_destination, self.hi)
    }

    fn execute_register_mflo(&mut self, register_destination: Register) {
        self.write_register(register_destination, self.lo)
    }

    fn execute_register_mct0(&mut self, register_target: Register, register_destination: Register) {
        let data_to_write = self.read_register(register_target);

        self.write_cop_ctr(register_destination, data_to_write);
    }

    fn execute_register_multu(&mut self, register_source: Register, register_target: Register) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let multiply_result = u64::from(register_source_value) * u64::from(register_target_value);

        let lo_result = multiply_result as u32;
        let hi_result = (multiply_result >> 32) as u32;

        log::debug!("multiply {register_source_value:08X} * {register_target_value:08X} -> {multiply_result:016X} = ({hi_result:08X}, {lo_result:08X})");

        self.lo = lo_result;
        self.hi = hi_result;
    }

    fn execute_register_or(
        &mut self,
        register_destination: Register,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let result_value = register_source_value | register_target_value;

        self.write_register(register_destination, result_value);
    }

    fn execute_register_sll(
        &mut self,
        shift_amount: u8,
        register_target: Register,
        register_destination: Register,
    ) {
        let register_target_value = self.read_register(register_target);
        let shifted_value = register_target_value << shift_amount;

        self.write_register(register_destination, shifted_value);
    }

    fn execute_register_sllv(
        &mut self,
        register_destination: Register,
        register_target: Register,
        register_source: Register,
    ) {
        let register_target_value = self.read_register(register_target);
        let register_source_value = self.read_register(register_source);

        let shift_amount = register_source_value & 0b1_1111; // Clamped to 31 via the low 5 bits.
        assert!(shift_amount <= 31);

        let result_value = register_target_value << shift_amount;

        self.write_register(register_destination, result_value);
    }

    fn execute_register_sltu(
        &mut self,
        register_destination: Register,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let store_value = if register_source_value < register_target_value {
            1
        } else {
            0
        };

        self.write_register(register_destination, store_value);
    }

    fn execute_register_srl(
        &mut self,
        shift_amount: u8,
        register_target: Register,
        register_destination: Register,
    ) {
        let register_target_value = self.read_register(register_target);
        let shifted_value = register_target_value >> shift_amount;

        self.write_register(register_destination, shifted_value);
    }

    fn execute_register_srlv(
        &mut self,
        register_destination: Register,
        register_target: Register,
        register_source: Register,
    ) {
        let register_target_value = self.read_register(register_target);
        let register_source_value = self.read_register(register_source);

        let shift_amount = register_source_value & 0b1_1111; // Clamped to 31 via the low 5 bits.
        assert!(shift_amount <= 31);

        let result_value = register_target_value >> shift_amount;

        self.write_register(register_destination, result_value);
    }

    fn execute_register_subu(
        &mut self,
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let result_value = register_source_value.wrapping_sub(register_target_value);

        self.write_register(register_destination, result_value);
    }

    fn execute_register_xor(
        &mut self,
        register_destination: Register,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        let result_value = register_source_value ^ register_target_value;

        self.write_register(register_destination, result_value);
    }

    fn execute_immediate_instruction(&mut self, instruction: ImmediateInstruction) {
        match instruction {
            ImmediateInstruction::ADDI {
                immediate,
                register_source,
                register_target,
            } => self.execute_immediate_add(immediate, register_source, register_target),
            ImmediateInstruction::ADDIU {
                immediate,
                register_source,
                register_target,
            } => self.execute_immediate_addiu(immediate, register_source, register_target),
            ImmediateInstruction::ANDI {
                immediate,
                register_source,
                register_target,
            } => self.execute_immediate_andi(immediate, register_source, register_target),
            ImmediateInstruction::BEQ {
                offset,
                register_source,
                register_target,
            } => self.execute_immediate_beq(offset, register_source, register_target),
            ImmediateInstruction::BEQL {
                offset,
                register_source,
                register_target,
            } => self.execute_immediate_beql(offset, register_source, register_target),
            ImmediateInstruction::BGEZ {
                offset,
                register_source,
            } => self.execute_immediate_bgez(offset, register_source),
            ImmediateInstruction::BGEZAL {
                offset,
                register_source,
            } => self.execute_immediate_bgezal(offset, register_source),
            ImmediateInstruction::BGEZALL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BGEZL {
                offset,
                register_source,
            } => self.execute_immediate_bgezl(offset, register_source),
            ImmediateInstruction::BGTZ {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BGTZL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLEZ {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLEZL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLTZ {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLTZAL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLTZALL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BLTZL {
                offset,
                register_source,
            } => todo!(),
            ImmediateInstruction::BNE {
                offset,
                register_source,
                register_target,
            } => self.execute_immediate_bne(offset, register_source, register_target),
            ImmediateInstruction::BNEL {
                offset,
                register_source,
                register_target,
            } => self.execute_immediate_bnel(offset, register_source, register_target),
            ImmediateInstruction::DADDI {
                immediate,
                register_source,
                register_target,
            } => todo!(),
            ImmediateInstruction::DADDIU {
                immediate,
                register_source,
                register_target,
            } => todo!(),
            ImmediateInstruction::LUI {
                immediate,
                register_target,
            } => self.execute_immediate_lui(immediate, register_target),
            ImmediateInstruction::LW {
                immediate,
                register_base,
                register_target,
            } => self.execute_immediate_lw(immediate, register_base, register_target),
            ImmediateInstruction::ORI {
                immediate,
                register_source,
                register_target,
            } => self.execute_immediate_ori(immediate, register_source, register_target),
            ImmediateInstruction::SLTI {
                immediate,
                register_source,
                register_target,
            } => todo!(),
            ImmediateInstruction::SLTIU {
                immediate,
                register_source,
                register_target,
            } => todo!(),
            ImmediateInstruction::SW {
                immediate,
                register_base,
                register_target,
            } => self.execute_immediate_sw(immediate, register_base, register_target),
            ImmediateInstruction::XORI {
                immediate,
                register_source,
                register_target,
            } => todo!(),
        }
    }

    fn execute_immediate_add(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source) as i32;
        let immediate_sign_extended = immediate as i16 as i32;

        let result_value = register_source_value
            .checked_add(immediate_sign_extended)
            .expect("overflow occured");

        self.write_register(register_target, result_value as u32);
    }

    fn execute_immediate_addiu(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let immediate_sign_extended = immediate as i16 as i32;

        let result_value = register_source_value.wrapping_add(immediate_sign_extended as u32);

        self.write_register(register_target, result_value);
    }

    fn execute_immediate_andi(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);

        let result_value = u32::from(immediate) & register_source_value;

        self.write_register(register_target, result_value);
    }

    /// Helper method for non-"likely" branch-based instructions.
    fn execute_generic_branch_offset(&mut self, immediate: u16, taken: bool) {
        if taken {
            // The branch addresses of all the branch instructions are calculated by adding a 16-
            // bit offset (signed 64 bits shifted 2 bits to the left) to the address of the instruction
            // in the delay slot. All the branch instructions generate one delay slot.
            let jump_offset = (immediate as i16) << 2;
            // The jump target is offset from the delay slot.
            let jump_target = (self.program_counter + 4).wrapping_add(jump_offset as u32);
            self.delay_slot = Some(jump_target);
        }
    }

    /// Helper method for non-"likely" branch-based instructions with link.
    fn execute_generic_branch_offset_and_link(&mut self, immediate: u16, taken: bool) {
        if taken {
            // The branch addresses of all the branch instructions are calculated by adding a 16-
            // bit offset (signed 64 bits shifted 2 bits to the left) to the address of the instruction
            // in the delay slot. All the branch instructions generate one delay slot.
            let jump_offset = (immediate as i16) << 2;
            // The jump target is offset from the delay slot.
            let jump_target = (self.program_counter + 4).wrapping_add(jump_offset as u32);
            self.delay_slot = Some(jump_target);

            // Link the instruction _after_ the delay slot.
            self.write_register(LINK_REGISTER, self.program_counter + 8);
        }
    }

    /// Helper method for "likely" branch-based instructions.
    fn execute_generic_branch_likely_offset(&mut self, immediate: u16, taken: bool) {
        if taken {
            // The branch addresses of all the branch instructions are calculated by adding a 16-
            // bit offset (signed 64 bits shifted 2 bits to the left) to the address of the instruction
            // in the delay slot. All the branch instructions generate one delay slot.
            let jump_offset = (immediate as i16) << 2;
            // The jump target is offset from the delay slot.
            let jump_target = (self.program_counter + 4).wrapping_add(jump_offset as u32);
            self.delay_slot = Some(jump_target);
        } else {
            // This is a "likely" instruction variant, so when the branch is not taken, skip the delay slot instruction altogether.
            self.program_counter += 4;
        }
    }

    fn execute_immediate_beq(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        self.execute_generic_branch_offset(
            immediate,
            register_source_value == register_target_value,
        );
    }

    fn execute_immediate_beql(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        self.execute_generic_branch_likely_offset(
            immediate,
            register_source_value == register_target_value,
        );
    }

    fn execute_immediate_bgez(&mut self, immediate: u16, register_source: Register) {
        let register_source_value = self.read_register(register_source);

        self.execute_generic_branch_offset(immediate, (register_source_value as i32) >= 0);
    }

    fn execute_immediate_bgezal(&mut self, immediate: u16, register_source: Register) {
        let register_source_value = self.read_register(register_source);

        self.execute_generic_branch_offset_and_link(immediate, (register_source_value as i32) >= 0);
    }

    fn execute_immediate_bgezl(&mut self, immediate: u16, register_source: Register) {
        let register_source_value = self.read_register(register_source);

        self.execute_generic_branch_likely_offset(immediate, (register_source_value as i32) >= 0);
    }

    fn execute_immediate_bne(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        self.execute_generic_branch_offset(
            immediate,
            register_source_value != register_target_value,
        );
    }

    fn execute_immediate_bnel(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let register_source_value = self.read_register(register_source);
        let register_target_value = self.read_register(register_target);

        self.execute_generic_branch_likely_offset(
            immediate,
            register_source_value != register_target_value,
        );
    }

    fn execute_immediate_lui(&mut self, immediate: u16, register_target: Register) {
        let value_to_write = u32::from(immediate) << 16;

        self.write_register(register_target, value_to_write);
    }

    fn execute_immediate_lw(
        &mut self,
        immediate: u16,
        register_base: Register,
        register_target: Register,
    ) {
        let offset = i32::from(immediate as i16);

        let base_address = self.read_register(register_base);
        let read_address = base_address.wrapping_add(offset as u32);

        let read_value = self.bus.read_u32_virtual(read_address);

        self.write_register(register_target, read_value);
    }

    fn execute_immediate_ori(
        &mut self,
        immediate: u16,
        register_source: Register,
        register_target: Register,
    ) {
        let source_register_value = self.read_register(register_source);
        let value_to_write = u32::from(immediate) | source_register_value;

        self.write_register(register_target, value_to_write)
    }

    fn execute_immediate_sw(
        &mut self,
        immediate: u16,
        register_base: Register,
        register_target: Register,
    ) {
        let register_target_value = self.read_register(register_target);
        let register_base_value = self.read_register(register_base);

        let offset = i32::from(immediate as i16);

        let write_address = register_base_value.wrapping_add(offset as u32);

        self.bus
            .write_u32_virtual(write_address, register_target_value);
    }
}
