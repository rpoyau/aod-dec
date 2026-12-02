//! Indentation-aware lexer strictly for the Stage-0 bootstrap subset (`self_host/aodc_self.dec`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokKind {
    Eof,
    Newline,
    Indent,
    Dedent,
    Ident(String),
    Int(i128),
    Addr8(i64, u32),
    Bytes(Vec<u8>),
    Bool(bool),
    // Keywords
    Use,
    Const,
    Struct,
    Dec,
    Let,
    Assert,
    And,
    Or,
    Not,
    // Delimiters & operators
    LParen,
    RParen,
    LBracket,
    RBracket,
    Colon,
    ColonColon,
    Comma,
    Dot,
    Arrow,
    Assign,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    FloorDiv,
    Mod,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokKind,
    pub line: usize,
}

pub fn lex(src: &[u8]) -> Result<Vec<Token>, String> {
    let mut toks = Vec::with_capacity(src.len() / 4);
    let mut indents: Vec<usize> = vec![0];
    let mut paren_depth: usize = 0;
    let mut at_bol = true;
    let mut line: usize = 1;
    let mut i: usize = 0;
    let n = src.len();

    while i < n {
        if at_bol {
            let mut col: usize = 0;
            let mut j = i;
            while j < n && (src[j] == b' ' || src[j] == b'\t') {
                col += if src[j] == b'\t' { 4 } else { 1 };
                j += 1;
            }
            if j >= n {
                break;
            }
            if src[j] == b'\r' {
                i = j + 1;
                continue;
            }
            if src[j] == b'\n' {
                i = j + 1;
                line += 1;
                continue;
            }
            if src[j] == b'#' {
                while j < n && src[j] != b'\n' {
                    j += 1;
                }
                if j < n {
                    j += 1;
                    line += 1;
                }
                i = j;
                continue;
            }
            i = j;
            at_bol = false;
            if paren_depth == 0 {
                let top = *indents.last().unwrap_or(&0);
                if col > top {
                    indents.push(col);
                    toks.push(Token {
                        kind: TokKind::Indent,
                        line,
                    });
                } else {
                    while let Some(&t) = indents.last() {
                        if col < t {
                            indents.pop();
                            toks.push(Token {
                                kind: TokKind::Dedent,
                                line,
                            });
                        } else {
                            break;
                        }
                    }
                    if *indents.last().unwrap_or(&0) != col {
                        return Err(format!("line {line}: inconsistent dedent to column {col}"));
                    }
                }
            }
        }

        let b = src[i];
        if b == b' ' || b == b'\t' || b == b'\r' {
            i += 1;
            continue;
        }
        if b == b'#' {
            while i < n && src[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'\n' {
            if paren_depth == 0 {
                if !matches!(
                    toks.last().map(|t| &t.kind),
                    None | Some(TokKind::Newline | TokKind::Indent | TokKind::Dedent)
                ) {
                    toks.push(Token {
                        kind: TokKind::Newline,
                        line,
                    });
                }
                at_bol = true;
            }
            line += 1;
            i += 1;
            continue;
        }

        // Byte string literal b"..."
        if b == b'b' && i + 1 < n && src[i + 1] == b'"' {
            i += 2;
            let mut out = Vec::new();
            let mut closed = false;
            while i < n {
                let ch = src[i];
                if ch == b'"' {
                    i += 1;
                    closed = true;
                    break;
                }
                if ch == b'\\' {
                    i += 1;
                    if i >= n {
                        return Err(format!("line {line}: unterminated escape in byte literal"));
                    }
                    let esc = src[i];
                    i += 1;
                    match esc {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'\\' => out.push(b'\\'),
                        b'"' => out.push(b'"'),
                        b'0' => out.push(0),
                        b'x' => {
                            if i + 2 > n {
                                return Err(format!("line {line}: short \\x escape"));
                            }
                            let hi = hex_val(src[i])
                                .ok_or_else(|| format!("line {line}: bad hex escape"))?;
                            let lo = hex_val(src[i + 1])
                                .ok_or_else(|| format!("line {line}: bad hex escape"))?;
                            out.push((hi << 4) | lo);
                            i += 2;
                        }
                        other => {
                            return Err(format!("line {line}: unsupported escape \\{}", other as char));
                        }
                    }
                } else {
                    if ch == b'\n' {
                        line += 1;
                    }
                    out.push(ch);
                    i += 1;
                }
            }
            if !closed {
                return Err(format!("line {line}: unterminated byte literal"));
            }
            toks.push(Token {
                kind: TokKind::Bytes(out),
                line,
            });
            continue;
        }

        // Numbers: 0x... hex, [0-7]+_8 octal addr8, or decimal integer
        if b.is_ascii_digit() {
            if b == b'0' && i + 1 < n && (src[i + 1] == b'x' || src[i + 1] == b'X') {
                i += 2;
                let start = i;
                let mut val: i128 = 0;
                while i < n && (src[i].is_ascii_hexdigit() || src[i] == b'_') {
                    if src[i] != b'_' {
                        let d = hex_val(src[i]).unwrap() as i128;
                        val = val
                            .checked_mul(16)
                            .and_then(|v| v.checked_add(d))
                            .ok_or_else(|| format!("line {line}: hex literal overflow"))?;
                    }
                    i += 1;
                }
                if i == start {
                    return Err(format!("line {line}: empty hex literal"));
                }
                toks.push(Token {
                    kind: TokKind::Int(val),
                    line,
                });
                continue;
            }

            let start = i;
            while i < n && (src[i].is_ascii_digit() || src[i] == b'_') {
                i += 1;
            }
            let raw = &src[start..i];
            if raw.ends_with(b"_8") {
                let digits = &raw[..raw.len() - 2];
                if digits.is_empty() {
                    return Err(format!("line {line}: empty octal literal"));
                }
                let mut val: i64 = 0;
                let mut width: u32 = 0;
                for &d in digits {
                    if d == b'_' {
                        continue;
                    }
                    if !(b'0'..=b'7').contains(&d) {
                        return Err(format!("line {line}: invalid octal digit in addr8 literal"));
                    }
                    val = val
                        .checked_mul(8)
                        .and_then(|v| v.checked_add((d - b'0') as i64))
                        .ok_or_else(|| format!("line {line}: addr8 overflow"))?;
                    width += 1;
                }
                toks.push(Token {
                    kind: TokKind::Addr8(val, width),
                    line,
                });
                continue;
            }
            let mut val: i128 = 0;
            for &d in raw {
                if d == b'_' {
                    continue;
                }
                val = val
                    .checked_mul(10)
                    .and_then(|v| v.checked_add((d - b'0') as i128))
                    .ok_or_else(|| format!("line {line}: integer literal overflow"))?;
            }
            toks.push(Token {
                kind: TokKind::Int(val),
                line,
            });
            continue;
        }

        // Identifiers & keywords
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < n && (src[i].is_ascii_alphanumeric() || src[i] == b'_') {
                i += 1;
            }
            let s = std::str::from_utf8(&src[start..i])
                .map_err(|_| format!("line {line}: invalid utf-8 identifier"))?;
            let kind = match s {
                "use" => TokKind::Use,
                "const" => TokKind::Const,
                "struct" => TokKind::Struct,
                "dec" => TokKind::Dec,
                "let" => TokKind::Let,
                "assert" => TokKind::Assert,
                "true" => TokKind::Bool(true),
                "false" => TokKind::Bool(false),
                "and" => TokKind::And,
                "or" => TokKind::Or,
                "not" => TokKind::Not,
                _ => TokKind::Ident(s.to_string()),
            };
            toks.push(Token { kind, line });
            continue;
        }

        // Two-char operators
        let next = if i + 1 < n { Some(src[i + 1]) } else { None };
        let two = match (b, next) {
            (b':', Some(b':')) => Some(TokKind::ColonColon),
            (b'-', Some(b'>')) => Some(TokKind::Arrow),
            (b'=', Some(b'=')) => Some(TokKind::Eq),
            (b'!', Some(b'=')) => Some(TokKind::Ne),
            (b'<', Some(b'=')) => Some(TokKind::Le),
            (b'>', Some(b'=')) => Some(TokKind::Ge),
            (b'/', Some(b'/')) => Some(TokKind::FloorDiv),
            _ => None,
        };
        if let Some(kind) = two {
            toks.push(Token { kind, line });
            i += 2;
            continue;
        }

        // Single-char operators & delimiters
        let one = match b {
            b'(' => {
                paren_depth += 1;
                TokKind::LParen
            }
            b')' => {
                paren_depth = paren_depth
                    .checked_sub(1)
                    .ok_or_else(|| format!("line {line}: unmatched ')'"))?;
                TokKind::RParen
            }
            b'[' => {
                paren_depth += 1;
                TokKind::LBracket
            }
            b']' => {
                paren_depth = paren_depth
                    .checked_sub(1)
                    .ok_or_else(|| format!("line {line}: unmatched ']'"))?;
                TokKind::RBracket
            }
            b':' => TokKind::Colon,
            b',' => TokKind::Comma,
            b'.' => TokKind::Dot,
            b'=' => TokKind::Assign,
            b'<' => TokKind::Lt,
            b'>' => TokKind::Gt,
            b'+' => TokKind::Plus,
            b'-' => TokKind::Minus,
            b'*' => TokKind::Star,
            b'%' => TokKind::Mod,
            other => {
                return Err(format!(
                    "line {line}: unexpected byte 0x{other:02x} ('{}')",
                    other as char
                ));
            }
        };
        toks.push(Token { kind: one, line });
        i += 1;
    }

    if paren_depth != 0 {
        return Err("unclosed '(' or '[' at EOF".to_string());
    }
    if !matches!(
        toks.last().map(|t| &t.kind),
        None | Some(TokKind::Newline | TokKind::Indent | TokKind::Dedent)
    ) {
        toks.push(Token {
            kind: TokKind::Newline,
            line,
        });
    }
    while indents.len() > 1 {
        indents.pop();
        toks.push(Token {
            kind: TokKind::Dedent,
            line,
        });
    }
    toks.push(Token {
        kind: TokKind::Eof,
        line,
    });
    Ok(toks)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
