#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String), Integer(i64), String(String),
    LBrace, RBrace, LParen, RParen, Semicolon,
    Plus, Minus, Star, Slash, Percent, Equal, EqualEqual, BangEqual,
    Less, LessEqual, Greater, GreaterEqual, Eof,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Token { pub kind: TokenKind, pub line: usize, pub column: usize }

pub fn lex(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let (mut i, mut line, mut col) = (0, 1, 1);
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' { line += 1; col = 1; i += 1; continue; }
        if c.is_whitespace() { col += 1; i += 1; continue; }
        let (sl, sc) = (line, col);
        let kind = match c {
            '{' => { i+=1; col+=1; TokenKind::LBrace }, '}' => { i+=1; col+=1; TokenKind::RBrace },
            '(' => { i+=1; col+=1; TokenKind::LParen }, ')' => { i+=1; col+=1; TokenKind::RParen },
            ';' => { i+=1; col+=1; TokenKind::Semicolon },
            '+' => { i+=1; col+=1; TokenKind::Plus }, '-' => { i+=1; col+=1; TokenKind::Minus },
            '*' => { i+=1; col+=1; TokenKind::Star }, '/' => { i+=1; col+=1; TokenKind::Slash },
            '%' => { i+=1; col+=1; TokenKind::Percent },
            '=' => { i+=1; col+=1; if i<chars.len() && chars[i]=='=' { i+=1; col+=1; TokenKind::EqualEqual } else { TokenKind::Equal } },
            '!' => { i+=1; col+=1; if i<chars.len() && chars[i]=='=' { i+=1; col+=1; TokenKind::BangEqual } else { return Err(format!("{line}:{col}: expected '=' after '!'")); } },
            '<' => { i+=1; col+=1; if i<chars.len() && chars[i]=='=' { i+=1; col+=1; TokenKind::LessEqual } else { TokenKind::Less } },
            '>' => { i+=1; col+=1; if i<chars.len() && chars[i]=='=' { i+=1; col+=1; TokenKind::GreaterEqual } else { TokenKind::Greater } },
            '"' => {
                i+=1; col+=1; let mut s=String::new(); let mut closed=false;
                while i<chars.len() {
                    let x=chars[i];
                    if x=='"' { i+=1; col+=1; closed=true; break; }
                    if x=='\n' { return Err(format!("{sl}:{sc}: newline inside string literal")); }
                    if x=='\\' {
                        i+=1; col+=1; if i>=chars.len() { break; }
                        s.push(match chars[i] { 'n'=>'\n','r'=>'\r','t'=>'\t','"'=>'"','\\'=>'\\', other=>return Err(format!("{line}:{col}: unsupported escape \\{other}")) });
                    } else { s.push(x); }
                    i+=1; col+=1;
                }
                if !closed { return Err(format!("{sl}:{sc}: unterminated string literal")); }
                TokenKind::String(s)
            }
            x if x.is_ascii_digit() => {
                let start=i; while i<chars.len() && chars[i].is_ascii_digit() { i+=1; col+=1; }
                let text:String=chars[start..i].iter().collect();
                TokenKind::Integer(text.parse::<i64>().map_err(|_| format!("{sl}:{sc}: integer literal exceeds i64"))?)
            }
            x if x.is_ascii_alphabetic() || x=='_' => {
                let start=i; while i<chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i]=='_') { i+=1; col+=1; }
                TokenKind::Ident(chars[start..i].iter().collect())
            }
            _ => return Err(format!("{line}:{col}: unexpected character '{c}'")),
        };
        tokens.push(Token { kind, line: sl, column: sc });
    }
    tokens.push(Token { kind: TokenKind::Eof, line, column: col });
    Ok(tokens)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lexes_ops_and_values() {
        let t=lex("mut x = 10 * 2\nprint(x >= 20)").unwrap();
        assert!(t.iter().any(|x| x.kind==TokenKind::Integer(10)));
        assert!(t.iter().any(|x| x.kind==TokenKind::GreaterEqual));
    }
    #[test] fn rejects_overflow_literal() { assert!(lex("9223372036854775808").is_err()); }
}
