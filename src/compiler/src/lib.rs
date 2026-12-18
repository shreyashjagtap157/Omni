//! Omni Compiler Framework
//!
//! A correctness-focused compiler for the Omni programming language.
//! This is the Stage A native code compiler implementation.

use std::collections::HashMap;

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
    Plus, Minus, Star, Slashes, Percent,
    Equal, Bang,
    Less, LessEqual, Greater, GreaterEqual,
    EqualEqual, BangEqual,
    PlusEqual, MinusEqual, StarEqual, SlashEqual,

    /// Delimiters
    LeftParen, RightParen,
    LeftBrace, RightBrace,
    LeftBracket, RightBracket,
    Comma, Semicolon, Colon, Dot,

    /// Arrow operators
    Arrow, FatArrow,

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

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }

    fn previous(&self) -> char {
        self.source[self.current - 1]
    }

    fn location(&self) -> Location {
        Location {
            start: self.start,
            end: self.current,
            line: self.line,
            column: self.column - (self.current - self.start),
        }
    }

    fn scan_token(&mut self) -> Option<TokenWithLoc> {
        let c = self.advance();
        let loc = self.location();

        match c {
            // Single character tokens
            '(' => Some(TokenWithLoc { token: Token::LeftParen, location: loc }),
            ')' => Some(TokenWithLoc { token: Token::RightParen, location: loc }),
            '{' => Some(TokenWithLoc { token: Token::LeftBrace, location: loc }),
            '}' => {
                self.advance(); // Move past closing brace
                Some(TokenWithLoc { token: Token::RightBrace, location: loc })
            }
            '[' => Some(TokenWithLoc { token: Token::LeftBracket, location: loc }),
            ']' => Some(TokenWithLoc { token: Token::RightBracket, location: loc }),
            ',' => Some(TokenWithLoc { token: Token::Comma, location: loc }),
            '.' => Some(TokenWithLoc { token: Token::Dot, location: loc }),
            ';' => Some(TokenWithLoc { token: Token::Semicolon, location: loc }),
            ':' => Some(TokenWithLoc { token: Token::Colon, location: loc }),

            // Operators
            '+' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::PlusEqual, location: loc })
                } else {
                    Some(TokenWithLoc { token: Token::Plus, location: loc })
                }
            }
            '-' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::MinusEqual, location: loc })
                } else if self.peek() == '>' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::Arrow, location: loc })
                } else {
                    Some(TokenWithLoc { token: Token::Minus, location: loc })
                }
            }
            '*' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::StarEqual, location: loc })
                } else {
                    Some(TokenWithLoc { token: Token::Star, location: loc })
                }
            }
            '/' => Some(TokenWithLoc { token: Token::Slashes, location: loc }),

            // Comparators
            '<' => Some(TokenWithLoc { token: Token::Less, location: loc }),
            '>' => Some(TokenWithLoc { token: Token::Greater, location: loc }),
            '=' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::EqualEqual, location: loc })
                } else {
                    Some(TokenWithLoc { token: Token::Equal, location: loc })
                }
            }
            '!' => {
                if self.peek() == '=' {
                    self.advance();
                    Some(TokenWithLoc { token: Token::BangEqual, location: loc })
                } else {
                    Some(TokenWithLoc { token: Token::Bang, location: loc })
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
                Some(TokenWithLoc { token: Token::Number(num), location: loc })
            }

            // Identifiers and keywords
            c if c.is_alphabetic() || c == '_' => {
                let ident = self.read_identifier();
                Some(TokenWithLoc {
                    token: Self::keyword_or_identifier(&ident),
                    location: loc
                })
            }

            _ => None,
        }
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

        self.source[self.start..self.current].parse().unwrap_or(0.0)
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
    Unary { op: Token, expr: Box<Expr> },
    Binary { left: Box<Expr>, op: Token, right: Box<Expr> },

    /// Control flow
    If { condition: Box<Expr>, then_branch: Box<Expr>, else_branch: Option<Box<Expr>> },
    Loop { body: Box<Expr> },
    Block(Vec<Stmt>),
}

/// Statement
#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, ty: Option<String>, initializer: Option<Expr> },
    Expr(Expr),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    If { condition: Expr, then_branch: Vec<Stmt>, else_branch: Option<Vec<Stmt>> },
}

/// Compiler error
#[derive(Debug)]
pub enum CompileError {
    LexerError { message: String, location: Location },
    ParseError { message: String, location: Location },
    TypeError { message: String, location: Location },
}

/// Compiler
pub struct Compiler {
    tokens: Vec<TokenWithLoc>,
    current: usize,
}

impl Compiler {
    pub fn new(source: String) -> Result<(Self, Vec<Token>), Vec<CompileError>> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.lex();

        let errors: Vec<CompileError> = tokens
            .iter()
            .filter_map(|t| {
                if let Token::Keyword(kw) = &t.token {
                    if ["fn", "let", "if", "else", "while", "for", "struct", "enum", "match"]
                        .contains(&kw.as_str())
                    {
                        return None; // Keywords are valid
                    }
                }
                None
            })
            .collect();

        Ok((Compiler { tokens, current: 0 }, errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_numbers() {
        let mut lexer = Lexer::new("42 3.14 -1".to_string());
        let tokens = lexer.lex();

        assert!(matches!(tokens[0].token, Token::Number(42.0)));
        assert!(matches!(tokens[1].token, Token::Number(3.14)));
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
}