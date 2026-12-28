use crate::lexer::{Token, TokenKind};
#[derive(Debug, Clone, PartialEq)]
pub struct Program { pub statements: Vec<Statement> }
#[derive(Debug, Clone, PartialEq)]
pub enum Statement { Binding { name:String, mutable:bool, value:Expr }, Print(Expr) }
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Integer(i64), String(String), Bool(bool), Variable(String), Neg(Box<Expr>),
    Binary { op:BinaryOp, left:Box<Expr>, right:Box<Expr> },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp { Add,Sub,Mul,Div,Rem,Eq,Ne,Lt,Le,Gt,Ge }
pub fn parse(tokens:Vec<Token>)->Result<Program,String> { Parser{tokens,pos:0}.program() }
struct Parser { tokens:Vec<Token>, pos:usize }
impl Parser {
 fn cur(&self)->&Token { &self.tokens[self.pos] }
 fn take(&mut self)->Token { let t=self.tokens[self.pos].clone(); if !matches!(t.kind,TokenKind::Eof){self.pos+=1;} t }
 fn err(&self,s:&str)->String { format!("{}:{}: {s}",self.cur().line,self.cur().column) }
 fn expect(&mut self,k:TokenKind,s:&str)->Result<(),String>{if self.cur().kind==k{self.take();Ok(())}else{Err(self.err(s))}}
 fn ident(&mut self,s:&str)->Result<(),String>{if matches!(&self.cur().kind,TokenKind::Ident(x) if x==s){self.take();Ok(())}else{Err(self.err(&format!("expected '{s}'")))}}
 fn program(mut self)->Result<Program,String>{
  self.ident("main")?; self.expect(TokenKind::LBrace,"expected '{' after main")?;
  let mut statements=Vec::new();
  while !matches!(self.cur().kind,TokenKind::RBrace|TokenKind::Eof){
   if matches!(self.cur().kind,TokenKind::Semicolon){self.take();continue;}
   statements.push(self.statement()?);
  }
  self.expect(TokenKind::RBrace,"expected '}' to close main")?;
  if !matches!(self.cur().kind,TokenKind::Eof){return Err(self.err("unexpected content after main"));}
  Ok(Program{statements})
 }
 fn statement(&mut self)->Result<Statement,String>{
  if matches!(&self.cur().kind,TokenKind::Ident(x) if x=="print"){
   self.take(); self.expect(TokenKind::LParen,"expected '(' after print")?;
   let e=self.expr(0)?; self.expect(TokenKind::RParen,"expected ')' after print value")?;
   if matches!(self.cur().kind,TokenKind::Semicolon){self.take();}
   return Ok(Statement::Print(e));
  }
  let mutable=matches!(&self.cur().kind,TokenKind::Ident(x) if x=="mut");
  if mutable {self.take();}
  let name=match self.take(){Token{kind:TokenKind::Ident(x),..}=>x,t=>return Err(format!("{}:{}: expected variable name",t.line,t.column))};
  self.expect(TokenKind::Equal,"expected '=' after variable name")?;
  let value=self.expr(0)?;
  if matches!(self.cur().kind,TokenKind::Semicolon){self.take();}
  Ok(Statement::Binding{name,mutable,value})
 }
 fn prec(k:&TokenKind)->Option<(u8,BinaryOp)>{
  Some(match k{
   TokenKind::EqualEqual=>(1,BinaryOp::Eq),TokenKind::BangEqual=>(1,BinaryOp::Ne),
   TokenKind::Less=>(1,BinaryOp::Lt),TokenKind::LessEqual=>(1,BinaryOp::Le),
   TokenKind::Greater=>(1,BinaryOp::Gt),TokenKind::GreaterEqual=>(1,BinaryOp::Ge),
   TokenKind::Plus=>(2,BinaryOp::Add),TokenKind::Minus=>(2,BinaryOp::Sub),
   TokenKind::Star=>(3,BinaryOp::Mul),TokenKind::Slash=>(3,BinaryOp::Div),TokenKind::Percent=>(3,BinaryOp::Rem),_=>return None})
 }
 fn expr(&mut self,min:u8)->Result<Expr,String>{
  let mut left=self.primary()?;
  while let Some((p,op))=Self::prec(&self.cur().kind){if p<min{break;}self.take();let right=self.expr(p+1)?;left=Expr::Binary{op,left:Box::new(left),right:Box::new(right)};}
  Ok(left)
 }
 fn primary(&mut self)->Result<Expr,String>{
  let t=self.take();
  match t.kind{
   TokenKind::Integer(n)=>Ok(Expr::Integer(n)),TokenKind::String(s)=>Ok(Expr::String(s)),
   TokenKind::Ident(s) if s=="true"=>Ok(Expr::Bool(true)),TokenKind::Ident(s) if s=="false"=>Ok(Expr::Bool(false)),
   TokenKind::Ident(s)=>Ok(Expr::Variable(s)),TokenKind::Minus=>Ok(Expr::Neg(Box::new(self.primary()?))),
   TokenKind::LParen=>{let e=self.expr(0)?;self.expect(TokenKind::RParen,"expected ')'")?;Ok(e)},
   _=>Err(format!("{}:{}: expected expression",t.line,t.column))
  }
 }
}
