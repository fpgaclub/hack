# Hack Assembler (Rust + Chumsky)

This crate implements a Hack assembler with a small public library API and a thin CLI wrapper.

- Library entrypoint: `hack::assemble_source(&str) -> Result<Vec<String>, String>`
- CLI entrypoint: `hack <input.asm> <output.hack>`

## Architecture

```text
.asm source text
      |
      v
+------------------+
| parser.rs        |
| (chumsky grammar)|
+------------------+
      |
      | Vec<ParsedInstruction>
      v
+------------------+
| resolver.rs      |
| (symbols + pass) |
+------------------+
      |
      | Vec<ResolvedInstruction>
      v
+------------------+
| encoder.rs       |
| (bit encoding)   |
+------------------+
      |
      | Vec<String> (16-bit binary lines)
      v
   .hack output
```

## Module Summary

- `src/lib.rs`
  - Owns internal module wiring.
  - Exposes the public assembly API (`assemble_source`).
  - Hosts integration-style fixture tests (`tests/fixtures/*.asm` vs `tests/fixtures/*.hack`).

- `src/parser.rs`
  - Defines assembly AST types (`Instruction`, `AValue`, `CInstruction`, `Comp`, `Jump`, `Dest`).
  - Uses `chumsky` to parse line-by-line Hack assembly.
  - Strips whitespace/comments and returns line-aware parse errors.

- `src/resolver.rs`
  - Performs symbol resolution in two passes.
  - Pass 1: resolves labels `(LABEL)` to ROM addresses.
  - Pass 2: resolves `@symbol` variables to RAM addresses (starting at 16).
  - Emits `ResolvedInstruction` (`A(u16)`/`C(...)`).

- `src/encoder.rs`
  - Encodes resolved instructions into final Hack machine binary strings.
  - Converts `Comp` and `Jump` enums to spec bit patterns via `From` impls.

- `src/main.rs`
  - CLI-only file I/O and argument handling.
  - Calls `hack::assemble_source` and writes output file.

## Data Contracts Between Stages

- Parser output: `Vec<ParsedInstruction>`
  - Includes original source `line_number` for diagnostics.

- Resolver output: `Vec<ResolvedInstruction>`
  - All symbols converted to concrete numeric addresses.

- Encoder output: `Vec<String>`
  - Each string is a 16-char binary machine instruction.

## Usage

CLI:

```bash
cargo run -- path/to/input.asm path/to/output.hack
```

Library:

```rust
use hack::assemble_source;

let out = assemble_source("@2\nD=A\n")?;
```

## Validation

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Web Runner

```bash
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="-C opt-level=z" \
wasm-pack build . --target web --release --out-dir web/pkg
```

## Acknowledgements

This project is based on the Hack platform and course materials from
[nand2tetris](https://www.nand2tetris.org/). Their work is an excellent
resource for learning computer architecture and systems from first principles.
