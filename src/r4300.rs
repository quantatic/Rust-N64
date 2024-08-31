use bitvec::{field::BitField as _, order::Msb0, view::BitView as _};

#[derive(Debug)]
pub struct Register(pub u8);

#[derive(Debug)]
pub enum Instruction {
    RegisterInstruction(RegisterInstruction),
    ImmediateInstruction(ImmediateInstruction),
    JumpInstruction(JumpInstruction),
}

#[derive(Debug)]
pub enum RegisterInstruction {
    ADD {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    ADDU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    AND {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    CTC0 {
        register_target: Register,
        register_destination: Register,
    },
    DADD {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DADDU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DDIV {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DDIVU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DSLL {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DSLLV {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DSLL32 {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DSUB {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    DSUBU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    JR {
        register_source: Register,
    },
    MFHI {
        register_destination: Register,
    },
    MFLO {
        register_destination: Register,
    },
    MTC0 {
        register_target: Register,
        register_destination: Register,
    },
    MTHI {
        register_source: Register,
    },
    MTLO {
        register_source: Register,
    },
    MULT {
        register_source: Register,
        register_target: Register,
    },
    MULTU {
        register_source: Register,
        register_target: Register,
    },
    NOR {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    OR {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SLL {
        shift_amount: u8,
        register_target: Register,
        register_destination: Register,
    },
    SLLV {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SLT {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SLTU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SRL {
        shift_amount: u8,
        register_target: Register,
        register_destination: Register,
    },
    SRLV {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SUB {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    SUBU {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
    XOR {
        register_source: Register,
        register_target: Register,
        register_destination: Register,
    },
}

#[derive(Debug)]
pub enum ImmediateInstruction {
    ADDI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    ADDIU {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    ANDI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    BEQ {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BEQL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGEZ {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGEZAL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGEZALL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGEZL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGTZ {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BGTZL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLEZ {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLEZL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLTZ {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLTZAL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLTZALL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BLTZL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BNE {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    BNEL {
        offset: u16,
        register_source: Register,
        register_target: Register,
    },
    DADDI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    DADDIU {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    LUI {
        immediate: u16,
        register_target: Register,
    },
    LW {
        immediate: u16,
        register_base: Register,
        register_target: Register,
    },
    ORI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    SLTI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    SLTIU {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
    SW {
        immediate: u16,
        register_base: Register,
        register_target: Register,
    },
    XORI {
        immediate: u16,
        register_source: Register,
        register_target: Register,
    },
}

#[derive(Debug)]
pub enum JumpInstruction {}
// https://n64brew.dev/wiki/MIPS_III_instructions
pub fn decode(opcode: u32) -> Option<Instruction> {
    None.or_else(|| try_decode_immediate_instruction(opcode))
        .or_else(|| try_decode_register_instruction(opcode))
}

fn try_decode_immediate_instruction(opcode: u32) -> Option<Instruction> {
    const ADDI_CODE: u8 = 0b0010_00;
    const ADDIU_CODE: u8 = 0b0010_01;
    const ANDI_CODE: u8 = 0b0011_00;
    const BEQ_CODE: u8 = 0b0001_00;
    const BEQL_CODE: u8 = 0b0101_00;
    const BNE_CODE: u8 = 0b0001_01;
    const BNEL_CODE: u8 = 0b0101_01;
    const BGE_OR_LT_CODE: u8 = 0b0000_01;
    const DADDI_CODE: u8 = 0b0110_00;
    const DADDIU_CODE: u8 = 0b0110_01;
    const LUI_CODE: u8 = 0b0011_11;
    const LW_CODE: u8 = 0b1000_11;
    const ORI_CODE: u8 = 0b0011_01;
    const SLTI_CODE: u8 = 0b0010_10;
    const SLTIU_CODE: u8 = 0b0010_11;
    const SW_CODE: u8 = 0b1010_11;

    const XORI_CODE: u8 = 0b0011_10;

    let opcode_bits = opcode.view_bits::<Msb0>();
    let opcode_code = opcode_bits[0..=5].load_be::<u8>();

    let s_reg = opcode_bits[6..=10].load_be::<u8>();
    let t_reg = opcode_bits[11..=15].load_be::<u8>();
    let immediate = opcode_bits[16..=31].load_be::<u16>();

    let instruction = match opcode_code {
        ADDI_CODE => ImmediateInstruction::ADDI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        ADDIU_CODE => ImmediateInstruction::ADDIU {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        ANDI_CODE => ImmediateInstruction::ANDI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        BEQ_CODE => ImmediateInstruction::BEQ {
            offset: immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        BEQL_CODE => ImmediateInstruction::BEQL {
            offset: immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        BGE_OR_LT_CODE => {
            const BGEZ_BRANCH_CONDITION_CODE: u8 = 0b0_0001;
            const BGEZAL_BRANCH_CONDITION_CODE: u8 = 0b1_0001;
            const BGEZALL_BRANCH_CONDITION_CODE: u8 = 0b1_0011;
            const BGEZL_BRANCH_CONDITION_CODE: u8 = 0b0_0011;

            const BLTZ_BRANCH_CONDITION_CODE: u8 = 0b0_0000;
            const BLTZAL_BRANCH_CONDITION_CODE: u8 = 0b1_0000;
            const BLTZALL_BRANCH_CONDITION_CODE: u8 = 0b1_0010;
            const BLTZL_BRANCH_CONDITION_CODE: u8 = 0b0_0010;
            // branch condition for this code
            match t_reg {
                BGEZ_BRANCH_CONDITION_CODE => ImmediateInstruction::BGEZ {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BGEZAL_BRANCH_CONDITION_CODE => ImmediateInstruction::BGEZAL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BGEZALL_BRANCH_CONDITION_CODE => ImmediateInstruction::BGEZALL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BGEZL_BRANCH_CONDITION_CODE => ImmediateInstruction::BGEZL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },

                BLTZ_BRANCH_CONDITION_CODE => ImmediateInstruction::BLTZ {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BLTZAL_BRANCH_CONDITION_CODE => ImmediateInstruction::BLTZAL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BLTZALL_BRANCH_CONDITION_CODE => ImmediateInstruction::BLTZALL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },
                BLTZL_BRANCH_CONDITION_CODE => ImmediateInstruction::BLTZL {
                    offset: immediate,
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                },

                _ => return None,
            }
        }
        BNE_CODE => ImmediateInstruction::BNE {
            offset: immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        BNEL_CODE => ImmediateInstruction::BNEL {
            offset: immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        DADDI_CODE => ImmediateInstruction::DADDI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        DADDIU_CODE => ImmediateInstruction::DADDIU {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        LUI_CODE => {
            assert_eq!(s_reg, 0);
            ImmediateInstruction::LUI {
                immediate,
                register_target: Register(t_reg),
            }
        }
        LW_CODE => ImmediateInstruction::LW {
            immediate,
            register_base: Register(s_reg),
            register_target: Register(t_reg),
        },
        ORI_CODE => ImmediateInstruction::ORI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        SLTI_CODE => ImmediateInstruction::SLTI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        SLTIU_CODE => ImmediateInstruction::SLTIU {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        SW_CODE => ImmediateInstruction::SW {
            immediate,
            register_base: Register(s_reg),
            register_target: Register(t_reg),
        },
        XORI_CODE => ImmediateInstruction::XORI {
            immediate,
            register_source: Register(s_reg),
            register_target: Register(t_reg),
        },
        _ => return None,
    };

    Some(Instruction::ImmediateInstruction(instruction))
}

fn try_decode_register_instruction(opcode: u32) -> Option<Instruction> {
    const SPECIAL_REGISTER_CODE: u8 = 0b0000_00;
    const COP0_REGISTER_CODE: u8 = 0b0100_00; // 0 1 0 0 x x

    const ADDU_FUNCTION_CODE: u8 = 0b10_0001;
    const ADD_FUNCTION_CODE: u8 = 0b10_0000;
    const AND_FUNCTION_CODE: u8 = 0b10_0100;
    const DADDU_FUNCTION_CODE: u8 = 0b10_1101;
    const DADD_FUNCTION_CODE: u8 = 0b10_1100;
    const DDIVU_FUNCTION_CODE: u8 = 0b01_1111;
    const DDIV_FUNCTION_CODE: u8 = 0b01_1110;
    const DSLLV_FUNCTION_CODE: u8 = 0b01_0100;
    const DSUBU_FUNCTION_CODE: u8 = 0b10_1111;
    const DSUB_FUNCTION_CODE: u8 = 0b10_1110;
    const JR_FUNCTION_CODE: u8 = 0b00_1000;
    const MFHI_FUNCTION_CODE: u8 = 0b01_0000;
    const MFLO_FUNCTION_CODE: u8 = 0b01_0010;
    const MTHI_FUNCTION_CODE: u8 = 0b01_0001;
    const MTLO_FUNCTION_CODE: u8 = 0b01_0011;
    const MULT_FUNCTION_CODE: u8 = 0b01_1000;
    const MULTU_FUNCTION_CODE: u8 = 0b01_1001;
    const NOR_FUNCTION_CODE: u8 = 0b10_0111;
    const OR_FUNCTION_CODE: u8 = 0b10_0101;
    const SLL_FUNCTION_CODE: u8 = 0b00_0000;
    const SLLV_FUNCTION_CODE: u8 = 0b00_0100;
    const SLT_FUNCTION_CODE: u8 = 0b10_1010;
    const SLTU_FUNCTION_CODE: u8 = 0b10_1011;
    const SRAV_FUNCTION_CODE: u8 = 0b00_0111;
    const SRLV_FUNCTION_CODE: u8 = 0b00_0110;
    const SUBU_FUNCTION_CODE: u8 = 0b10_0011;
    const SUB_FUNCTION_CODE: u8 = 0b10_0010;
    const SRL_FUNCTION_CODE: u8 = 0b00_0010;
    const XOR_FUNCTION_CODE: u8 = 0b10_0110;

    let opcode_bits = opcode.view_bits::<Msb0>();
    let opcode_code = opcode_bits[0..=5].load_be::<u8>();

    let s_reg = opcode_bits[6..=10].load_be::<u8>();
    let t_reg = opcode_bits[11..=15].load_be::<u8>();
    let d_reg = opcode_bits[16..=20].load_be::<u8>();
    let shift_amount = opcode_bits[21..=25].load_be::<u8>();
    let function_code = opcode_bits[26..=31].load_be::<u8>();

    let instruction = if opcode_code == SPECIAL_REGISTER_CODE {
        match function_code {
            ADD_FUNCTION_CODE => RegisterInstruction::ADD {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            ADDU_FUNCTION_CODE => RegisterInstruction::ADDU {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            AND_FUNCTION_CODE => RegisterInstruction::ADD {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DADD_FUNCTION_CODE => RegisterInstruction::DADD {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DADDU_FUNCTION_CODE => RegisterInstruction::DADDU {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DDIV_FUNCTION_CODE => RegisterInstruction::DDIV {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DDIVU_FUNCTION_CODE => RegisterInstruction::DDIVU {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DSLLV_FUNCTION_CODE => RegisterInstruction::DSLLV {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DSUB_FUNCTION_CODE => RegisterInstruction::DSUB {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            DSUBU_FUNCTION_CODE => RegisterInstruction::DSUBU {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            JR_FUNCTION_CODE => {
                assert_eq!(d_reg, 0);
                assert_eq!(t_reg, 0);
                RegisterInstruction::JR {
                    register_source: Register(s_reg),
                }
            }
            MFHI_FUNCTION_CODE => {
                assert_eq!(s_reg, 0);
                assert_eq!(t_reg, 0);

                RegisterInstruction::MFHI {
                    register_destination: Register(d_reg),
                }
            }
            MFLO_FUNCTION_CODE => {
                assert_eq!(s_reg, 0);
                assert_eq!(t_reg, 0);

                RegisterInstruction::MFLO {
                    register_destination: Register(d_reg),
                }
            }
            MTHI_FUNCTION_CODE => {
                assert_eq!(d_reg, 0);
                assert_eq!(t_reg, 0);

                RegisterInstruction::MTHI {
                    register_source: Register(s_reg),
                }
            }
            MTLO_FUNCTION_CODE => {
                assert_eq!(d_reg, 0);
                assert_eq!(t_reg, 0);

                RegisterInstruction::MTHI {
                    register_source: Register(s_reg),
                }
            }
            MULT_FUNCTION_CODE => {
                assert_eq!(d_reg, 0);

                RegisterInstruction::MULT {
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                }
            }
            MULTU_FUNCTION_CODE => {
                assert_eq!(d_reg, 0);

                RegisterInstruction::MULTU {
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                }
            }
            NOR_FUNCTION_CODE => RegisterInstruction::NOR {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            OR_FUNCTION_CODE => RegisterInstruction::OR {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            // SLT_FUNCTION_CODE => RegisterInstruction::SLT,
            // SRAV_FUNCTION_CODE => RegisterInstruction::SRAV,
            // SRLV_FUNCTION_CODE => RegisterInstruction::SRLV,
            SUB_FUNCTION_CODE => RegisterInstruction::SUB {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            SUBU_FUNCTION_CODE => RegisterInstruction::SUBU {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            SLL_FUNCTION_CODE => {
                assert_eq!(s_reg, 0);
                RegisterInstruction::SLL {
                    shift_amount,
                    register_target: Register(t_reg),
                    register_destination: Register(d_reg),
                }
            }
            SLLV_FUNCTION_CODE => {
                assert_eq!(shift_amount, 0);
                RegisterInstruction::SLLV {
                    register_destination: Register(d_reg),
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                }
            }
            SLT_FUNCTION_CODE => {
                assert_eq!(shift_amount, 0);
                RegisterInstruction::SLT {
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                    register_destination: Register(d_reg),
                }
            }
            SLTU_FUNCTION_CODE => {
                assert_eq!(shift_amount, 0);
                RegisterInstruction::SLTU {
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                    register_destination: Register(d_reg),
                }
            }
            SRL_FUNCTION_CODE => {
                assert_eq!(s_reg, 0);
                RegisterInstruction::SRL {
                    shift_amount,
                    register_target: Register(t_reg),
                    register_destination: Register(d_reg),
                }
            }
            SRLV_FUNCTION_CODE => {
                assert_eq!(shift_amount, 0);
                RegisterInstruction::SRLV {
                    register_destination: Register(d_reg),
                    register_source: Register(s_reg),
                    register_target: Register(t_reg),
                }
            }
            XOR_FUNCTION_CODE => RegisterInstruction::XOR {
                register_source: Register(s_reg),
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            _ => return None,
        }
    } else if opcode_code == COP0_REGISTER_CODE {
        const CTC_S_REG_CODE: u8 = 0b00_110;
        const MTC_S_REG_CODE: u8 = 0b00_100;
        assert_eq!(shift_amount, 0);
        assert_eq!(function_code, 0);
        match s_reg {
            CTC_S_REG_CODE => RegisterInstruction::CTC0 {
                register_destination: Register(d_reg),
                register_target: Register(t_reg),
            },
            MTC_S_REG_CODE => RegisterInstruction::MTC0 {
                register_target: Register(t_reg),
                register_destination: Register(d_reg),
            },
            _ => return None,
        }
    } else {
        return None;
    };

    Some(Instruction::RegisterInstruction(instruction))
}
