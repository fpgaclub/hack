use crate::parser::{CInstruction, Comp, Jump};
use crate::resolver::ResolvedInstruction;

/// Encodes resolved instructions into 16-character Hack binary strings.
pub fn encode_program(resolved: &[ResolvedInstruction]) -> Vec<String> {
    resolved
        .iter()
        .map(|instruction| {
            let word = match instruction {
                ResolvedInstruction::A(addr) => *addr,
                ResolvedInstruction::C(c) => encode_c_instruction(c),
            };
            format!("{word:016b}")
        })
        .collect()
}

/// Encodes a C-instruction into its 16-bit machine representation.
fn encode_c_instruction(c: &CInstruction) -> u16 {
    let comp_bits = u8::from(c.comp) as u16;
    let dest_bits = c
        .dest
        .map(|d| ((d.a as u16) << 2) | ((d.d as u16) << 1) | (d.m as u16))
        .unwrap_or(0);
    let jump_bits = c.jump.map(u8::from).unwrap_or(0) as u16;

    0b1110_0000_0000_0000 | (comp_bits << 6) | (dest_bits << 3) | jump_bits
}

impl From<Comp> for u8 {
    /// Converts a computation enum into the 7-bit Hack `comp` field.
    fn from(comp: Comp) -> Self {
        match comp {
            Comp::Zero => 0b0101010,
            Comp::One => 0b0111111,
            Comp::NegOne => 0b0111010,
            Comp::D => 0b0001100,
            Comp::A => 0b0110000,
            Comp::M => 0b1110000,
            Comp::NotD => 0b0001101,
            Comp::NotA => 0b0110001,
            Comp::NotM => 0b1110001,
            Comp::NegD => 0b0001111,
            Comp::NegA => 0b0110011,
            Comp::NegM => 0b1110011,
            Comp::DPlusOne => 0b0011111,
            Comp::APlusOne => 0b0110111,
            Comp::MPlusOne => 0b1110111,
            Comp::DMinusOne => 0b0001110,
            Comp::AMinusOne => 0b0110010,
            Comp::MMinusOne => 0b1110010,
            Comp::DPlusA => 0b0000010,
            Comp::DPlusM => 0b1000010,
            Comp::DMinusA => 0b0010011,
            Comp::DMinusM => 0b1010011,
            Comp::AMinusD => 0b0000111,
            Comp::MMinusD => 0b1000111,
            Comp::DAndA => 0b0000000,
            Comp::DAndM => 0b1000000,
            Comp::DOrA => 0b0010101,
            Comp::DOrM => 0b1010101,
        }
    }
}

impl From<Jump> for u8 {
    /// Converts a jump enum into the 3-bit Hack `jump` field.
    fn from(jump: Jump) -> Self {
        match jump {
            Jump::Jgt => 0b001,
            Jump::Jeq => 0b010,
            Jump::Jge => 0b011,
            Jump::Jlt => 0b100,
            Jump::Jne => 0b101,
            Jump::Jle => 0b110,
            Jump::Jmp => 0b111,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::{CInstruction, Dest};

    use super::*;

    #[test]
    fn encodes_known_words() {
        let resolved = vec![
            ResolvedInstruction::A(2),
            ResolvedInstruction::C(CInstruction {
                dest: Some(Dest {
                    a: false,
                    d: true,
                    m: false,
                }),
                comp: Comp::A,
                jump: None,
            }),
            ResolvedInstruction::C(CInstruction {
                dest: None,
                comp: Comp::Zero,
                jump: Some(Jump::Jmp),
            }),
        ];

        assert_eq!(
            encode_program(&resolved),
            vec![
                "0000000000000010".to_string(),
                "1110110000010000".to_string(),
                "1110101010000111".to_string(),
            ]
        );
    }

    #[test]
    fn comp_into_bits_matches_full_spec_table() {
        let cases = [
            (Comp::Zero, 0b0101010),
            (Comp::One, 0b0111111),
            (Comp::NegOne, 0b0111010),
            (Comp::D, 0b0001100),
            (Comp::A, 0b0110000),
            (Comp::M, 0b1110000),
            (Comp::NotD, 0b0001101),
            (Comp::NotA, 0b0110001),
            (Comp::NotM, 0b1110001),
            (Comp::NegD, 0b0001111),
            (Comp::NegA, 0b0110011),
            (Comp::NegM, 0b1110011),
            (Comp::DPlusOne, 0b0011111),
            (Comp::APlusOne, 0b0110111),
            (Comp::MPlusOne, 0b1110111),
            (Comp::DMinusOne, 0b0001110),
            (Comp::AMinusOne, 0b0110010),
            (Comp::MMinusOne, 0b1110010),
            (Comp::DPlusA, 0b0000010),
            (Comp::DPlusM, 0b1000010),
            (Comp::DMinusA, 0b0010011),
            (Comp::DMinusM, 0b1010011),
            (Comp::AMinusD, 0b0000111),
            (Comp::MMinusD, 0b1000111),
            (Comp::DAndA, 0b0000000),
            (Comp::DAndM, 0b1000000),
            (Comp::DOrA, 0b0010101),
            (Comp::DOrM, 0b1010101),
        ];

        for (comp, expected_bits) in cases {
            assert_eq!(u8::from(comp), expected_bits);
        }
    }

    #[test]
    fn jump_into_bits_matches_full_spec_table() {
        let cases = [
            (Jump::Jgt, 0b001),
            (Jump::Jeq, 0b010),
            (Jump::Jge, 0b011),
            (Jump::Jlt, 0b100),
            (Jump::Jne, 0b101),
            (Jump::Jle, 0b110),
            (Jump::Jmp, 0b111),
        ];

        for (jump, expected_bits) in cases {
            assert_eq!(u8::from(jump), expected_bits);
        }
    }
}
