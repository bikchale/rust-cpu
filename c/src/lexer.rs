//mod cpp;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Identifiers & Literals
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    CharLit(char),

    // Core Keywords
    Int, Char, Void, Float, Double,
    If, Else, While, For, Do, Return, Break, Continue,
    Struct, Enum, Typedef, Sizeof, Const, Static,

    // Delimiters
    LParen, RParen,     // ( )
    LBrace, RBrace,     // { }
    LBracket, RBracket, // [ ]
    Semi, Comma, Dot, Arrow, Question, Colon, // ; , . -> ? :

    // Arithmetic & Bitwise
    Plus, Minus, Star, Slash, Percent, // + - * / %
    PlusPlus, MinusMinus,              // ++ --
    Amp, Pipe, Caret, Tilde,           // & | ^ ~
    Shl, Shr,                          // << >>

    // Assignment & Comparison
    Assign, PlusAssign, MinusAssign, StarAssign, SlashAssign, // = += -= *= /=
    Eq, Ne, Lt, Gt, Le, Ge,            // == != < > <= >=
    AndAnd, OrOr, Bang,                // && || !

    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut line = 1;

    while i < bytes.len() {
        let b = bytes[i];

        // 1. Whitespace & Newlines
        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }

        // 2. Identifiers & Keywords
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            let kind = match word {
                "int" => TokenKind::Int,
                "char" => TokenKind::Char,
                "void" => TokenKind::Void,
                "float" => TokenKind::Float,
                "double" => TokenKind::Double,
                "if" => TokenKind::If,
                "else" => TokenKind::Else,
                "while" => TokenKind::While,
                "for" => TokenKind::For,
                "do" => TokenKind::Do,
                "return" => TokenKind::Return,
                "break" => TokenKind::Break,
                "continue" => TokenKind::Continue,
                "struct" => TokenKind::Struct,
                "enum" => TokenKind::Enum,
                "typedef" => TokenKind::Typedef,
                "sizeof" => TokenKind::Sizeof,
                "const" => TokenKind::Const,
                "static" => TokenKind::Static,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token { kind, line });
            continue;
        }

        // 3. Numbers (Ints, Floats, Hex)
        if b.is_ascii_digit() {
            let start = i;
            let mut is_float = false;
            if bytes[i..].starts_with(b"0x") || bytes[i..].starts_with(b"0X") {
                i += 2;
                while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let val = i64::from_str_radix(&src[start + 2..i], 16)
                    .map_err(|e| format!("Line {}: invalid hex literal: {}", line, e))?;
                tokens.push(Token { kind: TokenKind::IntLit(val), line });
            } else {
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    if bytes[i] == b'.' {
                        is_float = true;
                    }
                    i += 1;
                }
                let num_str = &src[start..i];
                // Skip optional suffixes like 'f', 'u', 'l'
                while i < bytes.len() && matches!(bytes[i], b'f' | b'F' | b'u' | b'U' | b'l' | b'L') {
                    i += 1;
                }
                if is_float {
                    let val: f64 = num_str.parse()
                        .map_err(|e| format!("Line {}: invalid float: {}", line, e))?;
                    tokens.push(Token { kind: TokenKind::FloatLit(val), line });
                } else {
                    let val: i64 = num_str.parse()
                        .map_err(|e| format!("Line {}: invalid int: {}", line, e))?;
                    tokens.push(Token { kind: TokenKind::IntLit(val), line });
                }
            }
            continue;
        }

        // 4. String Literals
        if b == b'"' {
            i += 1;
            let mut s = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 1;
                    s.push(unescape_char(bytes[i]));
                } else {
                    s.push(bytes[i] as char);
                }
                i += 1;
            }
            if i >= bytes.len() {
                return Err(format!("Line {}: unterminated string literal", line));
            }
            i += 1; // Closing '"'
            tokens.push(Token { kind: TokenKind::StringLit(s), line });
            continue;
        }

        // 5. Character Literals
        if b == b'\'' {
            i += 1;
            let ch = if i < bytes.len() && bytes[i] == b'\\' {
                i += 1;
                unescape_char(*bytes.get(i).ok_or_else(|| format!("Line {}: empty char", line))?)
            } else {
                *bytes.get(i).ok_or_else(|| format!("Line {}: empty char", line))? as char
            };
            i += 1;
            if bytes.get(i) != Some(&b'\'') {
                return Err(format!("Line {}: unterminated char literal", line));
            }
            i += 1;
            tokens.push(Token { kind: TokenKind::CharLit(ch), line });
            continue;
        }

        // 6. Multi-char & Single-char Operators
        let next = bytes.get(i + 1).copied();
        let (kind, len) = match (b, next) {
            (b'-', Some(b'>')) => (TokenKind::Arrow, 2),
            (b'+', Some(b'+')) => (TokenKind::PlusPlus, 2),
            (b'-', Some(b'-')) => (TokenKind::MinusMinus, 2),
            (b'+', Some(b'=')) => (TokenKind::PlusAssign, 2),
            (b'-', Some(b'=')) => (TokenKind::MinusAssign, 2),
            (b'*', Some(b'=')) => (TokenKind::StarAssign, 2),
            (b'/', Some(b'=')) => (TokenKind::SlashAssign, 2),
            (b'=', Some(b'=')) => (TokenKind::Eq, 2),
            (b'!', Some(b'=')) => (TokenKind::Ne, 2),
            (b'<', Some(b'=')) => (TokenKind::Le, 2),
            (b'>', Some(b'=')) => (TokenKind::Ge, 2),
            (b'<', Some(b'<')) => (TokenKind::Shl, 2),
            (b'>', Some(b'>')) => (TokenKind::Shr, 2),
            (b'&', Some(b'&')) => (TokenKind::AndAnd, 2),
            (b'|', Some(b'|')) => (TokenKind::OrOr, 2),

            (b'(', _) => (TokenKind::LParen, 1),
            (b')', _) => (TokenKind::RParen, 1),
            (b'{', _) => (TokenKind::LBrace, 1),
            (b'}', _) => (TokenKind::RBrace, 1),
            (b'[', _) => (TokenKind::LBracket, 1),
            (b']', _) => (TokenKind::RBracket, 1),
            (b';', _) => (TokenKind::Semi, 1),
            (b',', _) => (TokenKind::Comma, 1),
            (b'.', _) => (TokenKind::Dot, 1),
            (b'?', _) => (TokenKind::Question, 1),
            (b':', _) => (TokenKind::Colon, 1),
            (b'+', _) => (TokenKind::Plus, 1),
            (b'-', _) => (TokenKind::Minus, 1),
            (b'*', _) => (TokenKind::Star, 1),
            (b'/', _) => (TokenKind::Slash, 1),
            (b'%', _) => (TokenKind::Percent, 1),
            (b'&', _) => (TokenKind::Amp, 1),
            (b'|', _) => (TokenKind::Pipe, 1),
            (b'^', _) => (TokenKind::Caret, 1),
            (b'~', _) => (TokenKind::Tilde, 1),
            (b'=', _) => (TokenKind::Assign, 1),
            (b'<', _) => (TokenKind::Lt, 1),
            (b'>', _) => (TokenKind::Gt, 1),
            (b'!', _) => (TokenKind::Bang, 1),
            _ => return Err(format!("Line {}: unexpected character '{}'", line, b as char)),
        };

        tokens.push(Token { kind, line });
        i += len;
    }

    tokens.push(Token { kind: TokenKind::Eof, line });
    Ok(tokens)
}

fn unescape_char(b: u8) -> char {
    match b {
        b'n' => '\n',
        b't' => '\t',
        b'r' => '\r',
        b'0' => '\0',
        b'\\' => '\\',
        b'\'' => '\'',
        b'"' => '"',
        other => other as char,
    }
}
