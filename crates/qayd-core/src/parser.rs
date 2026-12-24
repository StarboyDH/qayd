use crate::ast::{
    AccountDecl, AccountModifier, AccountType, Amount, CloseStmt, CostCenterDecl, IndexDecl,
    IndexRateStmt, Posting, Program, Side, Statement, TxStmt, UnitDecl, UnitKind,
};
use crate::error::QaydError;
use crate::lexer::{Token, TokenKind};
use crate::span::Spanned;

/// Parses a token slice (ending with `TokenKind::Eof`) into a strongly-typed AST.
pub fn parse_tokens(tokens: Vec<Token>) -> Result<Program, Vec<QaydError>> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
    errors: Vec<QaydError>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            cursor: 0,
            errors: Vec::new(),
        }
    }

    fn parse_program(&mut self) -> Result<Program, Vec<QaydError>> {
        let mut statements = Vec::new();
        while !self.is_eof() {
            match self.parse_statement() {
                Ok(stmt) => statements.push(stmt),
                Err(err) => {
                    self.errors.push(err);
                    self.synchronize();
                }
            }
        }
        if self.errors.is_empty() {
            Ok(Program { statements })
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, QaydError> {
        match self.peek_kind() {
            TokenKind::KwUnit => self.parse_unit_decl().map(Statement::UnitDecl),
            TokenKind::KwAccount => self.parse_account_decl().map(Statement::AccountDecl),
            TokenKind::KwCostCenter => self
                .parse_cost_center_decl()
                .map(Statement::CostCenterDecl),
            TokenKind::KwIndex => self.parse_index_decl().map(Statement::IndexDecl),
            TokenKind::KwIndexRate => self.parse_index_rate_stmt().map(Statement::IndexRate),
            TokenKind::KwTx => self.parse_tx_stmt().map(Statement::Transaction),
            TokenKind::KwAdjust => self.parse_tx_stmt().map(Statement::Adjust),
            TokenKind::KwClose => self.parse_close_stmt().map(Statement::Close),
            other => Err(QaydError::ParseError {
                message: format!(
                    "expected statement (`unit`, `account`, `cost_center`, `index`, `index_rate`, `tx`, `adjust`, or `close`), found {}",
                    other.describe()
                ),
                span: self.peek().span,
            }),
        }
    }

    fn parse_unit_decl(&mut self) -> Result<UnitDecl, QaydError> {
        let start = self.advance().span;
        let name = self.parse_unit_id()?;
        self.expect_simple(&TokenKind::Colon, "`:`")?;

        let kind_tok = self.advance();
        let kind = match kind_tok.kind {
            TokenKind::KwCurrency => UnitKind::Currency,
            TokenKind::KwCommodity => UnitKind::Commodity,
            other => {
                return Err(QaydError::ParseError {
                    message: format!(
                        "expected `currency` or `commodity`, found {}",
                        other.describe()
                    ),
                    span: kind_tok.span,
                });
            }
        };

        self.expect_simple(&TokenKind::LParen, "`(`")?;
        let precision = self.parse_integer()?;
        self.expect_simple(&TokenKind::RParen, "`)`")?;
        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;

        Ok(UnitDecl {
            name,
            kind,
            precision,
            span: start.merge(semi.span),
        })
    }

    fn parse_cost_center_decl(&mut self) -> Result<CostCenterDecl, QaydError> {
        let start = self.advance().span;
        let name = self.expect_ident("cost center identifier")?;
        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
        Ok(CostCenterDecl {
            name,
            span: start.merge(semi.span),
        })
    }

    fn parse_index_decl(&mut self) -> Result<IndexDecl, QaydError> {
        let start = self.advance().span;
        let name = self.parse_unit_id()?;
        self.expect_simple(&TokenKind::KwFor, "`for`")?;
        let unit = self.parse_unit_id()?;
        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
        Ok(IndexDecl {
            name,
            unit,
            span: start.merge(semi.span),
        })
    }

    fn parse_index_rate_stmt(&mut self) -> Result<IndexRateStmt, QaydError> {
        let start = self.advance().span;
        let index = self.parse_unit_id()?;
        let date = self.expect_date()?;
        let (raw_rate, rate_span) = self.parse_signed_decimal()?;
        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
        Ok(IndexRateStmt {
            index,
            date,
            raw_rate,
            rate_span,
            span: start.merge(semi.span),
        })
    }

    fn parse_account_decl(&mut self) -> Result<AccountDecl, QaydError> {
        let start = self.advance().span;
        let path = self.parse_account_path()?;
        self.expect_simple(&TokenKind::Colon, "`:`")?;
        let account_type = self.parse_account_type()?;
        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;

        Ok(AccountDecl {
            path,
            account_type,
            span: start.merge(semi.span),
        })
    }

    fn parse_account_type(&mut self) -> Result<AccountType, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::KwStock => {
                self.expect_simple(&TokenKind::LAngle, "`<`")?;
                let unit = self.parse_unit_id()?;
                self.expect_simple(&TokenKind::RAngle, "`>`")?;
                self.expect_simple(&TokenKind::KwNormal, "`normal`")?;
                let normal = self.parse_side()?;
                let modifiers = self.parse_account_modifiers();
                Ok(AccountType::Stock {
                    unit,
                    normal,
                    modifiers,
                })
            }
            TokenKind::KwFlow => {
                self.expect_simple(&TokenKind::LAngle, "`<`")?;
                let unit = self.parse_unit_id()?;
                self.expect_simple(&TokenKind::RAngle, "`>`")?;
                self.expect_simple(&TokenKind::KwNormal, "`normal`")?;
                let normal = self.parse_side()?;
                let modifiers = self.parse_account_modifiers();
                Ok(AccountType::Flow {
                    unit,
                    normal,
                    modifiers,
                })
            }
            TokenKind::KwClearing => Ok(AccountType::Clearing),
            other => Err(QaydError::ParseError {
                message: format!(
                    "expected `Stock`, `Flow`, or `Clearing`, found {}",
                    other.describe()
                ),
                span: tok.span,
            }),
        }
    }

    fn parse_account_modifiers(&mut self) -> Vec<Spanned<AccountModifier>> {
        let mut modifiers = Vec::new();
        loop {
            let modifier = match self.peek_kind() {
                TokenKind::KwNonNegative => AccountModifier::NonNegative,
                TokenKind::KwMonetary => AccountModifier::Monetary,
                TokenKind::KwNonMonetary => AccountModifier::NonMonetary,
                _ => break,
            };
            let tok = self.advance();
            modifiers.push(Spanned::new(modifier, tok.span));
        }
        modifiers
    }

    fn parse_side(&mut self) -> Result<Side, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::KwDebit => Ok(Side::Debit),
            TokenKind::KwCredit => Ok(Side::Credit),
            other => Err(QaydError::ParseError {
                message: format!("expected `debit` or `credit`, found {}", other.describe()),
                span: tok.span,
            }),
        }
    }

    fn parse_tx_stmt(&mut self) -> Result<TxStmt, QaydError> {
        let start = self.advance().span;
        let description = self.expect_string()?;
        self.expect_simple(&TokenKind::KwEffective, "`effective`")?;
        let effective = self.expect_date()?;
        self.expect_simple(&TokenKind::KwRecorded, "`recorded`")?;
        let recorded = self.expect_date()?;
        self.expect_simple(&TokenKind::LBrace, "`{`")?;

        let mut postings = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
            postings.push(self.parse_posting()?);
        }

        let end = self.expect_simple(&TokenKind::RBrace, "`}`")?.span;
        Ok(TxStmt {
            description,
            effective,
            recorded,
            postings,
            span: start.merge(end),
        })
    }

    fn parse_posting(&mut self) -> Result<Posting, QaydError> {
        match self.peek_kind() {
            TokenKind::KwDebit | TokenKind::KwCredit => {
                let side_tok = self.advance();
                let side = if side_tok.kind == TokenKind::KwDebit {
                    Side::Debit
                } else {
                    Side::Credit
                };
                let account = self.parse_account_path()?;
                let amount = self.parse_amount()?;
                let cost_center = if matches!(self.peek_kind(), TokenKind::At) {
                    self.advance();
                    Some(self.expect_ident("cost center identifier")?)
                } else {
                    None
                };
                let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
                Ok(Posting::Direct {
                    side,
                    account,
                    amount,
                    cost_center,
                    span: side_tok.span.merge(semi.span),
                })
            }
            TokenKind::KwExchange => {
                let start = self.advance().span;
                let from = self.parse_amount()?;
                self.expect_simple(&TokenKind::Arrow, "`->`")?;
                let to = self.parse_amount()?;
                self.expect_simple(&TokenKind::KwVia, "`via`")?;
                let via = self.parse_account_path()?;
                let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
                Ok(Posting::Exchange {
                    from,
                    to,
                    via,
                    span: start.merge(semi.span),
                })
            }
            other => Err(QaydError::ParseError {
                message: format!(
                    "expected posting (`debit`, `credit`, or `exchange`), found {}",
                    other.describe()
                ),
                span: self.peek().span,
            }),
        }
    }

    fn parse_close_stmt(&mut self) -> Result<CloseStmt, QaydError> {
        let start = self.advance().span;
        self.expect_simple(&TokenKind::KwPeriod, "`period`")?;
        let effective = self.expect_date()?;
        self.expect_simple(&TokenKind::KwRecorded, "`recorded`")?;
        let recorded = self.expect_date()?;
        self.expect_simple(&TokenKind::KwInto, "`into`")?;

        let mut targets = Vec::new();
        targets.push(self.parse_account_path()?);
        while matches!(self.peek_kind(), TokenKind::Comma) {
            self.advance();
            targets.push(self.parse_account_path()?);
        }

        let semi = self.expect_simple(&TokenKind::Semicolon, "`;`")?;
        Ok(CloseStmt {
            effective,
            recorded,
            targets,
            span: start.merge(semi.span),
        })
    }

    fn parse_signed_decimal(&mut self) -> Result<(String, crate::span::Span), QaydError> {
        let mut raw_value = String::new();
        let value_start = self.peek().span;
        let has_minus = if matches!(self.peek_kind(), TokenKind::Minus) {
            self.advance();
            raw_value.push('-');
            true
        } else {
            false
        };

        let num_tok = self.advance();
        let num_text = match num_tok.kind {
            TokenKind::Number(s) => s,
            other => {
                return Err(QaydError::ParseError {
                    message: format!("expected decimal literal, found {}", other.describe()),
                    span: num_tok.span,
                });
            }
        };
        raw_value.push_str(&num_text);
        let value_span = if has_minus {
            value_start.merge(num_tok.span)
        } else {
            num_tok.span
        };
        Ok((raw_value, value_span))
    }

    fn parse_amount(&mut self) -> Result<Amount, QaydError> {
        let (raw_value, value_span) = self.parse_signed_decimal()?;
        let unit = self.parse_unit_id()?;
        let span = value_span.merge(unit.span);
        Ok(Amount {
            raw_value,
            value_span,
            unit,
            span,
        })
    }

    fn parse_account_path(&mut self) -> Result<Spanned<String>, QaydError> {
        let first = self.expect_ident("account path segment")?;
        let mut path = first.value;
        let mut span = first.span;

        while matches!(self.peek_kind(), TokenKind::Colon)
            && matches!(self.peek_kind_at(1), TokenKind::Ident(_))
        {
            self.advance(); // ':'
            let seg = self.expect_ident("account path segment")?;
            path.push(':');
            path.push_str(&seg.value);
            span = span.merge(seg.span);
        }

        Ok(Spanned::new(path, span))
    }

    fn parse_unit_id(&mut self) -> Result<Spanned<String>, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Ident(name) if is_upper_ident(&name) => Ok(Spanned::new(name, tok.span)),
            TokenKind::Ident(name) => Err(QaydError::ParseError {
                message: format!(
                    "unit identifier `{name}` must be uppercase (e.g., `USD`, `EUR`, `KG`)"
                ),
                span: tok.span,
            }),
            other => Err(QaydError::ParseError {
                message: format!(
                    "expected uppercase unit identifier, found {}",
                    other.describe()
                ),
                span: tok.span,
            }),
        }
    }

    fn parse_integer(&mut self) -> Result<Spanned<i64>, QaydError> {
        let start = self.peek().span;
        let negative = if matches!(self.peek_kind(), TokenKind::Minus) {
            self.advance();
            true
        } else {
            false
        };

        let tok = self.advance();
        match tok.kind {
            TokenKind::Number(text) => {
                let span = if negative {
                    start.merge(tok.span)
                } else {
                    tok.span
                };
                if text.contains('.') {
                    return Err(QaydError::ParseError {
                        message: format!("expected integer precision, found decimal `{text}`"),
                        span,
                    });
                }
                let signed = if negative { format!("-{text}") } else { text };
                let value = signed.parse::<i64>().map_err(|_| QaydError::ParseError {
                    message: format!("integer literal `{signed}` is out of range"),
                    span,
                })?;
                Ok(Spanned::new(value, span))
            }
            other => Err(QaydError::ParseError {
                message: format!("expected integer precision, found {}", other.describe()),
                span: tok.span,
            }),
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<Spanned<String>, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Ident(s) => Ok(Spanned::new(s, tok.span)),
            other => Err(QaydError::ParseError {
                message: format!("expected {what}, found {}", other.describe()),
                span: tok.span,
            }),
        }
    }

    fn expect_string(&mut self) -> Result<Spanned<String>, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::StringLit(s) => Ok(Spanned::new(s, tok.span)),
            other => Err(QaydError::ParseError {
                message: format!("expected string literal, found {}", other.describe()),
                span: tok.span,
            }),
        }
    }

    fn expect_date(&mut self) -> Result<Spanned<String>, QaydError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::DateLit(s) => Ok(Spanned::new(s, tok.span)),
            other => Err(QaydError::ParseError {
                message: format!(
                    "expected date literal (YYYY-MM-DD), found {}",
                    other.describe()
                ),
                span: tok.span,
            }),
        }
    }

    fn expect_simple(&mut self, expected: &TokenKind, label: &str) -> Result<Token, QaydError> {
        let tok = self.peek().clone();
        if &tok.kind == expected {
            Ok(self.advance())
        } else {
            Err(QaydError::ParseError {
                message: format!("expected {label}, found {}", tok.kind.describe()),
                span: tok.span,
            })
        }
    }

    fn synchronize(&mut self) {
        while !self.is_eof() {
            match self.peek_kind() {
                TokenKind::Semicolon | TokenKind::RBrace => {
                    self.advance();
                    return;
                }
                TokenKind::KwUnit
                | TokenKind::KwAccount
                | TokenKind::KwCostCenter
                | TokenKind::KwIndex
                | TokenKind::KwIndexRate
                | TokenKind::KwTx
                | TokenKind::KwAdjust
                | TokenKind::KwClose => return,
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.cursor).unwrap_or_else(|| {
            self.tokens
                .last()
                .expect("token stream always ends with EOF")
        })
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn peek_kind_at(&self, offset: usize) -> &TokenKind {
        self.tokens
            .get(self.cursor + offset)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !self.is_eof() {
            self.cursor += 1;
        }
        tok
    }
}

fn is_upper_ident(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_uppercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
}
