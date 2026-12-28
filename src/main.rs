mod codegen;
mod lexer;
mod parser;
mod types;
use std::{env,fs,path::{Path,PathBuf},process::Command};
fn usage(){eprintln!("SLOV stage 2 compiler\nUsage: slov check <file.slov> | slov build <file.slov> [-o output]");}
fn output_path(src:&Path,args:&[String])->PathBuf{
 if let Some(i)=args.iter().position(|x|x=="-o"){if let Some(v)=args.get(i+1){return PathBuf::from(v);}}
 let mut p=src.file_stem().unwrap_or_default().to_os_string();#[cfg(windows)]p.push(".exe");PathBuf::from(p)
}
fn load(path:&Path)->Result<(parser::Program,types::TypedProgram),String>{
 let src=fs::read_to_string(path).map_err(|e|format!("could not read {}: {e}",path.display()))?;
 let p=parser::parse(lexer::lex(&src)?)?;let t=types::check(&p)?;Ok((p,t))
}
fn build(src:&Path,out:&Path)->Result<(),String>{
 let(p,t)=load(src)?;let asm=codegen::emit_x86_64_linux(&p,&t);
 let mut tmp=env::temp_dir();tmp.push(format!("slov_{}_{}.s",out.file_name().unwrap_or_default().to_string_lossy(),std::process::id()));
 fs::write(&tmp,asm).map_err(|e|format!("cannot write temporary assembly: {e}"))?;
 let result=Command::new("cc").arg(&tmp).arg("-o").arg(out).output();let _=fs::remove_file(&tmp);
 let result=result.map_err(|e|format!("cannot run cc: {e}; install GCC or Clang"))?;
 if !result.status.success(){return Err(format!("native linking failed:\n{}",String::from_utf8_lossy(&result.stderr)));}Ok(())
}
fn main(){
 let a:Vec<String>=env::args().skip(1).collect();if a.len()<2{usage();std::process::exit(2);}
 let src=Path::new(&a[1]);let result=match a[0].as_str(){
 "check"=>load(src).map(|_|println!("SLOV check passed: {}",src.display())),
 "build"=>{let out=output_path(src,&a[2..]);build(src,&out).map(|_|println!("Built native executable: {}",out.display()))},
 _=>{usage();Err(format!("unknown command: {}",a[0]))}
 };
 if let Err(e)=result{eprintln!("error: {e}");std::process::exit(1);}
}
