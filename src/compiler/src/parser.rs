//! Recursive-descent parser for the Omni language.
//!
//! Produces an AST (Expr/Stmt) from a token stream. Pratt-style precedence
//! climbing for expressions; recursive descent for statements.

use crate::{Expr, Stmt, Token, TokenWithLoc, Type};

/// Parser over a slice of tokens with a current position.
pub struct Parser {
    tokens: Vec<TokenWithLoc>,
    current: usize,
}

impl Parser {
    pub fn new(tokens_with_loc: Vec<TokenWithLoc>) -> Self {
        Parser {
            tokens: tokens_with_loc,
            current: 0,
        }
    }

    /// Parse a full program: a sequence of statements.
    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while !self.is_at_end() {
            stmts.push(self.declaration()?);
        }
        Ok(stmts)
    }

    fn declaration(&mut self) -> Result<Stmt, String> {
        if self.match_keyword("let") {
            return self.let_declaration();
        }
        if self.match_keyword("fn") {
            return self.fn_declaration();
        }
        if self.match_keyword("mod") {
            return self.mod_declaration();
        }
        if self.match_keyword("use") {
            return self.use_declaration();
        }
        if self.match_keyword("struct") {
            return self.struct_declaration();
        }
        if self.match_keyword("enum") {
            return self.enum_declaration();
        }
        if self.match_keyword("trait") {
            return self.trait_declaration();
        }
        if self.match_keyword("impl") {
            return self.impl_declaration();
        }
        self.statement()
    }

    fn fn_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        self.expect_token(&Token::LeftParen, "'('")?;
        let mut params = Vec::new();
        if !self.match_token(&Token::RightParen) {
            loop {
                params.push(self.expect_identifier()?);
                if self.match_token(&Token::RightParen) {
                    break;
                }
                self.expect_token(&Token::Comma, "','")?;
            }
        }
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let body = self.block_statement()?;
        match body {
            Stmt::Block(stmts) => Ok(Stmt::Fn {
                name,
                params,
                body: stmts,
            }),
            _ => unreachable!("block_statement always returns Stmt::Block"),
        }
    }

    fn let_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        let ty = if self.match_token(&Token::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        let initializer = if self.match_token(&Token::Equal) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume_semicolon()?;
        Ok(Stmt::Let {
            name,
            ty,
            initializer,
        })
    }

    fn mod_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let mut items = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            items.push(self.declaration()?);
        }
        Ok(Stmt::Mod { name, items })
    }

    fn use_declaration(&mut self) -> Result<Stmt, String> {
        let path = self.parse_path()?;
        let alias = if self.match_keyword("as") {
            Some(self.expect_identifier()?)
        } else {
            None
        };
        self.consume_semicolon()?;
        Ok(Stmt::Use { path, alias })
    }

    fn struct_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let mut fields = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            let fname = self.expect_identifier()?;
            self.expect_token(&Token::Colon, "':'")?;
            let fty = self.parse_type()?;
            fields.push((fname, fty));
            let _ = self.match_token(&Token::Comma);
        }
        Ok(Stmt::Struct { name, fields })
    }

    fn enum_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let mut variants = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            let vname = self.expect_identifier()?;
            let payload = if self.match_token(&Token::LeftParen) {
                let ty = self.parse_type()?;
                self.expect_token(&Token::RightParen, "')'")?;
                Some(ty)
            } else {
                None
            };
            variants.push((vname, payload));
            let _ = self.match_token(&Token::Comma);
        }
        Ok(Stmt::Enum { name, variants })
    }

    fn trait_declaration(&mut self) -> Result<Stmt, String> {
        let name = self.expect_identifier()?;
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let mut methods = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            if self.match_keyword("fn") {
                methods.push(self.expect_identifier()?);
                self.expect_token(&Token::LeftParen, "'('")?;
                while !self.match_token(&Token::RightParen) && !self.is_at_end() {
                    self.advance();
                }
                let _ = self.match_token(&Token::Semicolon);
            } else {
                self.advance();
            }
        }
        Ok(Stmt::Trait { name, methods })
    }

    fn impl_declaration(&mut self) -> Result<Stmt, String> {
        let target = self.expect_identifier()?;
        self.expect_token(&Token::LeftBrace, "'{'")?;
        let mut methods = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            methods.push(self.declaration()?);
        }
        Ok(Stmt::Impl { target, methods })
    }

    /// Parse a `::`-separated path: `foo::bar::baz`.
    fn parse_path(&mut self) -> Result<Vec<String>, String> {
        let first = self.expect_identifier()?;
        let mut path = vec![first];
        while self.match_token(&Token::Colon) {
            // Allow both `::` and a single `:` between segments.
            if self.match_token(&Token::Colon) {
                // already consumed the second ':'; continue to segment
            }
            let segment = self.expect_identifier()?;
            path.push(segment);
        }
        Ok(path)
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        if self.match_keyword("if") {
            return self.if_statement();
        }
        if self.match_keyword("while") {
            return self.while_statement();
        }
        if self.match_keyword("for") {
            return self.for_statement();
        }
        if self.match_keyword("break") {
            self.consume_semicolon()?;
            return Ok(Stmt::Break);
        }
        if self.match_keyword("continue") {
            self.consume_semicolon()?;
            return Ok(Stmt::Continue);
        }
        if self.match_keyword("return") {
            return self.return_statement();
        }
        if self.match_token(&Token::LeftBrace) {
            return self.block_statement();
        }
        self.expression_statement()
    }

    fn block_statement(&mut self) -> Result<Stmt, String> {
        let mut stmts = Vec::new();
        while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
            stmts.push(self.declaration()?);
        }
        Ok(Stmt::Block(stmts))
    }

    fn if_statement(&mut self) -> Result<Stmt, String> {
        let condition = self.expression()?;
        let then_branch = self.block_or_single_stmt()?;
        let else_branch = if self.match_keyword("else") {
            Some(self.block_or_single_stmt()?)
        } else {
            None
        };
        Ok(Stmt::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn block_or_single_stmt(&mut self) -> Result<Vec<Stmt>, String> {
        if self.match_token(&Token::LeftBrace) {
            let mut stmts = Vec::new();
            while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
                stmts.push(self.declaration()?);
            }
            Ok(stmts)
        } else {
            Ok(vec![self.statement()?])
        }
    }

    fn while_statement(&mut self) -> Result<Stmt, String> {
        let condition = self.expression()?;
        let body = self.block_or_single_stmt()?;
        Ok(Stmt::While { condition, body })
    }

    fn for_statement(&mut self) -> Result<Stmt, String> {
        let var = self.expect_identifier()?;
        if !self.match_keyword("in") {
            return Err("expected 'in' after loop variable".to_string());
        }
        let start = self.expression()?;
        self.expect_token(&Token::Dot, "'.'")?;
        self.expect_token(&Token::Dot, "'.'")?;
        let end = self.expression()?;
        let body = self.block_or_single_stmt()?;
        Ok(Stmt::For {
            var,
            start,
            end,
            body,
        })
    }

    fn return_statement(&mut self) -> Result<Stmt, String> {
        let value = if self.match_token(&Token::Semicolon) {
            None
        } else {
            let expr = self.expression()?;
            self.consume_semicolon()?;
            Some(expr)
        };
        Ok(Stmt::Return(value))
    }

    fn expression_statement(&mut self) -> Result<Stmt, String> {
        let expr = self.expression()?;
        self.consume_semicolon()?;
        Ok(Stmt::Expr(expr))
    }

    /// Expression parser with Pratt precedence climbing.
    fn expression(&mut self) -> Result<Expr, String> {
        self.logical_or()
    }

    fn logical_or(&mut self) -> Result<Expr, String> {
        let mut left = self.logical_and()?;
        while self.match_any(&[Token::LogicalOr]) {
            let op = self.previous();
            let right = self.logical_and()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn logical_and(&mut self) -> Result<Expr, String> {
        let mut left = self.equality()?;
        while self.match_any(&[Token::LogicalAnd]) {
            let op = self.previous();
            let right = self.equality()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn equality(&mut self) -> Result<Expr, String> {
        let mut left = self.comparison()?;
        while self.match_any(&[Token::EqualEqual, Token::BangEqual]) {
            let op = self.previous();
            let right = self.comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.term()?;
        while self.match_any(&[
            Token::Less,
            Token::LessEqual,
            Token::Greater,
            Token::GreaterEqual,
        ]) {
            let op = self.previous();
            let right = self.term()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Expr, String> {
        let mut left = self.factor()?;
        while self.match_any(&[Token::Plus, Token::Minus]) {
            let op = self.previous();
            let right = self.factor()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn factor(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        while self.match_any(&[Token::Star, Token::Slashes, Token::Percent]) {
            let op = self.previous();
            let right = self.unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.token,
                right: Box::new(right),
                location: op.location,
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.match_any(&[Token::Minus, Token::Bang]) {
            let op = self.previous().token;
            let right = self.unary()?;
            return Ok(Expr::Unary {
                op,
                expr: Box::new(right),
            });
        }
        self.primary()
    }

    /// Call: `callee(args...)`. `primary` returns the callee; this wraps it.
    fn finish_call(&mut self, callee: Expr) -> Result<Expr, String> {
        let mut arguments = Vec::new();
        if !self.match_token(&Token::RightParen) {
            loop {
                arguments.push(self.expression()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect_token(&Token::RightParen, "')'")?;
        }
        Ok(Expr::Call {
            callee: Box::new(callee),
            arguments,
        })
    }

    fn primary(&mut self) -> Result<Expr, String> {
        if self.match_any(&[Token::Number(0.0), Token::Boolean(false)]) {
            // Match sets previous to the matched token; reconstruct literal.
            let tok = self.previous();
            return match tok.token {
                Token::Number(n) => Ok(Expr::Number(n)),
                Token::Boolean(b) => Ok(Expr::Boolean(b)),
                _ => unreachable!(),
            };
        }
        if self.match_token(&Token::String(String::new())) {
            // String literal matched by token variant; extract value.
            let tok = self.previous();
            if let Token::String(s) = tok.token {
                return Ok(Expr::String(s));
            }
            unreachable!();
        }
        if self.match_token(&Token::Char('\0')) {
            let tok = self.previous();
            if let Token::Char(c) = tok.token {
                return Ok(Expr::Char(c));
            }
            unreachable!();
        }
        if self.match_keyword("true") {
            return Ok(Expr::Boolean(true));
        }
        if self.match_keyword("false") {
            return Ok(Expr::Boolean(false));
        }
        if self.match_keyword("nil") {
            return Ok(Expr::Nil);
        }
        if self.match_token(&Token::Identifier(String::new())) {
            let tok = self.previous();
            if let Token::Identifier(name) = tok.token {
                if self.match_keyword("match") {
                    let scrutinee = self.expression()?;
                    self.expect_token(&Token::LeftBrace, "'{'")?;
                    let mut arms = Vec::new();
                    while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
                        let pat = self.expression()?;
                        self.expect_token(&Token::FatArrow, "'=>'")?;
                        let body = self.expression()?;
                        arms.push((pat, body));
                        let _ = self.match_token(&Token::Comma);
                    }
                    return Ok(Expr::Match {
                        scrutinee: Box::new(scrutinee),
                        arms,
                    });
                }
                if self.match_token(&Token::LeftParen) {
                    return self.finish_call(Expr::Variable(name));
                }
                if self.match_token(&Token::LeftBracket) {
                    let index = self.expression()?;
                    self.expect_token(&Token::RightBracket, "']'")?;
                    return Ok(Expr::Index {
                        target: Box::new(Expr::Variable(name)),
                        index: Box::new(index),
                    });
                }
                if self.match_token(&Token::Dot) {
                    let field = self.expect_identifier()?;
                    return Ok(Expr::FieldAccess {
                        target: Box::new(Expr::Variable(name)),
                        field,
                    });
                }
                return Ok(Expr::Variable(name));
            }
            unreachable!();
        }
        if self.match_token(&Token::LeftBracket) {
            let mut elems = Vec::new();
            if !self.match_token(&Token::RightBracket) {
                loop {
                    elems.push(self.expression()?);
                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
                self.expect_token(&Token::RightBracket, "']'")?;
            }
            return Ok(Expr::Array(elems));
        }
        if self.match_keyword("type") {
            if self.match_keyword("match") {
                let scrutinee = self.expression()?;
                self.expect_token(&Token::LeftBrace, "'{'")?;
                let mut arms = Vec::new();
                while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
                    let pat = self.expression()?;
                    self.expect_token(&Token::FatArrow, "'=>'")?;
                    let body = self.expression()?;
                    arms.push((pat, body));
                    let _ = self.match_token(&Token::Comma);
                }
                return Ok(Expr::Match {
                    scrutinee: Box::new(scrutinee),
                    arms,
                });
            }
            if self.match_token(&Token::LeftParen) {
                return self.finish_call(Expr::Variable("type".to_string()));
            }
            return Ok(Expr::Variable("type".to_string()));
        }
        if self.match_keyword("match") {
            let scrutinee = self.expression()?;
            self.expect_token(&Token::LeftBrace, "'{'")?;
            let mut arms = Vec::new();
            while !self.match_token(&Token::RightBrace) && !self.is_at_end() {
                let pat = self.expression()?;
                self.expect_token(&Token::FatArrow, "'=>'")?;
                let body = self.expression()?;
                arms.push((pat, body));
                let _ = self.match_token(&Token::Comma);
            }
            return Ok(Expr::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            });
        }
        if self.match_token(&Token::LeftParen) {
            let expr = self.expression()?;
            self.expect_token(&Token::RightParen, "')'")?;
            return Ok(expr);
        }
        Err(format!(
            "unexpected token {:?} at position {}",
            self.peek(),
            self.current
        ))
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let tok = self
            .peek()
            .ok_or_else(|| "unexpected end of input in type".to_string())?;
        let ty = match &tok.token {
            Token::Keyword(ref s) if s == "i64" => Type::I64,
            Token::Keyword(ref s) if s == "i32" => Type::I32,
            Token::Keyword(ref s) if s == "bool" => Type::Bool,
            Token::Keyword(ref s) if s == "f64" => Type::F64,
            Token::Identifier(ref s) => Type::Named(s.clone(), Vec::new()),
            _ => {
                return Err(format!("unexpected type token {:?}", tok));
            }
        };
        self.advance();
        Ok(ty)
    }

    // ---- helpers ----

    fn match_keyword(&mut self, keyword: &str) -> bool {
        if let Some(TokenWithLoc {
            token: Token::Keyword(ref s),
            ..
        }) = self.peek()
        {
            if s == keyword {
                self.advance();
                return true;
            }
        }
        false
    }

    fn match_token(&mut self, expected: &Token) -> bool {
        match (self.peek(), expected) {
            (Some(a), b) if std::mem::discriminant(&a.token) == std::mem::discriminant(b) => {
                self.advance();
                true
            }
            _ => false,
        }
    }

    fn match_any(&mut self, kinds: &[Token]) -> bool {
        for kind in kinds {
            if std::mem::discriminant(&self.peek().map(|t| t.token.clone()).unwrap_or(Token::EOF))
                == std::mem::discriminant(kind)
            {
                self.advance();
                return true;
            }
        }
        false
    }

    fn expect_identifier(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(TokenWithLoc {
                token: Token::Identifier(ref name),
                ..
            }) => {
                let name = name.clone();
                self.advance();
                Ok(name)
            }
            other => Err(format!(
                "expected identifier, got {:?}",
                other.map(|t| &t.token)
            )),
        }
    }

    fn expect_token(&mut self, expected: &Token, what: &str) -> Result<(), String> {
        if self.match_token(expected) {
            Ok(())
        } else {
            Err(format!("expected {}, got {:?}", what, self.peek()))
        }
    }

    fn consume_semicolon(&mut self) -> Result<(), String> {
        self.expect_token(&Token::Semicolon, "';'")
    }

    fn peek(&self) -> Option<&TokenWithLoc> {
        self.tokens.get(self.current)
    }

    fn previous(&self) -> TokenWithLoc {
        self.tokens[self.current.saturating_sub(1)].clone()
    }

    fn advance(&mut self) {
        if !self.is_at_end() {
            self.current += 1;
        }
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek().map(|t| &t.token), Some(Token::EOF))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(t: Token) -> TokenWithLoc {
        TokenWithLoc {
            token: t,
            location: crate::Location {
                start: 0,
                end: 0,
                line: 0,
                column: 0,
            },
        }
    }

    #[test]
    fn test_parse_simple_expression() {
        let tokens = vec![
            tok(Token::Number(1.0)),
            tok(Token::Plus),
            tok(Token::Number(2.0)),
            tok(Token::Semicolon),
            tok(Token::EOF),
        ];
        let mut p = Parser::new(tokens);
        let stmts = p.parse_program().unwrap();
        assert_eq!(stmts.len(), 1);
        assert!(matches!(stmts[0], Stmt::Expr(_)));
    }

    #[test]
    fn test_parse_let() {
        let tokens = vec![
            tok(Token::Keyword("let".to_string())),
            tok(Token::Identifier("x".to_string())),
            tok(Token::Equal),
            tok(Token::Number(42.0)),
            tok(Token::Semicolon),
            tok(Token::EOF),
        ];
        let mut p = Parser::new(tokens);
        let stmts = p.parse_program().unwrap();
        assert_eq!(stmts.len(), 1);
        assert!(matches!(stmts[0], Stmt::Let { .. }));
    }
}
