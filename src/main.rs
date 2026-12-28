mod codegen;
mod lexer;
mod parser;
mod types;

use std::{
    env, fs,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

fn usage() {
    eprintln!(
        "SLOV stage 2 compiler\nUsage:\n  slov check <file.slov>\n  slov build <file.slov> [-o output]"
    );
}

fn parse_output_path(args: &[String], src: &Path) -> Result<PathBuf, String> {
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                if output.is_some() {
                    return Err("'-o' may only be specified once".into());
                }
                let value = args.get(i + 1).ok_or("missing path after '-o'")?;
                if value.starts_with('-') {
                    return Err("output path after '-o' cannot start with '-'".into());
                }
                if value.is_empty() {
                    return Err("output path cannot be empty".into());
                }
                output = Some(PathBuf::from(value));
                i += 2;
            }
            other => return Err(format!("unexpected build argument: {other}")),
        }
    }

    Ok(output.unwrap_or_else(|| {
        let mut path = src.file_stem().unwrap_or_default().to_os_string();
        if cfg!(windows) {
            path.push(".exe");
        }
        PathBuf::from(path)
    }))
}

fn load(path: &Path) -> Result<(parser::Program, types::TypedProgram), String> {
    let source = fs::read_to_string(path)
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let tokens = lexer::lex(&source)?;
    let program = parser::parse(tokens)?;
    let typed = types::check(&program)?;
    Ok((program, typed))
}

fn create_temp_assembly(contents: &str) -> Result<PathBuf, String> {
    let dir = env::temp_dir();
    for _ in 0..32 {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("system clock error: {e}"))?
            .as_nanos();
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(
            "slov-{}-{timestamp}-{counter}.s",
            std::process::id()
        ));

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);

        match options.open(&path) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(contents.as_bytes()) {
                    let _ = fs::remove_file(&path);
                    return Err(format!("cannot write temporary assembly: {error}"));
                }
                return Ok(path);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!("cannot securely create temporary assembly: {error}"));
            }
        }
    }
    Err("could not allocate a unique temporary assembly file".into())
}

fn build(src: &Path, out: &Path) -> Result<(), String> {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("native build is currently supported only on Linux x86-64".into());
    }

    let (program, typed) = load(src)?;
    let assembly = codegen::emit_x86_64_linux(&program, &typed);
    let temporary = create_temp_assembly(&assembly)?;

    let result = Command::new("cc")
        .arg(&temporary)
        .arg("-o")
        .arg(out)
        .output();

    let cleanup = fs::remove_file(&temporary);
    if let Err(error) = cleanup {
        eprintln!(
            "warning: could not remove temporary file {}: {error}",
            temporary.display()
        );
    }

    let result = result.map_err(|e| format!("cannot run cc: {e}; install GCC or Clang"))?;
    if !result.status.success() {
        return Err(format!(
            "native linking failed:\n{}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
        return Err("missing command or source file".into());
    }

    let source = Path::new(&args[1]);
    match args[0].as_str() {
        "check" => {
            if args.len() != 2 {
                return Err("'check' accepts exactly one source file".into());
            }
            load(source)?;
            println!("SLOV check passed: {}", source.display());
            Ok(())
        }
        "build" => {
            let output = parse_output_path(&args[2..], source)?;
            build(source, &output)?;
            println!("Built native executable: {}", output.display());
            Ok(())
        }
        command => {
            usage();
            Err(format!("unknown command: {command}"))
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
