use ariadne::{CharSet, Color, Config, IndexType, Label, Report, ReportKind, Source};
use chumsky::prelude::*;

pub type RichError = Rich<'static, char>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line_start_offset: usize,
    pub error: RichError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AValue {
    Literal(u16),
    Symbol(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comp {
    Zero,
    One,
    NegOne,
    D,
    A,
    M,
    NotD,
    NotA,
    NotM,
    NegD,
    NegA,
    NegM,
    DPlusOne,
    APlusOne,
    MPlusOne,
    DMinusOne,
    AMinusOne,
    MMinusOne,
    DPlusA,
    DPlusM,
    DMinusA,
    DMinusM,
    AMinusD,
    MMinusD,
    DAndA,
    DAndM,
    DOrA,
    DOrM,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jump {
    Jgt,
    Jeq,
    Jge,
    Jlt,
    Jne,
    Jle,
    Jmp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dest {
    pub a: bool,
    pub d: bool,
    pub m: bool,
}

impl Dest {
    /// Parses a dest mnemonic (`A`, `D`, `M`, or combinations) into destination flags.
    fn from_raw(raw: &str) -> Result<Self, String> {
        let mut dest = Self {
            a: false,
            d: false,
            m: false,
        };

        for ch in raw.chars() {
            match ch {
                'A' if !dest.a => dest.a = true,
                'D' if !dest.d => dest.d = true,
                'M' if !dest.m => dest.m = true,
                'A' | 'D' | 'M' => {
                    return Err(format!("duplicate register in dest mnemonic `{raw}`"));
                }
                _ => return Err(format!("invalid dest mnemonic `{raw}`")),
            }
        }

        Ok(dest)
    }
}

impl Comp {
    /// Parses a comp mnemonic into a normalized computation enum.
    fn from_raw(raw: &str) -> Result<Self, String> {
        match raw {
            "0" => Ok(Self::Zero),
            "1" => Ok(Self::One),
            "-1" => Ok(Self::NegOne),
            "D" => Ok(Self::D),
            "A" => Ok(Self::A),
            "M" => Ok(Self::M),
            "!D" => Ok(Self::NotD),
            "!A" => Ok(Self::NotA),
            "!M" => Ok(Self::NotM),
            "-D" => Ok(Self::NegD),
            "-A" => Ok(Self::NegA),
            "-M" => Ok(Self::NegM),
            "D+1" => Ok(Self::DPlusOne),
            "A+1" => Ok(Self::APlusOne),
            "M+1" => Ok(Self::MPlusOne),
            "D-1" => Ok(Self::DMinusOne),
            "A-1" => Ok(Self::AMinusOne),
            "M-1" => Ok(Self::MMinusOne),
            "D+A" => Ok(Self::DPlusA),
            "D+M" => Ok(Self::DPlusM),
            "D-A" => Ok(Self::DMinusA),
            "D-M" => Ok(Self::DMinusM),
            "A-D" => Ok(Self::AMinusD),
            "M-D" => Ok(Self::MMinusD),
            "D&A" => Ok(Self::DAndA),
            "D&M" => Ok(Self::DAndM),
            "D|A" => Ok(Self::DOrA),
            "D|M" => Ok(Self::DOrM),
            _ => Err(format!("invalid comp mnemonic `{raw}`")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CInstruction {
    pub dest: Option<Dest>,
    pub comp: Comp,
    pub jump: Option<Jump>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    A(AValue),
    C(CInstruction),
    L(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedInstruction {
    pub instruction: Instruction,
    pub line_number: usize,
}

/// Parses a full assembly source string into line-numbered instructions.
///
/// Empty lines and comment-only lines are skipped.
pub fn parse_program(source: &str) -> Result<Vec<ParsedInstruction>, Vec<ParseError>> {
    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    let mut line_start_offset = 0usize;

    for (idx, line) in source.lines().enumerate() {
        let line_number = idx + 1;

        match parse_line_with_offset(line, line_start_offset) {
            Ok(Some(instruction)) => parsed.push(ParsedInstruction {
                instruction,
                line_number,
            }),
            Ok(None) => {}
            Err(mut line_errors) => errors.append(&mut line_errors),
        }

        // `str::lines()` strips '\n', so account for one byte separator between lines.
        line_start_offset += line.len() + 1;
    }

    if errors.is_empty() {
        Ok(parsed)
    } else {
        Err(errors)
    }
}

/// Parses one source line into an instruction or `None` when the line is ignorable.
pub fn parse_line(line: &str) -> Result<Option<Instruction>, Vec<RichError>> {
    match line_parser().parse(line).into_result() {
        Ok(instruction) => Ok(instruction),
        Err(errs) => Err(errs.into_iter().map(|err| err.into_owned()).collect()),
    }
}

/// Renders parser `Rich` errors into multi-line diagnostics with source highlights.
pub fn format_parse_errors(source: &str, errors: &[ParseError]) -> String {
    errors
        .iter()
        .map(|err| render_parse_error(source, err))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Parses one line, offsetting spans into full-source byte indices.
fn parse_line_with_offset(
    line: &str,
    line_start_offset: usize,
) -> Result<Option<Instruction>, Vec<ParseError>> {
    parse_line(line).map_err(|errs| {
        errs.into_iter()
            .map(|error| ParseError {
                line_start_offset,
                error,
            })
            .collect()
    })
}

/// Renders one parse error using ariadne, preserving full-span context.
fn render_parse_error(source: &str, err: &ParseError) -> String {
    let span = err.error.span();
    let main_span = (span.start() + err.line_start_offset)..(span.end() + err.line_start_offset);

    let mut builder = Report::build(ReportKind::Error, main_span.clone())
        .with_config(
            Config::default()
                .with_color(false)
                .with_char_set(CharSet::Ascii)
                .with_index_type(IndexType::Byte),
        )
        .with_message("failed to parse assembly")
        .with_label(
            Label::new(main_span)
                .with_message(rich_reason_message(&err.error))
                .with_color(Color::Red),
        );

    for (context, span) in err.error.contexts() {
        let ctx = span.start() + err.line_start_offset..span.end() + err.line_start_offset;
        builder = builder.with_label(
            Label::new(ctx)
                .with_message(format!("while parsing {context}"))
                .with_color(Color::Blue),
        );
    }

    let report = builder.finish();
    let mut output = Vec::new();
    report
        .write(Source::from(source), &mut output)
        .expect("writing diagnostic into in-memory buffer should not fail");
    String::from_utf8_lossy(&output).trim_end().to_string()
}

/// Converts a `Rich` error reason into a concise human-facing label message.
fn rich_reason_message(err: &RichError) -> String {
    match err.reason() {
        chumsky::error::RichReason::Custom(msg) => msg.clone(),
        chumsky::error::RichReason::ExpectedFound { .. } => {
            let found = err
                .found()
                .map(|token| format!("`{token}`"))
                .unwrap_or_else(|| "end of input".to_string());
            let expected = err.expected().map(ToString::to_string).collect::<Vec<_>>();

            format!("found {found}; expected {}", join_expected(&expected))
        }
    }
}

/// Joins expected parser patterns into an English list.
fn join_expected(items: &[String]) -> String {
    let mut deduped = items.to_vec();
    deduped.sort();
    deduped.dedup();

    match deduped.as_slice() {
        [] => "something else".to_string(),
        [single] => single.clone(),
        [first, second] => format!("{first} or {second}"),
        many => {
            let mut out = many[..many.len() - 1].join(", ");
            out.push_str(", or ");
            out.push_str(&many[many.len() - 1]);
            out
        }
    }
}

/// Builds the parser for a complete source line, including optional trailing comments.
fn line_parser<'a>() -> impl Parser<'a, &'a str, Option<Instruction>, extra::Err<Rich<'a, char>>> {
    let ws = one_of(" \t\r").repeated().ignored();
    let comment = just("//").then(any().repeated()).ignored();

    ws.ignore_then(instruction_parser().or_not())
        .then_ignore(ws)
        .then_ignore(comment.or_not())
        .then_ignore(end())
}

/// Builds the parser for Hack instruction forms: `A`, `C`, and label pseudo-instructions.
fn instruction_parser<'a>() -> impl Parser<'a, &'a str, Instruction, extra::Err<Rich<'a, char>>> {
    let ws = one_of(" \t\r").repeated().ignored();
    let symbol_start =
        any().filter(|c: &char| c.is_ascii_alphabetic() || matches!(c, '_' | '.' | '$' | ':'));
    let symbol_rest =
        any().filter(|c: &char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$' | ':'));
    let symbol = symbol_start
        .then(symbol_rest.repeated())
        .to_slice()
        .map(str::to_owned);

    let number = text::int(10).to_slice().try_map(|digits: &str, span| {
        digits
            .parse::<u16>()
            .map_err(|_| Rich::custom(span, "A-instruction literal is out of range for u16"))
    });

    let a_instruction = just('@')
        .padded_by(ws)
        .ignore_then(number.map(AValue::Literal).or(symbol.map(AValue::Symbol)))
        .map(Instruction::A);

    let l_instruction = just('(')
        .padded_by(ws)
        .ignore_then(symbol)
        .then_ignore(just(')').padded_by(ws))
        .map(Instruction::L);

    let dest = one_of("ADM")
        .repeated()
        .at_least(1)
        .at_most(3)
        .collect::<String>()
        .try_map(|raw, span| Dest::from_raw(&raw).map_err(|msg| Rich::custom(span, msg)));

    let comp = one_of("ADM01!+-&|")
        .repeated()
        .at_least(1)
        .collect::<String>()
        .try_map(|raw, span| Comp::from_raw(&raw).map_err(|msg| Rich::custom(span, msg)));

    let jump = choice((
        just("JGT").to(Jump::Jgt),
        just("JEQ").to(Jump::Jeq),
        just("JGE").to(Jump::Jge),
        just("JLT").to(Jump::Jlt),
        just("JNE").to(Jump::Jne),
        just("JLE").to(Jump::Jle),
        just("JMP").to(Jump::Jmp),
    ));

    let c_with_dest = dest
        .then_ignore(just('=').padded_by(ws))
        .then(comp)
        .then(just(';').padded_by(ws).ignore_then(jump).or_not())
        .map(|((dest, comp), jump)| {
            Instruction::C(CInstruction {
                dest: Some(dest),
                comp,
                jump,
            })
        });

    let c_without_dest = comp
        .then(just(';').padded_by(ws).ignore_then(jump).or_not())
        .map(|(comp, jump)| {
            Instruction::C(CInstruction {
                dest: None,
                comp,
                jump,
            })
        });

    choice((a_instruction, l_instruction, c_with_dest, c_without_dest))
        .labelled("instruction")
        .as_context()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_c_and_l_instructions() {
        assert_eq!(
            parse_line("@123").unwrap(),
            Some(Instruction::A(AValue::Literal(123)))
        );
        assert_eq!(
            parse_line("@counter").unwrap(),
            Some(Instruction::A(AValue::Symbol("counter".to_string())))
        );
        assert_eq!(
            parse_line("(LOOP)").unwrap(),
            Some(Instruction::L("LOOP".to_string()))
        );
        assert_eq!(
            parse_line("MD=D+1;JGT").unwrap(),
            Some(Instruction::C(CInstruction {
                dest: Some(Dest {
                    a: false,
                    d: true,
                    m: true,
                }),
                comp: Comp::DPlusOne,
                jump: Some(Jump::Jgt),
            }))
        );
    }

    #[test]
    fn ignores_blank_and_comment_only_lines() {
        assert_eq!(parse_line("   ").unwrap(), None);
        assert_eq!(parse_line("   // full comment").unwrap(), None);
        assert_eq!(
            parse_line("D=M+1   // trailing comment").unwrap(),
            Some(Instruction::C(CInstruction {
                dest: Some(Dest {
                    a: false,
                    d: true,
                    m: false,
                }),
                comp: Comp::MPlusOne,
                jump: None,
            }))
        );
    }

    #[test]
    fn tracks_original_line_numbers() {
        let src = "\
// ignore
@2
D=A
(LOOP)
@LOOP
0;JMP
";

        let parsed = parse_program(src).unwrap();
        assert_eq!(parsed.len(), 5);
        assert_eq!(parsed[0].line_number, 2);
        assert_eq!(parsed[2].line_number, 4);
        assert_eq!(parsed[4].line_number, 6);
    }

    #[test]
    fn rejects_invalid_dest_and_comp_forms() {
        assert!(parse_line("MM=D+1").is_err());
        assert!(parse_line("D=X+1").is_err());
    }

    #[test]
    fn rejects_a_literal_out_of_range() {
        assert!(parse_line("@65536").is_err());
    }

    #[test]
    fn dest_parser_rejects_invalid_register_char() {
        assert!(Dest::from_raw("X").is_err());
    }

    #[test]
    fn renders_rich_span_diagnostics() {
        let src = "D=X+1\n";
        let errs = parse_program(src).unwrap_err();
        let rendered = format_parse_errors(src, &errs);

        assert!(rendered.contains("failed to parse assembly"));
        assert!(rendered.contains("D=X+1"));
        assert!(rendered.contains("expected"));
        assert!(rendered.contains("while parsing instruction"));
    }

    #[test]
    fn renders_custom_parse_error_message() {
        let src = "@65536\n";
        let errs = parse_program(src).unwrap_err();
        let rendered = format_parse_errors(src, &errs);

        assert!(rendered.contains("A-instruction literal is out of range for u16"));
    }

    #[test]
    fn join_expected_formats_small_lists() {
        assert_eq!(join_expected(&["alpha".to_string()]), "alpha");
        assert_eq!(
            join_expected(&["alpha".to_string(), "beta".to_string()]),
            "alpha or beta"
        );
    }

    #[test]
    fn renders_end_of_input_in_expected_found_messages() {
        let src = "D=\n";
        let errs = parse_program(src).unwrap_err();
        let rendered = format_parse_errors(src, &errs);
        assert!(rendered.contains("found end of input"));
    }
}
