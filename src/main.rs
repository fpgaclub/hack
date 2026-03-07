use std::path::Path;

/// Runs the CLI and exits with a non-zero code when assembly fails.
fn main() {
    let program_name = std::env::args()
        .next()
        .unwrap_or_else(|| "hack".to_string());

    let mut args = std::env::args().skip(1);
    let input = args.next();
    let output = args.next();
    let extra = args.next();

    let (input, output) = match (input, output, extra) {
        (Some(input), Some(output), None) => (input, output),
        _ => {
            eprintln!("usage: {program_name} <input.asm> <output.hack>");
            std::process::exit(1);
        }
    };

    let input_path = Path::new(&input);
    let output_path = Path::new(&output);
    let source = match std::fs::read_to_string(input_path) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("failed to read {}: {err}", input_path.display());
            std::process::exit(1);
        }
    };
    let binary_lines = match hack::assemble_source(&source) {
        Ok(lines) => lines,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let mut encoded = binary_lines.join("\n");
    if !encoded.is_empty() {
        encoded.push('\n');
    }

    if let Err(err) = std::fs::write(output_path, encoded) {
        eprintln!("failed to write {}: {err}", output_path.display());
        std::process::exit(1);
    }
}
