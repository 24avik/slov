mod codegen;
mod lexer;
mod parser;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn usage() {
    eprintln!("SLOV compiler prototype");
    eprintln!("Usage:");
    eprintln!("  slov check <source.slov>");
    eprintln!("  slov build <source.slov> [-o output]");
}

fn output_path(source: &Path, args: &[String]) -> PathBuf {
    if let Some(pos) = args.iter().position(|a| a == "-o") {
        if let Some(value) = args.get(pos + 1) {
            return PathBuf::from(value);
        }
    }
    let mut path = source.file_stem().unwrap_or_default().to_os_string();
    #[cfg(windows)]
    path.push(".exe");
    PathBuf::from(path)
}

fn compile(source_path: &Path, output: &Path) -> Result<(), String> {
    let source = fs::read_to_string(source_path)
        .map_err(|e| format!("could not read {}: {e}", source_path.display()))?;

    let tokens = lexer::lex(&source)?;
    let program = parser::parse(tokens)?;
    let assembly = codegen::emit_x86_64_linux(&program);

    let mut asm_path = env::temp_dir();
    let stem = output.file_name().unwrap_or_default().to_string_lossy();
    asm_path.push(format!("slov_{}_{}.s", stem, std::process::id()));
    fs::write(&asm_path, assembly)
        .map_err(|e| format!("could not write temporary assembly: {e}"))?;

    let result = Command::new("cc")
        .arg(&asm_path)
        .arg("-o")
        .arg(output)
        .output();

    let _ = fs::remove_file(&asm_path);

    let result = result.map_err(|e| {
        format!("could not run the system C linker 'cc': {e}. Install GCC or Clang.")
    })?;

    if !result.status.success() {
        return Err(format!(
            "native linking failed:\n{}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
        std::process::exit(2);
    }

    let command = &args[0];
    let source = Path::new(&args[1]);

    let result = match command.as_str() {
        "check" => {
            match fs::read_to_string(source)
                .map_err(|e| format!("could not read {}: {e}", source.display()))
                .and_then(|text| lexer::lex(&text))
                .and_then(parser::parse)
            {
                Ok(_) => {
                    println!("SLOV check passed: {}", source.display());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        "build" => {
            let output = output_path(source, &args[2..]);
            compile(source, &output).map(|_| {
                println!("Built native executable: {}", output.display());
            })
        }
        _ => {
            usage();
            Err(format!("unknown command: {command}"))
        }
    };

    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
