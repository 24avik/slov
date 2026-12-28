use std::collections::HashMap;
use crate::parser::{BinaryOp,Expr,Program,Statement};
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum Type { Int,String,Bool }
#[derive(Debug,Clone)] pub struct Variable { pub ty:Type,pub mutable:bool,pub slot:usize }
#[derive(Debug,Clone)] pub struct TypedProgram { pub variables:HashMap<String,Variable>,pub slot_count:usize }
pub fn check(p:&Program)->Result<TypedProgram,String>{
 let mut vars=HashMap::new();let mut slots=0;
 for s in &p.statements { match s {
  Statement::Binding{name,mutable,value}=>{
   let actual=infer(value,&vars)?;
   if let Some(old)=vars.get(name){
    if *mutable{return Err(format!("variable '{name}' is already declared"));}
    if !old.mutable{return Err(format!("cannot assign to immutable variable '{name}'; use 'mut'"));}
    if old.ty!=actual{return Err(format!("type mismatch for '{name}': expected {}, found {}",label(old.ty),label(actual)));}
   }else{
    vars.insert(name.clone(),Variable{ty:actual,mutable:*mutable,slot:slots});slots+=1;
   }
  },
  Statement::Print(e)=>{infer(e,&vars)?;}
 }}
 Ok(TypedProgram{variables:vars,slot_count:slots})
}
fn label(t:Type)->&'static str{match t{Type::Int=>"i64",Type::String=>"String",Type::Bool=>"bool"}}
fn infer(e:&Expr,vars:&HashMap<String,Variable>)->Result<Type,String>{match e{
 Expr::Integer(_)=>Ok(Type::Int),Expr::String(_)=>Ok(Type::String),Expr::Bool(_)=>Ok(Type::Bool),
 Expr::Variable(n)=>vars.get(n).map(|v|v.ty).ok_or_else(||format!("unknown variable '{n}'")),
 Expr::Neg(x)=>{if infer(x,vars)?!=Type::Int{return Err("unary '-' requires i64".into());}Ok(Type::Int)},
 Expr::Binary{op,left,right}=>{
  let a=infer(left,vars)?;let b=infer(right,vars)?;
  use BinaryOp::*;
  match op{
   Add|Sub|Mul|Div|Rem=>if a==Type::Int&&b==Type::Int{Ok(Type::Int)}else{Err("arithmetic operators require i64 operands".into())},
   Eq|Ne=>if a==b&&a!=Type::String{Ok(Type::Bool)}else{Err("equality requires matching i64 or bool operands".into())},
   Lt|Le|Gt|Ge=>if a==Type::Int&&b==Type::Int{Ok(Type::Bool)}else{Err("ordered comparisons require i64 operands".into())},
  }
 }}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer, parser};

    fn check_source(source: &str) -> Result<TypedProgram, String> {
        let tokens = lexer::lex(source)?;
        let program = parser::parse(tokens)?;
        check(&program)
    }

    #[test]
    fn accepts_inferred_types_and_mutable_reassignment() {
        assert!(check_source("main { mut n = 1 n = n + 2 print(n) }").is_ok());
    }

    #[test]
    fn rejects_duplicate_mutable_declaration() {
        assert!(check_source("main { mut n = 1 mut n = 2 }").is_err());
    }

    #[test]
    fn accepts_reassignment_without_mut_keyword() {
        assert!(check_source("main { mut n = 1 n = 2 }").is_ok());
    }

    #[test]
    fn rejects_assignment_to_immutable_binding() {
        assert!(check_source("main { n = 1 n = 2 }").is_err());
    }

    #[test]
    fn rejects_mismatched_assignment() {
        assert!(check_source("main { mut n = 1 n = \"wrong\" }").is_err());
    }

    #[test]
    fn rejects_unknown_variable() {
        assert!(check_source("main { print(missing) }").is_err());
    }

    #[test]
    fn rejects_string_arithmetic() {
        assert!(check_source("main { print(\"a\" + \"b\") }").is_err());
    }
}
