//! Omni Compiler Framework
//!
//! A correctness-focused compiler for the Omni programming language.
//! This is the Stage A native code compiler implementation.

pub mod codegen;
pub mod dwarf;
pub mod ir;
pub mod lir;
pub mod mir;
pub mod package;
pub mod parser;
pub mod profiling;

use std::collections::HashMap;

use target_lexicon::Triple;

/// Error type for the compiler-as-library API.
#[derive(Debug, Clone, PartialEq)]
pub struct CompilerError {
    pub message: String,
}

/// Result type for the compiler-as-library API.
pub type CompilerResult<T> = Result<T, CompilerError>;

impl From<codegen::CodegenError> for CompilerError {
    fn from(e: codegen::CodegenError) -> Self {
        CompilerError {
            message: format!("codegen: {}", e.message),
        }
    }
}

/// Compile an Omni source string to object file bytes using the full
/// pipeline (lex → parse → type check → MIR → optimize → codegen → emit).
///
/// `target` selects the target triple; `None` compiles for the host.
/// `export_main` controls whether `omni_main` is emitted as an exported
/// module symbol (true for the main program, false for library/dependency
/// objects linked together).
/// Format Omni source code canonically (Stage B `omni-fmt`).
///
/// Parses into an AST when valid and formats statements canonically; falls back
/// to brace-depth indentation on syntax errors.
pub fn format_source(source: &str) -> String {
    let tokens = Lexer::new(source.to_string()).lex();
    if let Ok(stmts) = parser::Parser::new(tokens).parse_program() {
        if !stmts.is_empty() && !source.trim().is_empty() {
            let mut out = Vec::new();
            for s in &stmts {
                out.push(format_stmt(s, 0));
            }
            let mut res = out.join("\n");
            if source.ends_with('\n') {
                res.push('\n');
            }
            return res;
        }
    }
    let mut out = Vec::new();
    let mut indent: usize = 0;
    for raw_line in source.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            out.push(String::new());
            continue;
        }
        if trimmed.starts_with('}') {
            indent = indent.saturating_sub(1);
        }
        let mut line = "    ".repeat(indent);
        // Normalize space before `{` when not inside a string/comment
        if !trimmed.starts_with("//")
            && trimmed.ends_with('{')
            && !trimmed.ends_with(" {")
            && trimmed.len() > 1
        {
            let without_brace = trimmed[..trimmed.len() - 1].trim_end();
            line.push_str(without_brace);
            line.push_str(" {");
        } else {
            line.push_str(trimmed);
        }
        out.push(line);
        let opens = trimmed.chars().filter(|&c| c == '{').count();
        let closes = trimmed.chars().filter(|&c| c == '}').count();
        let net_close = if trimmed.starts_with('}') { 1 } else { 0 };
        indent = indent
            .saturating_add(opens)
            .saturating_sub(closes - net_close);
    }
    let mut result = out.join("\n");
    if !result.is_empty() && source.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn format_stmt(stmt: &Stmt, indent: usize) -> String {
    let pad = "    ".repeat(indent);
    match stmt {
        Stmt::Let {
            name,
            ty: _,
            initializer,
        } => match initializer {
            Some(e) => format!("{pad}let {name} = {};", format_expr(e)),
            None => format!("{pad}let {name};"),
        },
        Stmt::Expr(e) => format!("{pad}{};", format_expr(e)),
        Stmt::Return(Some(e)) => format!("{pad}return {};", format_expr(e)),
        Stmt::Return(None) => format!("{pad}return;"),
        Stmt::Break => format!("{pad}break;"),
        Stmt::Continue => format!("{pad}continue;"),
        Stmt::Fn { name, params, body } => {
            let inner: Vec<String> = body.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!(
                "{pad}fn {name}({}) {{\n{}\n{pad}}}",
                params.join(", "),
                inner.join("\n")
            )
        }
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let then_s: Vec<String> = then_branch
                .iter()
                .map(|s| format_stmt(s, indent + 1))
                .collect();
            let mut out = format!(
                "{pad}if {} {{\n{}\n{pad}}}",
                format_expr(condition),
                then_s.join("\n")
            );
            if let Some(eb) = else_branch {
                let else_s: Vec<String> = eb.iter().map(|s| format_stmt(s, indent + 1)).collect();
                out.push_str(&format!(" else {{\n{}\n{pad}}}", else_s.join("\n")));
            }
            out
        }
        Stmt::While { condition, body } => {
            let inner: Vec<String> = body.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!(
                "{pad}while {} {{\n{}\n{pad}}}",
                format_expr(condition),
                inner.join("\n")
            )
        }
        Stmt::For {
            var,
            start,
            end,
            body,
        } => {
            let inner: Vec<String> = body.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!(
                "{pad}for {var} in {}..{} {{\n{}\n{pad}}}",
                format_expr(start),
                format_expr(end),
                inner.join("\n")
            )
        }
        Stmt::Block(stmts) => {
            let inner: Vec<String> = stmts.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!("{pad}{{\n{}\n{pad}}}", inner.join("\n"))
        }
        Stmt::Mod { name, items } => {
            let inner: Vec<String> = items.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!("{pad}mod {name} {{\n{}\n{pad}}}", inner.join("\n"))
        }
        Stmt::Use { path, alias } => match alias {
            Some(a) => format!("{pad}use {} as {a};", path.join("::")),
            None => format!("{pad}use {};", path.join("::")),
        },
        Stmt::Struct { name, fields } => {
            let fs: Vec<String> = fields
                .iter()
                .map(|(f, t)| format!("{pad}    {f}: {t:?},"))
                .collect();
            format!("{pad}struct {name} {{\n{}\n{pad}}}", fs.join("\n"))
        }
        Stmt::Enum { name, variants } => {
            let vs: Vec<String> = variants
                .iter()
                .map(|(v, p)| match p {
                    Some(t) => format!("{pad}    {v}({t:?}),"),
                    None => format!("{pad}    {v},"),
                })
                .collect();
            format!("{pad}enum {name} {{\n{}\n{pad}}}", vs.join("\n"))
        }
        Stmt::Trait { name, methods } => {
            let ms: Vec<String> = methods
                .iter()
                .map(|m| format!("{pad}    fn {m}();"))
                .collect();
            format!("{pad}trait {name} {{\n{}\n{pad}}}", ms.join("\n"))
        }
        Stmt::Impl { target, methods } => {
            let ms: Vec<String> = methods.iter().map(|s| format_stmt(s, indent + 1)).collect();
            format!("{pad}impl {target} {{\n{}\n{pad}}}", ms.join("\n"))
        }
    }
}

fn format_expr(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => {
            if n.fract() == 0.0 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Expr::Boolean(b) => format!("{b}"),
        Expr::String(s) => format!("\"{s}\""),
        Expr::Char(c) => format!("'{c}'"),
        Expr::Nil => "nil".to_string(),
        Expr::Variable(v) => v.clone(),
        Expr::Binary {
            left, op, right, ..
        } => {
            let op_s = match op {
                Token::Plus => "+",
                Token::Minus => "-",
                Token::Star => "*",
                Token::Slashes => "/",
                Token::Percent => "%",
                Token::EqualEqual => "==",
                Token::BangEqual => "!=",
                Token::LogicalAnd => "&&",
                Token::LogicalOr => "||",
                Token::Less => "<",
                Token::LessEqual => "<=",
                Token::Greater => ">",
                Token::GreaterEqual => ">=",
                _ => "?",
            };
            format!("{} {op_s} {}", format_expr(left), format_expr(right))
        }
        Expr::Call { callee, arguments } => {
            let args: Vec<String> = arguments.iter().map(format_expr).collect();
            format!("{}({})", format_expr(callee), args.join(", "))
        }
        Expr::Unary { op, expr } => {
            let op_s = match op {
                Token::Minus => "-",
                Token::Bang => "!",
                _ => "?",
            };
            format!("{op_s}{}", format_expr(expr))
        }
        Expr::Array(elems) => {
            let items: Vec<String> = elems.iter().map(format_expr).collect();
            format!("[{}]", items.join(", "))
        }
        Expr::Index { target, index } => {
            format!("{}[{}]", format_expr(target), format_expr(index))
        }
        Expr::FieldAccess { target, field } => {
            format!("{}.{field}", format_expr(target))
        }
        Expr::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let mut out = format!(
                "if {} {{ {} }}",
                format_expr(condition),
                format_expr(then_branch)
            );
            if let Some(eb) = else_branch {
                out.push_str(&format!(" else {{ {} }}", format_expr(eb)));
            }
            out
        }
        Expr::Loop { body } => format!("loop {{ {} }}", format_expr(body)),
        Expr::Block(stmts) => {
            let inner: Vec<String> = stmts.iter().map(|s| format_stmt(s, 0)).collect();
            format!("{{ {} }}", inner.join(" "))
        }
        Expr::Match { scrutinee, arms } => {
            let arm_strs: Vec<String> = arms
                .iter()
                .map(|(pat, body)| format!("{} => {}", format_expr(pat), format_expr(body)))
                .collect();
            format!(
                "match {} {{ {} }}",
                format_expr(scrutinee),
                arm_strs.join(", ")
            )
        }
    }
}

/// Lint Omni source code for common issues (Stage B `omni-lint` foundation).
pub fn lint_source(source: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    let tokens = Lexer::new(source.to_string()).lex();
    let mut parser = parser::Parser::new(tokens);
    match parser.parse_program() {
        Ok(stmts) => {
            let mut tc = TypeChecker::new();
            for s in &stmts {
                tc.check_statement(s);
            }
            for err in tc.errors() {
                warnings.push(format!("type: {}", err.message));
            }
            for window in stmts.windows(2) {
                if matches!(window[0], Stmt::Return(_) | Stmt::Break | Stmt::Continue) {
                    warnings.push(
                        "lint: unreachable statement after return/break/continue".to_string(),
                    );
                }
            }
            let mut declared: Vec<String> = Vec::new();
            for s in &stmts {
                if let Stmt::Let { name, .. } = s {
                    if !name.starts_with('_') {
                        declared.push(name.clone());
                    }
                }
            }
            for name in declared {
                let used = stmts.iter().any(|s| stmt_uses_var(s, &name));
                if !used {
                    warnings.push(format!("lint: unused variable `{name}`"));
                }
            }
        }
        Err(e) => warnings.push(format!("parse: {e}")),
    }
    warnings
}

fn stmt_uses_var(stmt: &Stmt, target: &str) -> bool {
    match stmt {
        Stmt::Let { initializer, .. } => initializer
            .as_ref()
            .is_some_and(|e| expr_uses_var(e, target)),
        Stmt::Expr(e) => expr_uses_var(e, target),
        Stmt::Return(Some(e)) => expr_uses_var(e, target),
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Use { .. } => false,
        Stmt::Block(ss) | Stmt::Mod { items: ss, .. } => {
            ss.iter().any(|s| stmt_uses_var(s, target))
        }
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            expr_uses_var(condition, target)
                || then_branch.iter().any(|s| stmt_uses_var(s, target))
                || else_branch
                    .as_ref()
                    .is_some_and(|eb| eb.iter().any(|s| stmt_uses_var(s, target)))
        }
        Stmt::While { condition, body } => {
            expr_uses_var(condition, target) || body.iter().any(|s| stmt_uses_var(s, target))
        }
        Stmt::For {
            start, end, body, ..
        } => {
            expr_uses_var(start, target)
                || expr_uses_var(end, target)
                || body.iter().any(|s| stmt_uses_var(s, target))
        }
        Stmt::Fn { body, .. } | Stmt::Impl { methods: body, .. } => {
            body.iter().any(|s| stmt_uses_var(s, target))
        }
        Stmt::Struct { .. } | Stmt::Enum { .. } | Stmt::Trait { .. } => false,
    }
}

fn expr_uses_var(expr: &Expr, target: &str) -> bool {
    match expr {
        Expr::Variable(v) => v == target,
        Expr::Unary { expr, .. } => expr_uses_var(expr, target),
        Expr::Binary { left, right, .. } => {
            expr_uses_var(left, target) || expr_uses_var(right, target)
        }
        Expr::If {
            condition,
            then_branch,
            else_branch,
        } => {
            expr_uses_var(condition, target)
                || expr_uses_var(then_branch, target)
                || else_branch
                    .as_ref()
                    .is_some_and(|e| expr_uses_var(e, target))
        }
        Expr::Loop { body } => expr_uses_var(body, target),
        Expr::Block(ss) => ss.iter().any(|s| stmt_uses_var(s, target)),
        Expr::Call { callee, arguments } => {
            expr_uses_var(callee, target) || arguments.iter().any(|a| expr_uses_var(a, target))
        }
        Expr::Array(elems) => elems.iter().any(|e| expr_uses_var(e, target)),
        Expr::Index { target: t, index } => {
            expr_uses_var(t, target) || expr_uses_var(index, target)
        }
        Expr::FieldAccess { target: t, .. } => expr_uses_var(t, target),
        Expr::Match { scrutinee, arms } => {
            expr_uses_var(scrutinee, target)
                || arms
                    .iter()
                    .any(|(p, b)| expr_uses_var(p, target) || expr_uses_var(b, target))
        }
        Expr::Number(_) | Expr::Boolean(_) | Expr::String(_) | Expr::Char(_) | Expr::Nil => false,
    }
}
pub fn compile(source: &str, target: Option<Triple>, export_main: bool) -> CompilerResult<Vec<u8>> {
    compile_with_options(source, target, export_main, false)
}

/// Compile an Omni source string to object file bytes with optional MIR
/// profiling instrumentation.
pub fn compile_with_options(
    source: &str,
    target: Option<Triple>,
    export_main: bool,
    profile: bool,
) -> CompilerResult<Vec<u8>> {
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.lex();

    let mut parser = parser::Parser::new(tokens);
    let stmts = parser.parse_program().map_err(|e| CompilerError {
        message: format!("parse: {e}"),
    })?;

    let mut tc = TypeChecker::new();
    for stmt in &stmts {
        tc.check_statement(stmt);
    }
    if tc.has_errors() {
        return Err(CompilerError {
            message: format!("type errors: {:?}", tc.errors()),
        });
    }

    let builder = mir::MirBuilder::new();
    let mut module = builder.build(&stmts).map_err(|e| CompilerError {
        message: format!("MIR lowering: {e}"),
    })?;

    mir::verify(&module).map_err(|e| CompilerError {
        message: format!("MIR verify (pre-opt): {e}"),
    })?;

    mir::optimize(&mut module).map_err(|e| CompilerError {
        message: format!("optimize: {e}"),
    })?;

    mir::verify(&module).map_err(|e| CompilerError {
        message: format!("MIR verify (post-opt): {e}"),
    })?;
    if profile {
        profiling::instrument(&mut module);
    }

    let cg = match target {
        Some(triple) => codegen::Codegen::new_for_target(triple),
        None => codegen::Codegen::new(),
    }?;
    let product = cg.compile_module(&module, export_main)?;
    product.emit().map_err(|e| CompilerError {
        message: format!("object emission: {e}"),
    })
}

/// Language tokens
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// Literals
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),

    /// Identifiers and keywords
    Identifier(String),
    Keyword(String),

    /// Operators
    Plus,
    Minus,
    Star,
    Slashes,
    Percent,
    Equal,
    Bang,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    EqualEqual,
    BangEqual,
    LogicalAnd,
    LogicalOr,
    Ampersand,
    Pipe,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,

    /// Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Semicolon,
    Colon,
    Dot,

    /// Arrow operators
    Arrow,
    FatArrow,

    /// Special
    Question,
    EOF,
}

/// Source location information
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

/// Lexer results
#[derive(Debug, Clone)]
pub struct TokenWithLoc {
    pub token: Token,
    pub location: Location,
}

/// Lexer implementation
pub struct Lexer {
    source: Vec<char>,
    current: usize,
    start: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        Lexer {
            source: source.chars().collect(),
            current: 0,
            start: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn lex(&mut self) -> Vec<TokenWithLoc> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            self.start = self.current;
            if let Some(token) = self.scan_token() {
                tokens.push(token);
            }
        }

        tokens.push(TokenWithLoc {
            token: Token::EOF,
            location: self.location(),
        });

        tokens
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn advance(&mut self) -> char {
        let c = self.source[self.current];
        self.current += 1;
        self.column += 1;
        c
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    fn location(&self) -> Location {
        // Use saturating_sub so a trailing newline (which resets column to 0)
        // doesn't underflow when computing the EOF token's column.
        Location {
            start: self.start,
            end: self.current,
            line: self.line,
            column: self.column.saturating_sub(self.current - self.start),
        }
    }

    fn scan_token(&mut self) -> Option<TokenWithLoc> {
        let c = self.advance();
        let loc = self.location();

        match c {
            // Single character tokens
            '(' => Some(TokenWithLoc {
                token: Token::LeftParen,
                location: loc,
            }),
            ')' => Some(TokenWithLoc {
                token: Token::RightParen,
                location: loc,
            }),
            '{' => Some(TokenWithLoc {
                token: Token::LeftBrace,
                location: loc,
            }),
            '}' => Some(TokenWithLoc {
                token: Token::RightBrace,
                location: loc,
            }),
            '[' => Some(TokenWithLoc {
                token: Token::LeftBracket,
                location: loc,
            }),
            ']' => Some(TokenWithLoc {
                token: Token::RightBracket,
                location: loc,
            }),
            ',' => Some(TokenWithLoc {
                token: Token::Comma,
                location: loc,
            }),
            '.' => Some(TokenWithLoc {
                token: Token::Dot,
                location: loc,
            }),
            ';' => Some(TokenWithLoc {
                token: Token::Semicolon,
                location: loc,
            }),
            ':' => Some(TokenWithLoc {
                token: Token::Colon,
                location: loc,
            }),

            // Operators
            '+' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::PlusEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Plus,
                        location: loc,
                    })
                }
            }
            '-' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::MinusEqual,
                        location: loc,
                    })
                } else if self.peek() == '>' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::Arrow,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Minus,
                        location: loc,
                    })
                }
            }
            '*' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::StarEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Star,
                        location: loc,
                    })
                }
            }
            '/' => {
                if self.peek() == '/' {
                    while !self.is_at_end() && self.peek() != '\n' {
                        self.advance();
                    }
                    None
                } else {
                    Some(TokenWithLoc {
                        token: Token::Slashes,
                        location: loc,
                    })
                }
            }
            '%' => Some(TokenWithLoc {
                token: Token::Percent,
                location: loc,
            }),

            // Comparators
            '<' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::LessEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Less,
                        location: loc,
                    })
                }
            }
            '>' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::GreaterEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Greater,
                        location: loc,
                    })
                }
            }
            '=' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::EqualEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Equal,
                        location: loc,
                    })
                }
            }
            '!' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::BangEqual,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Bang,
                        location: loc,
                    })
                }
            }
            '&' => {
                if self.peek() == '&' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::LogicalAnd,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Ampersand,
                        location: loc,
                    })
                }
            }
            '|' => {
                if self.peek() == '|' {
                    self.advance();
                    Some(TokenWithLoc {
                        token: Token::LogicalOr,
                        location: loc,
                    })
                } else {
                    Some(TokenWithLoc {
                        token: Token::Pipe,
                        location: loc,
                    })
                }
            }

            // Whitespace and newlines
            ' ' | '\t' | '\r' => None,
            '\n' => {
                self.line += 1;
                self.column = 0;
                None
            }

            // Numbers
            c if c.is_ascii_digit() => {
                let num = self.read_number();
                Some(TokenWithLoc {
                    token: Token::Number(num),
                    location: loc,
                })
            }

            // Strings
            '"' => {
                let s = self.read_string();
                Some(TokenWithLoc {
                    token: Token::String(s),
                    location: loc,
                })
            }

            // Characters
            '\'' => {
                let ch = self.read_char();
                Some(TokenWithLoc {
                    token: Token::Char(ch),
                    location: loc,
                })
            }

            // Identifiers and keywords
            c if c.is_alphabetic() || c == '_' => {
                let ident = self.read_identifier();
                Some(TokenWithLoc {
                    token: Self::keyword_or_identifier(&ident),
                    location: loc,
                })
            }

            _ => None,
        }
    }

    fn read_string(&mut self) -> String {
        let mut out = String::new();
        while !self.is_at_end() && self.peek() != '"' {
            let c = self.advance();
            if c == '\\' && !self.is_at_end() {
                match self.advance() {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    other => out.push(other),
                }
            } else {
                out.push(c);
            }
        }
        if !self.is_at_end() {
            self.advance(); // closing "
        }
        out
    }

    fn read_char(&mut self) -> char {
        if self.is_at_end() {
            return '\0';
        }
        let c = self.advance();
        let ch = if c == '\\' && !self.is_at_end() {
            match self.advance() {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '\'' => '\'',
                '\\' => '\\',
                other => other,
            }
        } else {
            c
        };
        if !self.is_at_end() && self.peek() == '\'' {
            self.advance(); // closing '
        }
        ch
    }

    fn read_number(&mut self) -> f64 {
        while self.peek().is_ascii_digit() {
            self.advance();
        }

        if self.peek() == '.' {
            self.advance();
            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }

        if self.peek() == 'e' || self.peek() == 'E' {
            self.advance();
            if self.peek() == '+' || self.peek() == '-' {
                self.advance();
            }
            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }

        let slice: String = self.source[self.start..self.current].iter().collect();
        slice.parse().unwrap_or(0.0)
    }

    fn read_identifier(&mut self) -> String {
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }
        self.source[self.start..self.current].iter().collect()
    }

    fn keyword_or_identifier(ident: &str) -> Token {
        use crate::Token::*;
        match ident {
            "true" => Boolean(true),
            "false" => Boolean(false),
            "fn" => Keyword("fn".to_string()),
            "let" => Keyword("let".to_string()),
            "mut" => Keyword("mut".to_string()),
            "if" => Keyword("if".to_string()),
            "else" => Keyword("else".to_string()),
            "while" => Keyword("while".to_string()),
            "break" => Keyword("break".to_string()),
            "continue" => Keyword("continue".to_string()),
            "for" => Keyword("for".to_string()),
            "in" => Keyword("in".to_string()),
            "match" => Keyword("match".to_string()),
            "struct" => Keyword("struct".to_string()),
            "enum" => Keyword("enum".to_string()),
            "return" => Keyword("return".to_string()),
            "use" => Keyword("use".to_string()),
            "pub" => Keyword("pub".to_string()),
            "mod" => Keyword("mod".to_string()),
            "as" => Keyword("as".to_string()),
            "where" => Keyword("where".to_string()),
            "impl" => Keyword("impl".to_string()),
            "trait" => Keyword("trait".to_string()),
            "unsafe" => Keyword("unsafe".to_string()),
            "super" => Keyword("super".to_string()),
            "dyn" => Keyword("dyn".to_string()),
            "type" => Keyword("type".to_string()),
            "const" => Keyword("const".to_string()),
            "nil" => Token::Keyword("nil".to_string()),
            _ => Identifier(ident.to_string()),
        }
    }
}

/// AST Node
#[derive(Debug, Clone)]
pub enum Expr {
    /// Literals
    Number(f64),
    Boolean(bool),
    String(String),
    Char(char),
    Nil,

    /// Variables and references
    Variable(String),
    Unary {
        op: Token,
        expr: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
        location: Location,
    },

    /// Control flow
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    Loop {
        body: Box<Expr>,
    },
    Block(Vec<Stmt>),
    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
    Array(Vec<Expr>),
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    FieldAccess {
        target: Box<Expr>,
        field: String,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<(Expr, Expr)>,
    },
}

/// Statement
#[derive(Debug, Clone)]
pub enum Stmt {
    Let {
        name: String,
        ty: Option<Type>,
        initializer: Option<Expr>,
    },
    Expr(Expr),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    /// Break out of the enclosing loop.
    Break,
    /// Continue to the next iteration of the enclosing loop.
    Continue,
    /// `fn name(params) { body }` function declaration. Lowered by inlining the
    /// body at each call site (see MirBuilder); functions are not emitted as
    /// standalone MIR blocks.
    Fn {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    /// `mod name { ... }` module declaration.
    Mod {
        name: String,
        items: Vec<Stmt>,
    },
    /// `use path::to::item [as alias];` path alias binding.
    Use {
        path: Vec<String>,
        alias: Option<String>,
    },
    /// `for var in start..end { body }` range loop.
    For {
        var: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
    },
    /// `struct Name { field: Type, ... }`
    Struct {
        name: String,
        fields: Vec<(String, Type)>,
    },
    /// `enum Name { Variant, ... }`
    Enum {
        name: String,
        variants: Vec<(String, Option<Type>)>,
    },
    /// `trait Name { fn method(); ... }`
    Trait {
        name: String,
        methods: Vec<String>,
    },
    /// `impl Name { fn ... }`
    Impl {
        target: String,
        methods: Vec<Stmt>,
    },
}

/// Type representation
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    /// Numeric types
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    F32,
    F64,
    /// Other types
    Bool,
    Char,
    String,
    Nil,
    Any,
    /// Generic types
    Named(String, Vec<Type>),
    /// Function pointer
    Function(Vec<Type>, Box<Type>),
    /// Pointer/Reference
    Reference(Box<Type>, bool), // bool = mutable
    /// Never type
    Never,
    /// Unknown type (for inference)
    Unknown,
}

impl Type {
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Type::I8
                | Type::I16
                | Type::I32
                | Type::I64
                | Type::I128
                | Type::Isize
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::U128
                | Type::Usize
                | Type::F32
                | Type::F64
        )
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Type::I8
                | Type::I16
                | Type::I32
                | Type::I64
                | Type::I128
                | Type::Isize
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::U128
                | Type::Usize
        )
    }
}

/// Type checker error
#[derive(Debug, Clone, PartialEq)]
pub struct TypeError {
    pub message: String,
    pub location: Location,
    /// Optional hint for better error messages (e.g., expected type, found type)
    pub hint: Option<String>,
}

/// Extract a best-effort source `Location` from an `Expr`.
fn expr_location(expr: &Expr) -> Location {
    match expr {
        Expr::Binary { location, .. } => *location,
        _ => Location {
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
    }
}

/// Type checker.
///
/// Bindings live in a stack of scopes so that block, module, and function
/// bodies introduce nested scopes and bindings shadow rather than leak.
pub struct TypeChecker {
    scopes: Vec<HashMap<String, Type>>,
    fn_arities: HashMap<String, usize>,
    fn_returns: HashMap<String, Type>,
    mod_scopes: HashMap<String, HashMap<String, Type>>,
    struct_defs: HashMap<String, Vec<(String, Type)>>,
    enum_defs: HashMap<String, Vec<String>>,
    trait_defs: HashMap<String, Vec<String>>,
    impl_methods: HashMap<String, Vec<String>>,
    errors: Vec<TypeError>,
}

impl TypeChecker {
    pub fn new() -> Self {
        TypeChecker {
            scopes: vec![HashMap::new()],
            fn_arities: HashMap::new(),
            fn_returns: HashMap::new(),
            mod_scopes: HashMap::new(),
            struct_defs: HashMap::new(),
            enum_defs: HashMap::new(),
            trait_defs: HashMap::new(),
            impl_methods: HashMap::new(),
            errors: Vec::new(),
        }
    }

    pub fn check_statement(&mut self, stmt: &Stmt) -> Option<Type> {
        match stmt {
            Stmt::Let {
                name,
                ty: expected_ty,
                initializer,
            } => {
                let init_ty = initializer
                    .as_ref()
                    .map(|e| self.check_expr(e))
                    .unwrap_or(Type::Unknown);
                let actual_ty = if let Some(ref expected) = expected_ty {
                    expected.clone()
                } else if init_ty != Type::Unknown {
                    init_ty
                } else {
                    Type::Any
                };
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), actual_ty.clone());
                Some(actual_ty)
            }
            Stmt::Expr(expr) => Some(self.check_expr(expr)),
            Stmt::Return(opt_expr) => {
                let ty = opt_expr
                    .as_ref()
                    .map(|e| self.check_expr(e))
                    .unwrap_or(Type::Nil);
                Some(ty)
            }
            Stmt::Block(stmts) => {
                // Blocks reuse the enclosing environment (matching the
                // interpreter's _eval_block); bindings do not leak into a
                // child scope and are not shadowed here.
                let mut last_ty = Type::Nil;
                for stmt in stmts {
                    last_ty = self.check_statement(stmt).unwrap_or(Type::Nil);
                }
                Some(last_ty)
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond_ty = self.check_expr(condition);
                if !cond_ty.is_numeric() && cond_ty != Type::Bool && cond_ty != Type::Unknown {
                    self.errors.push(TypeError {
                        message: "if condition must be boolean or numeric".to_string(),
                        location: expr_location(condition),
                        hint: Some("use a boolean or numeric expression".to_string()),
                    });
                }
                let then_ty = then_branch
                    .iter()
                    .map(|s| self.check_statement(s).unwrap_or(Type::Nil))
                    .last();
                let else_ty = else_branch.as_ref().map(|b| {
                    b.iter()
                        .map(|s| self.check_statement(s).unwrap_or(Type::Nil))
                        .last()
                        .unwrap_or(Type::Nil)
                });
                then_ty.or(else_ty).or(Some(Type::Unknown))
            }
            Stmt::While { condition, body } => {
                let cond_ty = self.check_expr(condition);
                if !cond_ty.is_numeric() && cond_ty != Type::Bool && cond_ty != Type::Unknown {
                    self.errors.push(TypeError {
                        message: "while condition must be boolean or numeric".to_string(),
                        location: expr_location(condition),
                        hint: Some("use a boolean or numeric expression".to_string()),
                    });
                }
                for stmt in body {
                    self.check_statement(stmt);
                }
                Some(Type::Nil)
            }
            Stmt::Break | Stmt::Continue => Some(Type::Nil),
            // `mod name { ... }`: type-check the module body in a nested scope
            // and record its exported bindings for `use` resolution.
            Stmt::Mod { name, items } => {
                self.scopes.push(HashMap::new());
                for stmt in items {
                    self.check_statement(stmt);
                }
                let mod_bindings = self.scopes.pop().unwrap_or_default();
                self.mod_scopes.insert(name.clone(), mod_bindings);
                Some(Type::Nil)
            }
            // `fn name(params) { body }`: record arity and type-check the body in a nested scope.
            Stmt::Fn { name, params, body } => {
                self.fn_arities.insert(name.clone(), params.len());
                self.scopes.push(HashMap::new());
                for p in params {
                    self.scopes.last_mut().unwrap().insert(p.clone(), Type::Any);
                }
                for stmt in body {
                    self.check_statement(stmt);
                }
                self.scopes.pop();
                Some(Type::Nil)
            }
            // `use path::to::item [as alias];`: resolve against known module
            // scopes when possible and bind in the current scope.
            Stmt::Use { path, alias } => {
                let resolved_ty = if path.len() >= 2 {
                    self.mod_scopes
                        .get(&path[0])
                        .and_then(|m| m.get(&path[1]))
                        .cloned()
                        .unwrap_or(Type::Unknown)
                } else {
                    Type::Unknown
                };
                let bind_name = alias
                    .clone()
                    .or_else(|| path.last().cloned())
                    .unwrap_or_default();
                if !bind_name.is_empty() {
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .insert(bind_name, resolved_ty.clone());
                }
                Some(resolved_ty)
            }
            Stmt::For {
                var,
                start,
                end,
                body,
            } => {
                let _ = self.check_expr(start);
                let _ = self.check_expr(end);
                self.scopes.push(HashMap::new());
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(var.clone(), Type::F64);
                for s in body {
                    self.check_statement(s);
                }
                self.scopes.pop();
                Some(Type::Nil)
            }
            Stmt::Struct { name, fields } => {
                self.struct_defs.insert(name.clone(), fields.clone());
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), Type::Named(name.clone(), Vec::new()));
                Some(Type::Nil)
            }
            Stmt::Enum { name, variants } => {
                self.enum_defs.insert(
                    name.clone(),
                    variants.iter().map(|(v, _)| v.clone()).collect(),
                );
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), Type::Named(name.clone(), Vec::new()));
                Some(Type::Nil)
            }
            Stmt::Trait { name, methods } => {
                self.trait_defs.insert(name.clone(), methods.clone());
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), Type::Named(name.clone(), Vec::new()));
                Some(Type::Nil)
            }
            Stmt::Impl { target, methods } => {
                let mut method_names = Vec::new();
                self.scopes.push(HashMap::new());
                for m in methods {
                    if let Stmt::Fn { name, .. } = m {
                        method_names.push(name.clone());
                    }
                    self.check_statement(m);
                }
                self.scopes.pop();
                if let Some(required_methods) = self.trait_defs.get(target).cloned() {
                    for req in required_methods {
                        if !method_names.contains(&req) {
                            self.errors.push(TypeError {
                                message: format!(
                                    "impl for trait `{target}` missing method `{req}`"
                                ),
                                hint: None,
                                location: Location {
                                    start: 0,
                                    end: 0,
                                    line: 1,
                                    column: 1,
                                },
                            });
                        }
                    }
                }
                self.impl_methods
                    .entry(target.clone())
                    .or_default()
                    .extend(method_names);
                Some(Type::Nil)
            }
        }
    }

    pub fn check_expr(&mut self, expr: &Expr) -> Type {
        match expr {
            Expr::Number(_) => Type::F64,
            Expr::Boolean(_) => Type::Bool,
            Expr::String(_) => Type::String,
            Expr::Char(_) => Type::Char,
            Expr::Nil => Type::Nil,
            Expr::Variable(name) => self
                .scopes
                .iter()
                .rev()
                .find_map(|scope| scope.get(name).cloned())
                .unwrap_or(Type::Unknown),
            Expr::Unary { op, expr } => {
                let inner = self.check_expr(expr);
                match op {
                    Token::Minus => {
                        if inner.is_numeric() {
                            inner
                        } else {
                            self.errors.push(TypeError {
                                message: format!("cannot negate {:?}", inner),
                                location: Location {
                                    start: 0,
                                    end: 0,
                                    line: 0,
                                    column: 0,
                                },
                                hint: None,
                            });
                            Type::Unknown
                        }
                    }
                    Token::Bang => {
                        if inner == Type::Bool {
                            Type::Bool
                        } else {
                            self.errors.push(TypeError {
                                message: "cannot apply not to non-boolean".to_string(),
                                location: Location {
                                    start: 0,
                                    end: 0,
                                    line: 0,
                                    column: 0,
                                },
                                hint: None,
                            });
                            Type::Unknown
                        }
                    }
                    _ => inner,
                }
            }
            Expr::Binary {
                left,
                op,
                right,
                location,
            } => {
                let left_ty = self.check_expr(left);
                let right_ty = self.check_expr(right);

                match op {
                    Token::Plus
                    | Token::Minus
                    | Token::Star
                    | Token::Slashes
                    | Token::Percent
                    | Token::Less
                    | Token::LessEqual
                    | Token::Greater
                    | Token::GreaterEqual
                    | Token::EqualEqual
                    | Token::BangEqual => {
                        let result_ty = if left_ty == right_ty {
                            left_ty
                        } else if left_ty.is_numeric() && right_ty.is_numeric() {
                            Type::F64
                        } else if left_ty == Type::Any || left_ty == Type::Unknown {
                            right_ty
                        } else if right_ty == Type::Any || right_ty == Type::Unknown {
                            left_ty
                        } else {
                            self.errors.push(TypeError {
                                message: format!(
                                    "type mismatch in binary operation: {:?} vs {:?}",
                                    left_ty, right_ty
                                ),
                                location: *location,
                                hint: Some(format!(
                                    "operator {:?} requires operands of matching numeric types",
                                    op
                                )),
                            });
                            Type::Unknown
                        };
                        // Comparisons always evaluate to a boolean, regardless
                        // of the operand types they compare.
                        if matches!(
                            op,
                            Token::Less
                                | Token::LessEqual
                                | Token::Greater
                                | Token::GreaterEqual
                                | Token::EqualEqual
                                | Token::BangEqual
                        ) {
                            Type::Bool
                        } else {
                            result_ty
                        }
                    }
                    Token::LogicalAnd | Token::LogicalOr => {
                        let left_ok = left_ty == Type::Bool
                            || left_ty.is_numeric()
                            || left_ty == Type::Unknown;
                        let right_ok = right_ty == Type::Bool
                            || right_ty.is_numeric()
                            || right_ty == Type::Unknown;
                        if left_ok && right_ok {
                            Type::Bool
                        } else {
                            self.errors.push(TypeError {
                                message: "logical operators require boolean or numeric operands"
                                    .to_string(),
                                location: *location,
                                hint: None,
                            });
                            Type::Unknown
                        }
                    }
                    _ => Type::Unknown,
                }
            }
            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond_ty = self.check_expr(condition);
                if !cond_ty.is_numeric() && cond_ty != Type::Bool && cond_ty != Type::Unknown {
                    self.errors.push(TypeError {
                        message: "if condition must be boolean or numeric".to_string(),
                        location: Location {
                            start: 0,
                            end: 0,
                            line: 0,
                            column: 0,
                        },
                        hint: None,
                    });
                }
                let then_ty = self.check_expr(then_branch);
                let else_ty = else_branch
                    .as_ref()
                    .map(|e| self.check_expr(e))
                    .unwrap_or(Type::Nil);
                if then_ty == else_ty {
                    then_ty
                } else {
                    Type::Unknown
                }
            }
            Expr::Loop { body } => {
                self.check_expr(body);
                Type::Never
            }
            Expr::Block(stmts) => {
                let mut last_ty = Type::Nil;
                for stmt in stmts {
                    if let Some(ty) = self.check_statement(stmt) {
                        last_ty = ty;
                    }
                }
                last_ty
            }
            Expr::Call { callee, arguments } => {
                if let Expr::Variable(name) = callee.as_ref() {
                    match name.as_str() {
                        "print" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::Nil;
                        }
                        "len" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::F64;
                        }
                        "type" | "str_trim" | "str_slice" | "str_concat" | "str_join"
                        | "file_read" | "env_get" | "dir_list" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::String;
                        }
                        "str_contains" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::Bool;
                        }
                        "file_write" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::Bool;
                        }
                        "time_ms" | "proc_run" | "map_set" | "arr_push" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::F64;
                        }
                        "int" | "float" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::F64;
                        }
                        "str" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::String;
                        }
                        "bool" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::Bool;
                        }
                        "abs" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::F64;
                        }
                        "arr_new" | "arr_get" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::Any;
                        }
                        "min" | "max" => {
                            for arg in arguments {
                                self.check_expr(arg);
                            }
                            return Type::F64;
                        }
                        _ => {}
                    }
                }
                // Check user-defined function arity if known; arguments still
                // get type-checked so errors surface early.
                if let Expr::Variable(name) = callee.as_ref() {
                    if let Some(&expected) = self.fn_arities.get(name) {
                        if arguments.len() != expected {
                            self.errors.push(TypeError {
                                message: format!(
                                    "function '{}' expects {} arguments, got {}",
                                    name,
                                    expected,
                                    arguments.len()
                                ),
                                location: expr_location(callee),
                                hint: None,
                            });
                        }
                    }
                }
                let _ = self.check_expr(callee);
                for arg in arguments {
                    self.check_expr(arg);
                }
                if let Expr::Variable(name) = callee.as_ref() {
                    if let Some(ret_ty) = self.fn_returns.get(name) {
                        return ret_ty.clone();
                    }
                }
                Type::Unknown
            }
            Expr::Array(elems) => {
                for e in elems {
                    self.check_expr(e);
                }
                Type::Any
            }
            Expr::Index { target, index } => {
                self.check_expr(target);
                self.check_expr(index);
                Type::Any
            }
            Expr::FieldAccess { target, field: _ } => {
                self.check_expr(target);
                Type::Any
            }
            Expr::Match { scrutinee, arms } => {
                let scrut_ty = self.check_expr(scrutinee);
                if arms.is_empty() {
                    self.errors.push(TypeError {
                        message: "match expression must have at least one arm".to_string(),
                        location: expr_location(scrutinee),
                        hint: None,
                    });
                } else if let Type::Named(ref enum_name, _) = scrut_ty {
                    if let Some(variants) = self.enum_defs.get(enum_name) {
                        if arms.len() < variants.len() {
                            self.errors.push(TypeError {
                                message: format!("non-exhaustive match on enum '{enum_name}'"),
                                location: expr_location(scrutinee),
                                hint: None,
                            });
                        }
                    }
                }
                let mut ret_ty = Type::Unknown;
                for (pat, body) in arms {
                    self.check_expr(pat);
                    ret_ty = self.check_expr(body);
                }
                ret_ty
            }
        }
    }

    pub fn errors(&self) -> &[TypeError] {
        &self.errors
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

impl Default for TypeChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::approx_constant)]
    #[test]
    fn test_lexer_numbers() {
        let mut lexer = Lexer::new("42 3.14 -1".to_string());
        let tokens = lexer.lex();

        assert!(matches!(tokens[0].token, Token::Number(42.0)));
        assert!(matches!(tokens[1].token, Token::Number(3.14f64)));
        assert!(matches!(tokens[2].token, Token::Minus));
    }

    #[test]
    fn test_lexer_identifiers() {
        let mut lexer = Lexer::new("foo bar_baz".to_string());
        let tokens = lexer.lex();

        assert!(matches!(tokens[0].token, Token::Identifier(ref s) if s == "foo"));
        assert!(matches!(tokens[1].token, Token::Identifier(ref s) if s == "bar_baz"));
    }

    #[test]
    fn test_lexer_keywords() {
        let mut lexer = Lexer::new("fn let if else".to_string());
        let tokens = lexer.lex();

        assert!(matches!(tokens[0].token, Token::Keyword(ref s) if s == "fn"));
        assert!(matches!(tokens[1].token, Token::Keyword(ref s) if s == "let"));
        assert!(matches!(tokens[2].token, Token::Keyword(ref s) if s == "if"));
        assert!(matches!(tokens[3].token, Token::Keyword(ref s) if s == "else"));
    }

    #[test]
    fn test_type_checker() {
        let mut tc = TypeChecker::new();
        // Test number literal
        let expr = Expr::Number(42.0);
        assert_eq!(tc.check_expr(&expr), Type::F64);
    }

    #[test]
    fn test_compile_library_api_host() {
        let bytes = compile("42;", None, true).expect("host compile should succeed");
        assert!(!bytes.is_empty());
    }

    #[test]
    fn test_compile_library_api_no_export() {
        let bytes = compile("42;", None, false).expect("library compile should succeed");
        assert!(!bytes.is_empty());
    }

    #[test]
    fn test_compile_library_api_rejects_type_error() {
        // string + number is a type mismatch: left isn't numeric.
        let result = compile("\"hello\" + 42;", None, true);
        assert!(result.is_err());
    }

    #[test]
    fn test_format_source_preserves_all_exprs() {
        let src = "let a = -1;\nlet b = !true;\nlet arr = [1, 2, 3];\nlet x = arr[0];\n";
        let formatted = format_source(src);
        assert_eq!(formatted, src);
    }

    /// Idempotency: formatting an already-formatted source is a no-op.
    fn assert_idempotent(src: &str) {
        let once = format_source(src);
        let twice = format_source(&once);
        assert_eq!(
            once, twice,
            "format not idempotent for:\n{src}\n-- once --\n{once}\n-- twice --\n{twice}"
        );
    }

    #[test]
    fn test_format_idempotent_let() {
        assert_idempotent("let x = 1;\nlet y;\nlet z = x + y;\n");
    }

    #[test]
    fn test_format_idempotent_fn() {
        assert_idempotent(
            "fn add(a, b) {\n    let s = a + b;\n    return s;\n}\nfn main() {\n    return add(1, 2);\n}\n",
        );
    }

    #[test]
    fn test_format_idempotent_if_else() {
        assert_idempotent("if x == 1 {\n    return 10;\n} else {\n    return 20;\n}\n");
        assert_idempotent(
            "if a < b {\n    let m = a;\n} else if b < a {\n    let m = b;\n} else {\n    let m = a;\n}\n",
        );
    }

    #[test]
    fn test_format_idempotent_while_for() {
        assert_idempotent("let i = 0;\nwhile i < 3 {\n    let i = i + 1;\n}\n");
        assert_idempotent("for x in 0..10 {\n    print(x);\n}\n");
    }

    #[test]
    fn test_format_idempotent_struct_enum_trait() {
        assert_idempotent("struct Point {\n    x: i64,\n    y: i64,\n}\n");
        assert_idempotent("enum Color {\n    Red,\n    Green,\n    Blue(i64),\n}\n");
        assert_idempotent("trait Drawable {\n    fn draw();\n}\n");
    }

    #[test]
    fn test_format_idempotent_mixed() {
        assert_idempotent(
            "let x = 42;\nif x > 0 {\n    print(x);\n    let y = x * 2;\n} else {\n    print(0);\n}\nwhile x > 0 {\n    let x = x - 1;\n}\n",
        );
    }

    #[test]
    fn test_type_checker_checks_return_expr() {
        let result = compile("fn bad() { return \"hello\" + 42; }", None, true);
        assert!(result.is_err());
    }
}
