use crate::lexer::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Print(String),
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, String> {
    let mut parser = Parser { tokens, current: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    fn current(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.current].clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.current += 1;
        }
        token
    }

    fn error(&self, message: &str) -> String {
        format!("{}:{}: {message}", self.current().line, self.current().column)
    }

    fn expect_ident(&mut self, expected: &str) -> Result<(), String> {
        match &self.current().kind {
            TokenKind::Ident(name) if name == expected => { self.advance(); Ok(()) }
            _ => Err(self.error(&format!("expected '{expected}'"))),
        }
    }

    fn expect(&mut self, expected: TokenKind, description: &str) -> Result<(), String> {
        if self.current().kind == expected {
            self.advance();
            Ok(())
        } else {
            Err(self.error(&format!("expected {description}")))
        }
    }

    fn parse_program(&mut self) -> Result<Program, String> {
        self.expect_ident("main")?;
        self.expect(TokenKind::LBrace, "'{' after main")?;

        let mut statements = Vec::new();
        while !matches!(self.current().kind, TokenKind::RBrace | TokenKind::Eof) {
            if matches!(self.current().kind, TokenKind::Semicolon) {
                self.advance();
                continue;
            }
            statements.push(self.parse_statement()?);
        }

        self.expect(TokenKind::RBrace, "'}' to close main")?;
        if !matches!(self.current().kind, TokenKind::Eof) {
            return Err(self.error("unexpected content after main block"));
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        self.expect_ident("print")?;
        self.expect(TokenKind::LParen, "'(' after print")?;
        let value = match self.advance() {
            Token { kind: TokenKind::String(value), .. } => value,
            token => return Err(format!(
                "{}:{}: this prototype supports print(\"string\") only",
                token.line, token.column
            )),
        };
        self.expect(TokenKind::RParen, "')' after print argument")?;
        if matches!(self.current().kind, TokenKind::Semicolon) {
            self.advance();
        }
        Ok(Statement::Print(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    #[test]
    fn parses_print_program() {
        let program = parse(lex("main { print(\"hello\") }").unwrap()).unwrap();
        assert_eq!(program.statements, vec![Statement::Print("hello".into())]);
    }

    #[test]
    fn requires_main() {
        assert!(parse(lex("print(\"hello\")").unwrap()).is_err());
    }
}
