#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    String(String),
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Semicolon,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub fn lex(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            line += 1;
            column = 1;
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            column += 1;
            i += 1;
            continue;
        }

        let start_line = line;
        let start_column = column;

        let kind = match ch {
            '{' => { i += 1; column += 1; TokenKind::LBrace }
            '}' => { i += 1; column += 1; TokenKind::RBrace }
            '(' => { i += 1; column += 1; TokenKind::LParen }
            ')' => { i += 1; column += 1; TokenKind::RParen }
            ',' => { i += 1; column += 1; TokenKind::Comma }
            ';' => { i += 1; column += 1; TokenKind::Semicolon }
            '"' => {
                i += 1;
                column += 1;
                let mut value = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let current = chars[i];
                    if current == '"' {
                        i += 1;
                        column += 1;
                        closed = true;
                        break;
                    }
                    if current == '\n' {
                        return Err(format!("{start_line}:{start_column}: newline inside string literal"));
                    }
                    if current == '\\' {
                        i += 1;
                        column += 1;
                        if i >= chars.len() {
                            break;
                        }
                        let escaped = match chars[i] {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '"' => '"',
                            '\\' => '\\',
                            other => return Err(format!(
                                "{}:{}: unsupported escape sequence \\{}",
                                line, column, other
                            )),
                        };
                        value.push(escaped);
                    } else {
                        value.push(current);
                    }
                    i += 1;
                    column += 1;
                }
                if !closed {
                    return Err(format!("{start_line}:{start_column}: unterminated string literal"));
                }
                TokenKind::String(value)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                    column += 1;
                }
                TokenKind::Ident(chars[start..i].iter().collect())
            }
            _ => return Err(format!("{line}:{column}: unexpected character '{ch}'")),
        };

        tokens.push(Token { kind, line: start_line, column: start_column });
    }

    tokens.push(Token { kind: TokenKind::Eof, line, column });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_main_and_string() {
        let tokens = lex("main { print(\"hi\") }").unwrap();
        assert!(matches!(&tokens[0].kind, TokenKind::Ident(s) if s == "main"));
        assert!(tokens.iter().any(|t| matches!(&t.kind, TokenKind::String(s) if s == "hi")));
    }

    #[test]
    fn rejects_unterminated_string() {
        assert!(lex("main { print(\"oops) }").is_err());
    }
}
