use std::{str::FromStr, sync::OnceLock};

use unicorn_engine::RegisterX86;

use crate::harness::{
    CpuFlag, ProgrammaticCase, ProgrammaticSuite, check_cstr, check_flag, check_mem, check_reg,
    set_reg, write_mem_label, write_words_label,
};

macro_rules! simple_reg {
    ($reg:ident, $val:expr) => {
        vec![ProgrammaticCase {
            name: concat!("Check ", stringify!($reg)),
            setup: |_, _| Ok(()),
            verify: |emu, _| {
                Ok(vec![
                    check_reg(emu, stringify!($reg), RegisterX86::$reg, $val),
                ])
            }
        }]
    };
    ($reg1:ident = $val1:expr, $reg2:ident = $val2:expr, $reg3:ident = $val3:expr) => {
        vec![ProgrammaticCase {
            name: concat!("Check ", stringify!($reg1), ", ", stringify!($reg2), ", ", stringify!($reg3)),
            setup: |_, _| Ok(()),
            verify: |emu, _| {
                Ok(vec![
                    check_reg(emu, stringify!($reg1), RegisterX86::$reg1, $val1),
                    check_reg(emu, stringify!($reg2), RegisterX86::$reg2, $val2),
                    check_reg(emu, stringify!($reg3), RegisterX86::$reg3, $val3),
                ])
            }
        }]
    };
}

/// Generates a multi-case suite where each case pre-loads one register and asserts one register.
macro_rules! unary_reg_cases {
    (
        $in_reg:ident -> $out_reg:ident: [
            $( $case_name:expr => $in_val:expr => $out_val:expr ),* $(,)?
        ]
    ) => {
        vec![
            $(
                ProgrammaticCase {
                    name: $case_name,
                    setup: |emu, _| set_reg(emu, RegisterX86::$in_reg, $in_val),
                    verify: |emu, _| {
                        Ok(vec![
                            check_reg(emu, stringify!($out_reg), RegisterX86::$out_reg, $out_val),
                        ])
                    },
                }
            ),*
        ]
    };
}

macro_rules! define_exercises {
    (
        $(
            $variant:ident = $string_name:expr => $field:ident {
                name: $name:expr,
                target_label: $target:expr,
                cases: $cases:expr
            }
        ),* $(,)?
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ExerciseName {
            $($variant),*
        }

        impl FromStr for ExerciseName {
            type Err = anyhow::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($string_name => Ok(Self::$variant),)*
                    _ => Err(anyhow::anyhow!("Unknown exercise: {}", s)),
                }
            }
        }

        impl ExerciseName {
            pub fn all_names() -> &'static [&'static str] {
                &[$($string_name),*]
            }
        }

        pub struct ExerciseTests {
            $(pub $field: ProgrammaticSuite),*
        }

        pub fn get_test_suite(name: ExerciseName) -> Option<&'static ProgrammaticSuite> {
            let tests = EXERCISE_TESTS.get_or_init(ExerciseTests::new);
            match name {
                $(ExerciseName::$variant => Some(&tests.$field),)*
            }
        }

        impl ExerciseTests {
            pub fn new() -> Self {
                Self {
                    $($field: ProgrammaticSuite {
                        name: $name,
                        target_label: $target,
                        cases: $cases,
                    }),*
                }
            }
        }
    };
}

pub static EXERCISE_TESTS: OnceLock<ExerciseTests> = OnceLock::new();

define_exercises! {
    Ex01BareMetal = "01_bare_metal" => bare_metal_01 {
        name: "01_bare_metal",
        target_label: None,
        cases: simple_reg!(AX, 0x1337)
    },
    Ex02Halves = "02_halves" => halves_02 {
        name: "02_halves",
        target_label: None,
        cases: simple_reg!(AX, 0xABCD)
    },
    Ex03Addition = "03_addition" => addition_03 {
        name: "03_addition",
        target_label: None,
        cases: unary_reg_cases!(BX -> BX: [
            "BX = 0x0010 + 0x0005" => 0x0010 => 0x0015,
            "BX = 0x0100 + 0x0005" => 0x0100 => 0x0105,
        ])
    },
    Ex04Subtraction = "04_subtraction" => subtraction_04 {
        name: "04_subtraction",
        target_label: None,
        cases: unary_reg_cases!(CX -> CX: [
            "CX = 0x0050 - 0x000F" => 0x0050 => 0x0041,
            "CX = 0x00FF - 0x000F" => 0x00FF => 0x00F0,
        ])
    },
    Ex05RegToReg = "05_reg_to_reg" => reg_to_reg_05 {
        name: "05_reg_to_reg",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Copy AX (0xBEEF) to DX",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0xBEEF),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0xBEEF),
                        check_reg(emu, "DX", RegisterX86::DX, 0xBEEF),
                    ])
                }
            },
            ProgrammaticCase {
                name: "Copy AX (0x1234) to DX",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x1234),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x1234),
                        check_reg(emu, "DX", RegisterX86::DX, 0x1234),
                    ])
                }
            },
        ]
    },
    Ex06BitwiseAnd = "06_bitwise_and" => bitwise_and_06 {
        name: "06_bitwise_and",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "0xABCD & 0x00FF" => 0xABCD => 0x00CD,
            "0xFF42 & 0x00FF" => 0xFF42 => 0x0042,
        ])
    },
    Ex07BitwiseOr = "07_bitwise_or" => bitwise_or_07 {
        name: "07_bitwise_or",
        target_label: None,
        cases: unary_reg_cases!(BX -> BX: [
            "0x0F00 | 0x00F0" => 0x0F00 => 0x0FF0,
            "0x1205 | 0x00F0" => 0x1205 => 0x12F5,
        ])
    },
    Ex08Xor = "08_xor" => xor_08 {
        name: "08_xor",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Zero CX (0x1234) & DX (0x5678)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::CX, 0x1234)?;
                    set_reg(emu, RegisterX86::DX, 0x5678)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "CX", RegisterX86::CX, 0x0000),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0000),
                    ])
                }
            },
            ProgrammaticCase {
                name: "Zero CX (0xFFFF) & DX (0xAAAA)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::CX, 0xFFFF)?;
                    set_reg(emu, RegisterX86::DX, 0xAAAA)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "CX", RegisterX86::CX, 0x0000),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0000),
                    ])
                }
            },
        ]
    },
    Ex09ShiftLeft = "09_shift_left" => shift_left_09 {
        name: "09_shift_left",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "0x0003 << 4" => 0x0003 => 0x0030,
            "0x0012 << 4" => 0x0012 => 0x0120,
        ])
    },
    Ex10Stack = "10_stack" => stack_10 {
        name: "10_stack",
        target_label: None,
        cases: unary_reg_cases!(AX -> BX: [
            "Push/Pop 0xCAFE" => 0xCAFE => 0xCAFE,
            "Push/Pop 0x1234" => 0x1234 => 0x1234,
        ])
    },
    Ex11BitwiseNot = "11_bitwise_not" => bitwise_not_11 {
        name: "11_bitwise_not",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "~0x00FF" => 0x00FF => 0xFF00,
            "~0xA55A" => 0xA55A => 0x5AA5,
        ])
    },
    Ex12ShiftRight = "12_shift_right" => shift_right_12 {
        name: "12_shift_right",
        target_label: None,
        cases: unary_reg_cases!(BX -> BX: [
            "0x0080 >> 3" => 0x0080 => 0x0010,
            "0x0048 >> 3" => 0x0048 => 0x0009,
        ])
    },
    Ex13IncDec = "13_inc_dec" => inc_dec_13 {
        name: "13_inc_dec",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "0x000A + 3 - 1" => 0x000A => 0x000C,
            "0x00FF + 3 - 1" => 0x00FF => 0x0101,
        ])
    },
    Ex14Mul = "14_mul" => mul_14 {
        name: "14_mul",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "5 * 6 = 30 (DX=0)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 0x0005)?;
                    set_reg(emu, RegisterX86::BX, 0x0006)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x001E),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0000),
                    ])
                }
            },
            ProgrammaticCase {
                name: "0x1000 * 0x0020 = 0x0002_0000 (high word in DX)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 0x1000)?;
                    set_reg(emu, RegisterX86::BX, 0x0020)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x0000),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0002),
                    ])
                }
            },
        ]
    },
    Ex15Div = "15_div" => div_15 {
        name: "15_div",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "99 / 10 (dirty DX)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 99)?;
                    set_reg(emu, RegisterX86::BX, 10)?;
                    set_reg(emu, RegisterX86::DX, 0x0001)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX (quotient)", RegisterX86::AX, 9),
                        check_reg(emu, "DX (remainder)", RegisterX86::DX, 9),
                    ])
                }
            },
            ProgrammaticCase {
                name: "1000 / 7 (dirty DX)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 1000)?;
                    set_reg(emu, RegisterX86::BX, 7)?;
                    set_reg(emu, RegisterX86::DX, 0x0002)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX (quotient)", RegisterX86::AX, 142),
                        check_reg(emu, "DX (remainder)", RegisterX86::DX, 6),
                    ])
                }
            },
        ]
    },
    Ex16Neg = "16_neg" => neg_16 {
        name: "16_neg",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "-(5) = 0xFFFB" => 0x0005 => 0xFFFB,
            "-(-10) = 0x000A" => 0xFFF6 => 0x000A,
        ])
    },
    Ex17Cmp = "17_cmp" => cmp_17 {
        name: "17_cmp",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "AX == 0x000A (ZF=1)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x000A),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0001),
                        check_flag(emu, "ZF", CpuFlag::ZF, true),
                    ])
                }
            },
            ProgrammaticCase {
                name: "AX != 0x000A (ZF=0)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x0005),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0002),
                        check_flag(emu, "ZF", CpuFlag::ZF, false),
                    ])
                }
            },
        ]
    },
    Ex18Jmp = "18_jmp" => jmp_18 {
        name: "18_jmp",
        target_label: None,
        cases: simple_reg!(AX, 0x1111)
    },
    Ex19Jz = "19_jz" => jz_19 {
        name: "19_jz",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "AX is zero",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0001),
                    ])
                }
            },
            ProgrammaticCase {
                name: "AX is non-zero",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 5),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0002),
                    ])
                }
            },
        ]
    },
    Ex20Loop = "20_loop" => loop_20 {
        name: "20_loop",
        target_label: None,
        cases: simple_reg!(AX, 0x000C)
    },
    Ex21ReadMem = "21_read_mem" => read_mem_21 {
        name: "21_read_mem",
        target_label: None,
        cases: simple_reg!(AX, 0xDEAD)
    },
    Ex22WriteMem = "22_write_mem" => write_mem_22 {
        name: "22_write_mem",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Check AX & Memory result",
                setup: |_, _| Ok(()),
                verify: |emu, labels| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x000F),
                        check_mem(emu, labels, "result", 0x000F, 2),
                    ])
                }
            }
        ]
    },
    Ex23RegIndAddress = "23_reg_ind_address" => reg_ind_address_23 {
        name: "23_reg_ind_address",
        target_label: None,
        cases: simple_reg!(AX, 0xF00D)
    },
    Ex24SourceIndex = "24_source_index" => source_index_24 {
        name: "24_source_index",
        target_label: None,
        cases: simple_reg!(BX, 0x0006)
    },
    Ex25Subroutines = "25_subroutines" => subroutines_25 {
        name: "25_subroutines",
        target_label: None,
        cases: simple_reg!(AX, 0x0012)
    },
    Ex26Xchg = "26_xchg" => xchg_26 {
        name: "26_xchg",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Swap 0x1111 & 0x2222",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 0x1111)?;
                    set_reg(emu, RegisterX86::BX, 0x2222)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x2222),
                        check_reg(emu, "BX", RegisterX86::BX, 0x1111),
                    ])
                }
            },
            ProgrammaticCase {
                name: "Swap 0xABCD & 0x1234",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::AX, 0xABCD)?;
                    set_reg(emu, RegisterX86::BX, 0x1234)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x1234),
                        check_reg(emu, "BX", RegisterX86::BX, 0xABCD),
                    ])
                }
            },
        ]
    },
    Ex27CarryFlag = "27_carry_flag" => carry_flag_27 {
        name: "27_carry_flag",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "0x0001_FFFF + 0x0000_0001 (carry into DX)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::DX, 0x0001)?;
                    set_reg(emu, RegisterX86::AX, 0xFFFF)?;
                    set_reg(emu, RegisterX86::CX, 0x0000)?;
                    set_reg(emu, RegisterX86::BX, 0x0001)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x0000),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0002),
                        check_flag(emu, "CF", CpuFlag::CF, false),
                    ])
                }
            },
            ProgrammaticCase {
                name: "0x0001_0002 + 0x0003_0004 (no carry)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::DX, 0x0001)?;
                    set_reg(emu, RegisterX86::AX, 0x0002)?;
                    set_reg(emu, RegisterX86::CX, 0x0003)?;
                    set_reg(emu, RegisterX86::BX, 0x0004)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x0006),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0004),
                        check_flag(emu, "CF", CpuFlag::CF, false),
                    ])
                }
            },
            ProgrammaticCase {
                name: "0xFFFF_FFFF + 0x0000_0001 (32-bit overflow, CF=1)",
                setup: |emu, _| {
                    set_reg(emu, RegisterX86::DX, 0xFFFF)?;
                    set_reg(emu, RegisterX86::AX, 0xFFFF)?;
                    set_reg(emu, RegisterX86::CX, 0x0000)?;
                    set_reg(emu, RegisterX86::BX, 0x0001)
                },
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "AX", RegisterX86::AX, 0x0000),
                        check_reg(emu, "DX", RegisterX86::DX, 0x0000),
                        check_flag(emu, "CF", CpuFlag::CF, true),
                    ])
                }
            },
        ]
    },
    Ex28BitCheck = "28_bit_check" => bit_check_28 {
        name: "28_bit_check",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Bit 0 set (AX = 0x0005, ZF=0)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x0005),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0001),
                        check_flag(emu, "ZF", CpuFlag::ZF, false),
                    ])
                }
            },
            ProgrammaticCase {
                name: "Bit 0 clear (AX = 0x0004, ZF=1)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x0004),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0000),
                        check_flag(emu, "ZF", CpuFlag::ZF, true),
                    ])
                }
            },
        ]
    },
    Ex29PushaPopa = "29_pusha_popa" => pusha_popa_29 {
        name: "29_pusha_popa",
        target_label: None,
        cases: simple_reg!(AX = 0x0001, BX = 0x0002, CX = 0x0003)
    },
    Ex30SignComp = "30_sign_comp" => sign_comp_30 {
        name: "30_sign_comp",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Negative (AX = -2, SF=1)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0xFFFE),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0xFFFF),
                        check_flag(emu, "SF", CpuFlag::SF, true),
                    ])
                }
            },
            ProgrammaticCase {
                name: "Positive (AX = +5, SF=0)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0x0005),
                verify: |emu, _| {
                    Ok(vec![
                        check_reg(emu, "BX", RegisterX86::BX, 0x0001),
                        check_flag(emu, "SF", CpuFlag::SF, false),
                    ])
                }
            },
        ]
    },
    Ex31Rol = "31_rol" => rol_31 {
        name: "31_rol",
        target_label: None,
        cases: unary_reg_cases!(AX -> AX: [
            "ROL 0x8001 by 1" => 0x8001 => 0x0003,
            "ROL 0x4002 by 1" => 0x4002 => 0x8004,
        ])
    },
    Ex32AbsVal = "32_abs_val" => abs_val_32 {
        name: "32_abs_val",
        target_label: Some("abs_val"),
        cases: vec![
            ProgrammaticCase {
                name: "Neg Input (-10)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0xFFF6),
                verify: |emu, _| Ok(vec![check_reg(emu, "AX (|-10|)", RegisterX86::AX, 10)])
            },
            ProgrammaticCase {
                name: "Pos Input (7)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 7),
                verify: |emu, _| Ok(vec![check_reg(emu, "AX (|7|)", RegisterX86::AX, 7)])
            },
            ProgrammaticCase {
                name: "Zero Input (0)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0),
                verify: |emu, _| Ok(vec![check_reg(emu, "AX (|0|)", RegisterX86::AX, 0)])
            },
            ProgrammaticCase {
                name: "Neg Input (-1)",
                setup: |emu, _| set_reg(emu, RegisterX86::AX, 0xFFFF),
                verify: |emu, _| Ok(vec![check_reg(emu, "AX (|-1|)", RegisterX86::AX, 1)])
            },
        ]
    },
    Ex33Max = "33_max" => max_33 {
        name: "33_max",
        target_label: None,
        cases: simple_reg!(AX, 0x003E)
    },
    Ex34Popcount = "34_popcount" => popcount_34 {
        name: "34_popcount",
        target_label: None,
        cases: unary_reg_cases!(AX -> BX: [
            "popcount(0xA5F3) = 10" => 0xA5F3 => 0x000A,
            "popcount(0x0000) = 0"  => 0x0000 => 0x0000,
            "popcount(0xFFFF) = 16" => 0xFFFF => 0x0010,
        ])
    },
    Ex35MergeVectors = "35_merge_vectors" => merge_vectors_35 {
        name: "35_merge_vectors",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Default 6-element vectors (sum = -8)",
                setup: |_, _| Ok(()),
                verify: |emu, _| Ok(vec![check_reg(emu, "AX", RegisterX86::AX, 0xFFF8)])
            },
            ProgrammaticCase {
                name: "Custom 4-element vectors (sum = -34)",
                setup: |emu, labels| {
                    write_words_label(emu, labels, "vec1", &[1, 2, 3, 4])?;
                    write_words_label(emu, labels, "vec2", &[10, 20, 30, 40])?;
                    write_words_label(emu, labels, "vec_len", &[4])
                },
                verify: |emu, _| Ok(vec![check_reg(emu, "AX", RegisterX86::AX, (-34i16) as u16)])
            },
        ]
    },
    Ex36RedactString = "36_redact_string" => redact_string_36 {
        name: "36_redact_string",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Check out_buf ('Hll word!')",
                setup: |_, _| Ok(()),
                verify: |emu, labels| {
                    Ok(vec![check_cstr(emu, labels, "out_buf", b"Hll word!\0")])
                }
            },
            ProgrammaticCase {
                name: "Check out_buf ('bde')",
                setup: |emu, labels| {
                    write_mem_label(emu, labels, "input_str", b"abcdef\0")?;
                    write_mem_label(emu, labels, "indices", &[0, 2, 5])?;
                    write_words_label(emu, labels, "num_indices", &[3])
                },
                verify: |emu, labels| {
                    Ok(vec![check_cstr(emu, labels, "out_buf", b"bde\0")])
                }
            },
        ]
    },
    Ex37SpliceStrings = "37_splice_strings" => splice_strings_37 {
        name: "37_splice_strings",
        target_label: None,
        cases: vec![
            ProgrammaticCase {
                name: "Check s3 ('hello thgin')",
                setup: |_, _| Ok(()),
                verify: |emu, labels| {
                    Ok(vec![check_cstr(emu, labels, "s3", b"hello thgin\0")])
                }
            },
            ProgrammaticCase {
                name: "Check s3 ('he!dl')",
                setup: |emu, labels| {
                    write_mem_label(emu, labels, "s1", b"hello\0")?;
                    write_mem_label(emu, labels, "s2", b"world!\0")
                },
                verify: |emu, labels| {
                    Ok(vec![check_cstr(emu, labels, "s3", b"he!dl\0")])
                }
            },
            ProgrammaticCase {
                name: "Check s3 ('12edc')",
                setup: |emu, labels| {
                    write_mem_label(emu, labels, "s1", b"1234\0")?;
                    write_mem_label(emu, labels, "s2", b"abcde\0")
                },
                verify: |emu, labels| {
                    Ok(vec![check_cstr(emu, labels, "s3", b"12edc\0")])
                }
            },
        ]
    },
}
