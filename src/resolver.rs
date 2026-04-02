use std::collections::HashMap;

use crate::parser::{AValue, CInstruction, Instruction, ParsedInstruction};

pub const VARIABLE_BASE_ADDR: u16 = 16;
pub const SP_ADDR: u16 = 0;
pub const LCL_ADDR: u16 = 1;
pub const ARG_ADDR: u16 = 2;
pub const THIS_ADDR: u16 = 3;
pub const THAT_ADDR: u16 = 4;
pub const SCREEN_ADDR: u16 = 0x4000;
pub const KBD_ADDR: u16 = 0x6000;
pub const UART_RX_ADDR: u16 = 0x6000;
pub const UART_STATUS_ADDR: u16 = 0x6001;
pub const UART_TX_ADDR: u16 = 0x6002;

pub const PREDEFINED_SYMBOLS: [(&str, u16); 10] = [
    ("SP", SP_ADDR),
    ("LCL", LCL_ADDR),
    ("ARG", ARG_ADDR),
    ("THIS", THIS_ADDR),
    ("THAT", THAT_ADDR),
    ("SCREEN", SCREEN_ADDR),
    ("KBD", KBD_ADDR),
    ("UART_RX", UART_RX_ADDR),
    ("UART_STATUS", UART_STATUS_ADDR),
    ("UART_TX", UART_TX_ADDR),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedInstruction {
    A(u16),
    C(CInstruction),
}

/// Resolves symbols in parsed instructions into numeric A-instruction addresses.
///
/// This performs a two-pass resolution:
/// 1) labels to ROM addresses
/// 2) variables to RAM addresses starting at `VARIABLE_BASE_ADDR`
pub fn resolve_program(parsed: &[ParsedInstruction]) -> Result<Vec<ResolvedInstruction>, String> {
    let mut symbols = predefined_symbols();
    let mut rom_addr: u16 = 0;

    for entry in parsed {
        match &entry.instruction {
            Instruction::L(label) => {
                if symbols.contains_key(label) {
                    return Err(format!(
                        "line {}: symbol `{label}` is already defined",
                        entry.line_number
                    ));
                }
                symbols.insert(label.clone(), rom_addr);
            }
            Instruction::A(_) | Instruction::C(_) => {
                if rom_addr > 32767 {
                    return Err(format!(
                        "line {}: ROM address exceeds 15-bit range",
                        entry.line_number
                    ));
                }
                rom_addr += 1;
            }
        }
    }

    let mut out = Vec::new();
    let mut next_var_addr: u16 = VARIABLE_BASE_ADDR;

    for entry in parsed {
        match &entry.instruction {
            Instruction::L(_) => {}
            Instruction::A(value) => {
                let addr =
                    resolve_a_value(value, &mut symbols, &mut next_var_addr, entry.line_number)?;
                if addr > 32767 {
                    return Err(format!(
                        "line {}: A-instruction value {addr} exceeds 15-bit range",
                        entry.line_number
                    ));
                }
                out.push(ResolvedInstruction::A(addr));
            }
            Instruction::C(c) => {
                out.push(ResolvedInstruction::C(c.clone()));
            }
        }
    }

    Ok(out)
}

/// Resolves an A-instruction value to a concrete address, allocating variables when needed.
fn resolve_a_value(
    value: &AValue,
    symbols: &mut HashMap<String, u16>,
    next_var_addr: &mut u16,
    line_number: usize,
) -> Result<u16, String> {
    match value {
        AValue::Literal(v) => Ok(*v),
        AValue::Symbol(sym) => {
            if let Some(addr) = symbols.get(sym) {
                return Ok(*addr);
            }

            let addr = *next_var_addr;
            if addr > 32767 {
                return Err(format!(
                    "line {line_number}: out of variable addresses while allocating `{sym}`"
                ));
            }
            symbols.insert(sym.clone(), addr);
            *next_var_addr += 1;
            Ok(addr)
        }
    }
}

/// Creates the initial symbol table containing `R0..R15` and Hack predefined symbols.
fn predefined_symbols() -> HashMap<String, u16> {
    let mut symbols = HashMap::new();

    for i in 0u16..=15 {
        symbols.insert(format!("R{i}"), i);
    }
    for (name, addr) in PREDEFINED_SYMBOLS {
        symbols.insert(name.to_string(), addr);
    }

    symbols
}

#[cfg(test)]
mod tests {
    use crate::parser::parse_program;
    use crate::parser::{AValue, CInstruction, Comp, Instruction, ParsedInstruction};

    use super::*;

    #[test]
    fn resolves_labels_variables_and_predefined_symbols() {
        let src = "\
(LOOP)
@LOOP
0;JMP
@SCREEN
D=A
@i
M=1
@j
M=1
@i
D=M
";
        let parsed = parse_program(src).unwrap();
        let resolved = resolve_program(&parsed).unwrap();

        let a_values = resolved
            .iter()
            .filter_map(|inst| match inst {
                ResolvedInstruction::A(v) => Some(*v),
                ResolvedInstruction::C(_) => None,
            })
            .collect::<Vec<_>>();

        assert_eq!(
            a_values,
            vec![
                0,
                SCREEN_ADDR,
                VARIABLE_BASE_ADDR,
                VARIABLE_BASE_ADDR + 1,
                VARIABLE_BASE_ADDR
            ]
        );
    }

    #[test]
    fn rejects_duplicate_labels() {
        let src = "\
(LOOP)
(LOOP)
@0
";
        let parsed = parse_program(src).unwrap();
        let err = resolve_program(&parsed).unwrap_err();
        assert!(err.contains("already defined"));
    }

    #[test]
    fn rejects_a_literal_above_15_bit_range() {
        let parsed = vec![ParsedInstruction {
            instruction: Instruction::A(AValue::Literal(40000)),
            line_number: 1,
        }];

        let err = resolve_program(&parsed).unwrap_err();
        assert!(err.contains("exceeds 15-bit range"));
    }

    #[test]
    fn rejects_when_variable_space_is_exhausted() {
        let mut parsed = Vec::new();
        let max_alloc = 32767u32 - u32::from(VARIABLE_BASE_ADDR) + 1;

        for i in 0..=max_alloc {
            parsed.push(ParsedInstruction {
                instruction: Instruction::A(AValue::Symbol(format!("var{i}"))),
                line_number: i as usize + 1,
            });
        }

        let err = resolve_program(&parsed).unwrap_err();
        assert!(err.contains("out of variable addresses"));
    }

    #[test]
    fn rejects_programs_that_exceed_15_bit_rom_space() {
        let c = CInstruction {
            dest: None,
            comp: Comp::Zero,
            jump: None,
        };
        let mut parsed = Vec::new();

        for line in 1..=32769usize {
            parsed.push(ParsedInstruction {
                instruction: Instruction::C(c.clone()),
                line_number: line,
            });
        }

        let err = resolve_program(&parsed).unwrap_err();
        assert!(err.contains("ROM address exceeds 15-bit range"));
    }
}
