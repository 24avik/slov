use std::collections::HashMap;
use crate::parser::{BinaryOp,Expr,Program,Statement};
use crate::types::{Type,TypedProgram};
pub fn emit_x86_64_linux(p:&Program,t:&TypedProgram)->String{
 let mut strings=Vec::new();
 for s in &p.statements{match s{Statement::Binding{value,..}|Statement::Print(value)=>collect(value,&mut strings)}}
 let mut o=String::from(".section .rodata\n.Lfmt_i: .asciz \"%ld\\n\"\n.Lfmt_s: .asciz \"%s\\n\"\n.Ltrue: .asciz \"true\"\n.Lfalse: .asciz \"false\"\n");
 for (i,s) in strings.iter().enumerate(){o.push_str(&format!(".Lstr_{i}:\n  .byte "));for b in s.as_bytes(){o.push_str(&format!("{b}, "));}o.push_str("0\n");}
 o.push_str(".Loverflow_msg: .asciz \"SLOV runtime error: integer overflow\"\n.Ldivzero_msg: .asciz \"SLOV runtime error: division by zero\"\n");
 let frame=((t.slot_count*8+15)/16)*16;
 o.push_str("\n.section .text\n.globl main\n.type main, @function\nmain:\n  push %rbp\n  mov %rsp, %rbp\n");
 if frame>0{o.push_str(&format!("  sub ${}, %rsp\n", frame));}
 let offsets:HashMap<String,i32>=t.variables.iter().map(|(n,v)|(n.clone(),-8*(v.slot as i32+1))).collect();
 for s in &p.statements{match s{
  Statement::Binding{name,value,..}=>{emit(value,&mut o,&offsets,&strings);if let Some(off)=offsets.get(name){o.push_str(&format!("  mov %rax, {off}(%rbp)\n"));}},
  Statement::Print(e)=>{emit(e,&mut o,&offsets,&strings);match ty(e,t){
   Type::Int=>o.push_str("  mov %rax, %rsi\n  lea .Lfmt_i(%rip), %rdi\n  xor %eax, %eax\n  call printf@PLT\n"),
   Type::String=>o.push_str("  mov %rax, %rsi\n  lea .Lfmt_s(%rip), %rdi\n  xor %eax, %eax\n  call printf@PLT\n"),
   Type::Bool=>o.push_str("  test %rax, %rax\n  lea .Lfalse(%rip), %rsi\n  lea .Ltrue(%rip), %rdx\n  cmovne %rdx, %rsi\n  lea .Lfmt_s(%rip), %rdi\n  xor %eax, %eax\n  call printf@PLT\n")
  }}
 }}
 o.push_str("  xor %eax, %eax\n  leave\n  ret\n.Lslov_overflow:\n  and $-16, %rsp\n  lea .Loverflow_msg(%rip), %rdi\n  call puts@PLT\n  mov $1, %edi\n  call exit@PLT\n.Lslov_divzero:\n  and $-16, %rsp\n  lea .Ldivzero_msg(%rip), %rdi\n  call puts@PLT\n  mov $1, %edi\n  call exit@PLT\n.section .note.GNU-stack,\"\",@progbits\n");o
}
fn collect(e:&Expr,v:&mut Vec<String>){match e{Expr::String(s)=>if !v.contains(s){v.push(s.clone())},Expr::Neg(x)=>collect(x,v),Expr::Binary{left,right,..}=>{collect(left,v);collect(right,v)},_=>{}}}
fn emit(e:&Expr,o:&mut String,offs:&HashMap<String,i32>,strings:&[String]){
 match e{
  Expr::Integer(n)=>o.push_str(&format!("  movabs ${n}, %rax\n")),
  Expr::Bool(b)=>o.push_str(&format!("  mov ${}, %rax\n",if *b{1}else{0})),
  Expr::String(s)=>{let i=strings.iter().position(|x|x==s).unwrap_or(0);o.push_str(&format!("  lea .Lstr_{i}(%rip), %rax\n"));},
  Expr::Variable(n)=>if let Some(off)=offs.get(n){o.push_str(&format!("  mov {off}(%rbp), %rax\n"));},
  Expr::Neg(x)=>{emit(x,o,offs,strings);o.push_str("  neg %rax\n  jo .Lslov_overflow\n");},
  Expr::Binary{op,left,right}=>{
   emit(left,o,offs,strings);o.push_str("  push %rax\n");emit(right,o,offs,strings);o.push_str("  mov %rax, %rcx\n  pop %rax\n");
   match op{
    BinaryOp::Add=>o.push_str("  add %rcx, %rax\n  jo .Lslov_overflow\n"),
    BinaryOp::Sub=>o.push_str("  sub %rcx, %rax\n  jo .Lslov_overflow\n"),
    BinaryOp::Mul=>o.push_str("  imul %rcx, %rax\n  jo .Lslov_overflow\n"),
    BinaryOp::Div|BinaryOp::Rem=>{o.push_str("  test %rcx, %rcx\n  je .Lslov_divzero\n  movabs $0x8000000000000000, %rdx\n  cmp %rdx, %rax\n  jne 1f\n  cmp $-1, %rcx\n  je .Lslov_overflow\n1:\n  cqto\n  idiv %rcx\n");if matches!(op,BinaryOp::Rem){o.push_str("  mov %rdx, %rax\n");}},
    _=>{let cc=match op{BinaryOp::Eq=>"e",BinaryOp::Ne=>"ne",BinaryOp::Lt=>"l",BinaryOp::Le=>"le",BinaryOp::Gt=>"g",BinaryOp::Ge=>"ge",_=>"e"};o.push_str(&format!("  cmp %rcx, %rax\n  set{cc} %al\n  movzbq %al, %rax\n"));}
   }
  }
 }
}
fn ty(e:&Expr,t:&TypedProgram)->Type{match e{
 Expr::Integer(_)|Expr::Neg(_)=>Type::Int,Expr::String(_)=>Type::String,Expr::Bool(_)=>Type::Bool,
 Expr::Variable(n)=>t.variables.get(n).map(|v|v.ty).unwrap_or(Type::Int),
 Expr::Binary{op,..}=>match op{BinaryOp::Eq|BinaryOp::Ne|BinaryOp::Lt|BinaryOp::Le|BinaryOp::Gt|BinaryOp::Ge=>Type::Bool,_=>Type::Int}
}}
