use crate::error::QaydError;
use crate::span::{Position, Span};

/// Token kinds produced by the hand-written Qayd lexer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Lowercase keywords
    KwUnit,
    KwCurrency,
    KwCommodity,
    KwAccount,
    KwNormal,
    KwDebit,
    KwCredit,
    KwTx,
    KwAdjust,
    KwEffective,
    KwRecorded,
    KwExchange,
    KwVia,
    KwClose,
    KwPeriod,
    KwInto,
    KwCostCenter,
    KwIndex,
    KwFor,
    KwIndexRate,
    KwNonNegative,
    KwMonetary,
    KwNonMonetary,

    // Type constructor keywords
    KwStock,
    KwFlow,
    KwClearing,

    // Punctuation and operators
    Colon,
    Semicolon,
    Comma,
    At,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LAngle,
    RAngle,
    Arrow,
    Minus,

    // Literals and identifiers
    DateLit(String),
    Number(String),
    StringLit(String),
    Ident(String),

    Eof,
}

impl TokenKind {
    /// Human-readable description of this token kind for diagnostics.
    pub fn describe(&self) -> String {
        match self {
            Self::KwUnit => "`unit`".to_string(),
            Self::KwCurrency => "`currency`".to_string(),
            Self::KwCommodity => "`commodity`".to_string(),
            Self::KwAccount => "`account`".to_string(),
            Self::KwNormal => "`normal`".to_string(),
            Self::KwDebit => "`debit`".to_string(),
            Self::KwCredit => "`credit`".to_string(),
            Self::KwTx => "`tx`".to_string(),
            Self::KwAdjust => "`adjust`".to_string(),
            Self::KwEffective => "`effective`".to_string(),
            Self::KwRecorded => "`recorded`".to_string(),
            Self::KwExchange => "`exchange`".to_string(),
            Self::KwVia => "`via`".to_string(),
            Self::KwClose => "`close`".to_string(),
            Self::KwPeriod => "`period`".to_string(),
            Self::KwInto => "`into`".to_string(),
            Self::KwCostCenter => "`cost_center`".to_string(),
            Self::KwIndex => "`index`".to_string(),
            Self::KwFor => "`for`".to_string(),
            Self::KwIndexRate => "`index_rate`".to_string(),
            Self::KwNonNegative => "`non_negative`".to_string(),
            Self::KwMonetary => "`monetary`".to_string(),
            Self::KwNonMonetary => "`non_monetary`".to_string(),
            Self::KwStock => "`Stock`".to_string(),
            Self::KwFlow => "`Flow`".to_string(),
            Self::KwClearing => "`Clearing`".to_string(),
            Self::Colon => "`:`".to_string(),
            Self::Semicolon => "`;`".to_string(),
            Self::Comma => "`,`".to_string(),
            Self::At => "`@`".to_string(),
            Self::LParen => "`(`".to_string(),
            Self::RParen => "`)`".to_string(),
            Self::LBrace => "`{`".to_string(),
            Self::RBrace => "`}`".to_string(),
            Self::LAngle => "`<`".to_string(),
            Self::RAngle => "`>`".to_string(),
            Self::Arrow => "`->`".to_string(),
            Self::Minus => "`-`".to_string(),
            Self::DateLit(s) => format!("date `{s}`"),
            Self::Number(s) => format!("number `{s}`"),
            Self::StringLit(s) => format!("string \"{s}\""),
            Self::Ident(s) => format!("identifier `{s}`"),
            Self::Eof => "end of file".to_string(),
        }
    }
}

/// A single token with its exact source span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

/// Tokenizes Qayd source text into a stream of spanned tokens ending with `TokenKind::Eof`.
pub fn tokenize(source: &str) -> Result<Vec<Token>, Vec<QaydError>> {
    let mut lexer = Lexer::new(source);
    lexer.run()
}

struct Lexer<'a> {
    source: &'a str,
    pos: Position,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: Position::start(),
        }
    }

    fn run(&mut self) -> Result<Vec<Token>, Vec<QaydError>> {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        loop {
            self.skip_whitespace_and_comments();
            let Some(ch) = self.peek() else {
                break;
            };

            let start = self.pos;
            match ch {
                ':' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::Colon, Span::new(start, self.pos)));
                }
                ';' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::Semicolon, Span::new(start, self.pos)));
                }
                ',' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::Comma, Span::new(start, self.pos)));
                }
                '@' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::At, Span::new(start, self.pos)));
                }
                '(' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::LParen, Span::new(start, self.pos)));
                }
                ')' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::RParen, Span::new(start, self.pos)));
                }
                '{' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::LBrace, Span::new(start, self.pos)));
                }
                '}' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::RBrace, Span::new(start, self.pos)));
                }
                '<' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::LAngle, Span::new(start, self.pos)));
                }
                '>' => {
                    self.advance();
                    tokens.push(Token::new(TokenKind::RAngle, Span::new(start, self.pos)));
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token::new(TokenKind::Arrow, Span::new(start, self.pos)));
                    } else {
                        tokens.push(Token::new(TokenKind::Minus, Span::new(start, self.pos)));
                    }
                }
                '"' => match self.lex_string() {
                    Ok(tok) => tokens.push(tok),
                    Err(err) => errors.push(err),
                },
                c if c.is_ascii_digit() => {
                    if let Some(date_tok) = self.try_lex_date() {
                        tokens.push(date_tok);
                    } else {
                        match self.lex_number() {
                            Ok(tok) => tokens.push(tok),
                            Err(err) => errors.push(err),
                        }
                    }
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    tokens.push(self.lex_ident_or_keyword());
                }
                other => {
                    self.advance();
                    errors.push(QaydError::LexError {
                        message: format!("unexpected character `{other}`"),
                        span: Span::new(start, self.pos),
                    });
                }
            }
        }

        tokens.push(Token::new(TokenKind::Eof, Span::point(self.pos)));
        if errors.is_empty() {
            Ok(tokens)
        } else {
            Err(errors)
        }
    }

    fn remaining(&self) -> &'a str {
        &self.source[self.pos.offset..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.remaining().chars();
        chars.next()?;
        chars.next()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos.offset += ch.len_utf8();
        if ch == '\n' {
            self.pos.line += 1;
            self.pos.column = 1;
        } else {
            self.pos.column += 1;
        }
        Some(ch)
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(c) if c.is_ascii_whitespace() => {
                    self.advance();
                }
                Some('/') if self.peek_next() == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                _ => break,
            }
        }
    }

    fn try_lex_date(&mut self) -> Option<Token> {
        let bytes = self.remaining().as_bytes();
        if bytes.len() < 10 {
            return None;
        }
        let is_date_shape = bytes[0..4].iter().all(u8::is_ascii_digit)
            && bytes[4] == b'-'
            && bytes[5..7].iter().all(u8::is_ascii_digit)
            && bytes[7] == b'-'
            && bytes[8..10].iter().all(u8::is_ascii_digit);
        if !is_date_shape {
            return None;
        }
        if let Some(&next) = bytes.get(10) {
            if next.is_ascii_digit() || next == b'.' || next == b'-' {
                return None;
            }
        }

        let start = self.pos;
        let mut raw = String::with_capacity(10);
        for _ in 0..10 {
            if let Some(ch) = self.advance() {
                raw.push(ch);
            }
        }
        Some(Token::new(
            TokenKind::DateLit(raw),
            Span::new(start, self.pos),
        ))
    }

    fn lex_number(&mut self) -> Result<Token, QaydError> {
        let start = self.pos;
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                text.push(c);
                self.advance();
            } else {
                break;
            }
        }

        if self.peek() == Some('.') {
            text.push('.');
            self.advance();
            let mut frac_digits = 0usize;
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    text.push(c);
                    self.advance();
                    frac_digits += 1;
                } else {
                    break;
                }
            }
            if frac_digits == 0 {
                return Err(QaydError::LexError {
                    message: format!(
                        "malformed number literal `{text}`: expected at least one digit after `.`"
                    ),
                    span: Span::new(start, self.pos),
                });
            }
        }

        Ok(Token::new(
            TokenKind::Number(text),
            Span::new(start, self.pos),
        ))
    }

    fn lex_string(&mut self) -> Result<Token, QaydError> {
        let start = self.pos;
        self.advance(); // opening '"'
        let mut value = String::new();

        loop {
            match self.peek() {
                None => {
                    return Err(QaydError::LexError {
                        message: "unterminated string literal".to_string(),
                        span: Span::new(start, self.pos),
                    });
                }
                Some('\n') => {
                    return Err(QaydError::LexError {
                        message: "newline inside string literal".to_string(),
                        span: Span::new(start, self.pos),
                    });
                }
                Some('"') => {
                    self.advance();
                    return Ok(Token::new(
                        TokenKind::StringLit(value),
                        Span::new(start, self.pos),
                    ));
                }
                Some('\\') => {
                    let esc_start = self.pos;
                    self.advance();
                    match self.advance() {
                        Some('"') => value.push('"'),
                        Some('\\') => value.push('\\'),
                        Some('n') => value.push('\n'),
                        Some('t') => value.push('\t'),
                        Some('r') => value.push('\r'),
                        Some(other) => {
                            return Err(QaydError::LexError {
                                message: format!("unknown escape sequence `\\{other}`"),
                                span: Span::new(esc_start, self.pos),
                            });
                        }
                        None => {
                            return Err(QaydError::LexError {
                                message: "unterminated escape sequence in string literal"
                                    .to_string(),
                                span: Span::new(start, self.pos),
                            });
                        }
                    }
                }
                Some(ch) => {
                    value.push(ch);
                    self.advance();
                }
            }
        }
    }

    fn lex_ident_or_keyword(&mut self) -> Token {
        let start = self.pos;
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                text.push(c);
                self.advance();
            } else {
                break;
            }
        }

        let kind = match text.as_str() {
            "unit" => TokenKind::KwUnit,
            "currency" => TokenKind::KwCurrency,
            "commodity" => TokenKind::KwCommodity,
            "account" => TokenKind::KwAccount,
            "normal" => TokenKind::KwNormal,
            "debit" => TokenKind::KwDebit,
            "credit" => TokenKind::KwCredit,
            "tx" => TokenKind::KwTx,
            "adjust" => TokenKind::KwAdjust,
            "effective" => TokenKind::KwEffective,
            "recorded" => TokenKind::KwRecorded,
            "exchange" => TokenKind::KwExchange,
            "via" => TokenKind::KwVia,
            "close" => TokenKind::KwClose,
            "period" => TokenKind::KwPeriod,
            "into" => TokenKind::KwInto,
            "cost_center" => TokenKind::KwCostCenter,
            "index" => TokenKind::KwIndex,
            "for" => TokenKind::KwFor,
            "index_rate" => TokenKind::KwIndexRate,
            "non_negative" => TokenKind::KwNonNegative,
            "monetary" => TokenKind::KwMonetary,
            "non_monetary" => TokenKind::KwNonMonetary,
            "Stock" => TokenKind::KwStock,
            "Flow" => TokenKind::KwFlow,
            "Clearing" => TokenKind::KwClearing,
            _ => TokenKind::Ident(text),
        };

        Token::new(kind, Span::new(start, self.pos))
    }
}
