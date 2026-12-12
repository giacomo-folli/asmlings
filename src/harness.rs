use std::collections::HashMap;

use unicorn_engine::{RegisterX86, Unicorn};

use crate::exercise::AssertionResult;

pub struct ProgrammaticSuite {
    #[allow(dead_code)]
    pub name:         &'static str,
    pub target_label: Option<&'static str>,
    pub cases:        Vec<ProgrammaticCase>,
}

pub type SetupFn = fn(&mut Unicorn<'_, ()>, &HashMap<String, u64>) -> anyhow::Result<()>;
pub type VerifyFn =
    fn(&Unicorn<'_, ()>, &HashMap<String, u64>) -> anyhow::Result<Vec<AssertionResult>>;

pub struct ProgrammaticCase {
    pub name:   &'static str,
    pub setup:  SetupFn,
    pub verify: VerifyFn,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuFlag {
    CF,
    PF,
    AF,
    ZF,
    SF,
    OF,
}

impl CpuFlag {
    fn bit(self) -> u32 {
        match self {
            Self::CF => 0,
            Self::PF => 2,
            Self::AF => 4,
            Self::ZF => 6,
            Self::SF => 7,
            Self::OF => 11,
        }
    }
}

pub fn set_reg(emu: &mut Unicorn<'_, ()>, reg: RegisterX86, val: u16) -> anyhow::Result<()> {
    emu.reg_write(reg, val as u64).map_err(|e| anyhow::anyhow!("Failed to write register: {:?}", e))
}

pub fn write_mem_label(
    emu: &mut Unicorn<'_, ()>,
    labels: &HashMap<String, u64>,
    label_name: &str,
    bytes: &[u8],
) -> anyhow::Result<()> {
    let addr = *labels.get(label_name).ok_or_else(|| {
        anyhow::anyhow!(
            "Label '{}' not found in assembled output. Make sure the label is defined in the \
             exercise.",
            label_name
        )
    })?;
    emu.mem_write(addr, bytes)
        .map_err(|e| anyhow::anyhow!("Failed to write memory at '{}': {:?}", label_name, e))
}

pub fn write_words_label(
    emu: &mut Unicorn<'_, ()>,
    labels: &HashMap<String, u64>,
    label_name: &str,
    words: &[i16],
) -> anyhow::Result<()> {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    write_mem_label(emu, labels, label_name, &bytes)
}

pub fn check_reg(
    emu: &Unicorn<'_, ()>,
    name: &str,
    reg: RegisterX86,
    expected: u16,
) -> AssertionResult {
    let val = emu.reg_read(reg).unwrap_or(0) as u16;
    AssertionResult {
        passed:       val == expected,
        name_str:     name.to_string(),
        expected_str: format!("0x{:04X}", expected),
        actual_str:   format!("0x{:04X}", val),
    }
}

pub fn check_flag(
    emu: &Unicorn<'_, ()>,
    name: &str,
    flag: CpuFlag,
    expected: bool,
) -> AssertionResult {
    let eflags = emu.reg_read(RegisterX86::EFLAGS).unwrap_or(0) as u32;
    let val = (eflags & (1 << flag.bit())) != 0;
    AssertionResult {
        passed:       val == expected,
        name_str:     name.to_string(),
        expected_str: if expected { "1".into() } else { "0".into() },
        actual_str:   if val { "1".into() } else { "0".into() },
    }
}

pub fn check_mem(
    emu: &Unicorn<'_, ()>,
    labels: &HashMap<String, u64>,
    label_name: &str,
    expected: u16,
    size: usize,
) -> AssertionResult {
    let resolved = match labels.get(label_name) {
        Some(&addr) => addr,
        None => {
            return AssertionResult {
                passed:       false,
                name_str:     format!("[{}]", label_name),
                expected_str: format!("0x{:04X}", expected),
                actual_str:   format!("Label '{}' not found", label_name),
            };
        },
    };

    let mut buf = vec![0u8; size];
    if emu.mem_read(resolved, &mut buf).is_err() {
        return AssertionResult {
            passed:       false,
            name_str:     format!("[{}]", label_name),
            expected_str: format!("0x{:04X}", expected),
            actual_str:   "Read error".into(),
        };
    }

    let val = if size == 2 { u16::from_le_bytes([buf[0], buf[1]]) } else { buf[0] as u16 };

    AssertionResult {
        passed:       val == expected,
        name_str:     format!("[{}]", label_name),
        expected_str: if size == 2 {
            format!("0x{:04X}", expected)
        } else {
            format!("0x{:02X}", expected)
        },
        actual_str:   if size == 2 {
            format!("0x{:04X}", val)
        } else {
            format!("0x{:02X}", val)
        },
    }
}

pub fn check_cstr(
    emu: &Unicorn<'_, ()>,
    labels: &HashMap<String, u64>,
    label_name: &str,
    expected: &[u8],
) -> AssertionResult {
    let exp_display = String::from_utf8_lossy(expected).replace('\0', "\\0");
    let Some(&addr) = labels.get(label_name) else {
        return AssertionResult {
            passed:       false,
            name_str:     label_name.to_string(),
            expected_str: exp_display,
            actual_str:   format!("Label '{}' not found", label_name),
        };
    };

    let mut buf = vec![0u8; expected.len()];
    if emu.mem_read(addr, &mut buf).is_err() {
        return AssertionResult {
            passed:       false,
            name_str:     label_name.to_string(),
            expected_str: exp_display,
            actual_str:   "Read error".into(),
        };
    }

    let act_display = String::from_utf8_lossy(&buf).replace('\0', "\\0");
    AssertionResult {
        passed:       buf == expected,
        name_str:     label_name.to_string(),
        expected_str: exp_display,
        actual_str:   act_display,
    }
}

// Global registry of programmatic test suites
pub fn get_test_suite(name: &str) -> Option<&'static ProgrammaticSuite> {
    let name_enum = name.parse::<crate::exercise_tests::ExerciseName>().ok()?;
    crate::exercise_tests::get_test_suite(name_enum)
}
