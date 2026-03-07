mod encoder;
mod parser;
mod resolver;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};

/// Assembles Hack assembly source text into 16-bit binary instruction lines.
///
/// # Example
///
/// ```
/// use hack::assemble_source;
///
/// let asm = r#"
///     @2
///     D=A
///     @3
///     D=D+A
///     @0
///     M=D
/// "#;
/// let out = assemble_source(asm).expect("assembly should succeed");
///
/// assert_eq!(
///     out,
///     vec![
///         "0000000000000010".to_string(),
///         "1110110000010000".to_string(),
///         "0000000000000011".to_string(),
///         "1110000010010000".to_string(),
///         "0000000000000000".to_string(),
///         "1110001100001000".to_string(),
///     ]
/// );
/// ```
pub fn assemble_source(source: &str) -> Result<Vec<String>, String> {
    let parsed =
        parser::parse_program(source).map_err(|errs| parser::format_parse_errors(source, &errs))?;
    let resolved = resolver::resolve_program(&parsed)?;
    Ok(encoder::encode_program(&resolved))
}

/// Browser-facing wasm export that assembles source and returns newline-delimited machine code.
///
/// Errors are surfaced as thrown JavaScript exceptions containing chumsky/resolver diagnostics.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(js_name = assemble)]
pub fn assemble_wasm(source: &str) -> Result<String, JsValue> {
    assemble_source(source)
        .map(|lines| lines.join("\n"))
        .map_err(|err| JsValue::from_str(&err))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::assemble_source;

    #[test]
    fn asm_to_hack_pipeline_matches_reference_hack_files() {
        let test_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let mut asm_files = std::fs::read_dir(&test_dir)
            .expect("test dir should exist")
            .map(|entry| entry.expect("directory entry should be readable").path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("asm"))
            })
            .collect::<Vec<_>>();
        asm_files.sort();

        assert!(!asm_files.is_empty());

        for asm_file in asm_files {
            let hack_file = asm_file.with_extension("hack");
            assert!(hack_file.exists());

            let asm_src =
                std::fs::read_to_string(&asm_file).expect("asm fixture should be readable");
            let encoded = assemble_source(&asm_src).expect("fixture assembly should succeed");

            let expected = std::fs::read_to_string(&hack_file)
                .expect("hack fixture should be readable")
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>();

            assert_eq!(encoded, expected);
        }
    }

    #[test]
    fn assemble_source_reports_parse_errors() {
        let err = assemble_source("D=X+1\n").unwrap_err();
        assert!(err.contains("failed to parse assembly"));
        assert!(err.contains("D=X+1"));
    }

    #[test]
    fn assemble_source_reports_resolution_errors() {
        let err = assemble_source("(LOOP)\n(LOOP)\n@0\n").unwrap_err();
        assert!(err.contains("already defined"));
    }
}
