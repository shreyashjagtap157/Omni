#!/usr/bin/env python3
"""
Omni Reference Interpreter
A specification-compliant interpreter for validating language semantics.

This interpreter is deliberately minimal and prioritizes clarity over performance.
It is used for:
1. Validating the language specification
2. Differential testing against the native compiler
3. Testing compiler transformations
"""

from __future__ import annotations
from dataclasses import dataclass, field
from enum import Enum, auto
from typing import Any, Dict, List, Optional, Union, Callable, Tuple
import sys


# =============================================================================
# Lexical Analysis
# =============================================================================

class TokenKind(Enum):
    # Single-character tokens
    LEFT_PAREN = auto()
    RIGHT_PAREN = auto()
    LEFT_BRACE = auto()
    RIGHT_BRACE = auto()
    LEFT_BRACKET = auto()
    RIGHT_BRACKET = auto()
    COMMA = auto()
    DOT = auto()
    SEMICOLON = auto()
    COLON = auto()
    ASSIGN = auto()  # =
    EQUAL = auto()   # ==
    BANG = auto()
    NOT_EQUAL = auto()
    LESS = auto()
    LESS_EQUAL = auto()
    GREATER = auto()
    GREATER_EQUAL = auto()
    PLUS = auto()
    MINUS = auto()
    STAR = auto()
    SLASH = auto()
    PERCENT = auto()

    # Literals
    IDENTIFIER = auto()
    STRING = auto()
    NUMBER = auto()
    BOOLEAN = auto()
    CHAR = auto()

    # Keywords
    FN = auto()
    LET = auto()
    MUT = auto()
    IF = auto()
    ELSE = auto()
    WHILE = auto()
    FOR = auto()
    IN = auto()
    MATCH = auto()
    STRUCT = auto()
    ENUM = auto()
    TRUE = auto()
    FALSE = auto()
    RETURN = auto()
    USE = auto()
    PUB = auto()
    MOD = auto()
    AS = auto()
    WHERE = auto()
    IMP = auto()
    TRAIT = auto()
    UNSAFE = auto()
    SUPER = auto()
    DYN = auto()
    TYPE = auto()
    CONST = auto()
    SELF = auto()
    LOOP = auto()
    BREAK = auto()
    CONTINUE = auto()
    NIL = auto()
    ARROW = auto()  # =>
    FAT_ARROW = auto()  # =>
    QUESTION = auto()  # ?
    PLUSEQ = auto()  # +=
    MINUSEQ = auto()  # -=
    MUL = auto()  # *=
    DIVEQ = auto()  # /=

    # End of file
    EOF = auto()


@dataclass
class Token:
    kind: TokenKind
    lexeme: str
    literal: Any
    line: int


class Lexer:
    """Tokenizes the source code."""

    KEYWORDS: Dict[str, TokenKind] = {
        "fn": TokenKind.FN,
        "let": TokenKind.LET,
        "mut": TokenKind.MUT,
        "if": TokenKind.IF,
        "else": TokenKind.ELSE,
        "while": TokenKind.WHILE,
        "for": TokenKind.FOR,
        "in": TokenKind.IN,
        "match": TokenKind.MATCH,
        "struct": TokenKind.STRUCT,
        "enum": TokenKind.ENUM,
        "true": TokenKind.TRUE,
        "false": TokenKind.FALSE,
        "return": TokenKind.RETURN,
        "use": TokenKind.USE,
        "pub": TokenKind.PUB,
        "mod": TokenKind.MOD,
        "as": TokenKind.AS,
        "where": TokenKind.WHERE,
        "impl": TokenKind.IMP,
        "trait": TokenKind.TRAIT,
        "unsafe": TokenKind.UNSAFE,
        "super": TokenKind.SUPER,
        "dyn": TokenKind.DYN,
        "type": TokenKind.TYPE,
        "const": TokenKind.CONST,
        "Self": TokenKind.SELF,
        "loop": TokenKind.LOOP,
        "break": TokenKind.BREAK,
        "continue": TokenKind.CONTINUE,
        "nil": TokenKind.NIL,
    }

    def __init__(self, source: str):
        self.source = source
        self.start = 0
        self.current = 0
        self.line = 1
        self.tokens: List[Token] = []

    def lex(self) -> List[Token]:
        """Produce all tokens from the source."""
        while not self.is_at_end():
            self.start = self.current
            self.scan_token()

        self.tokens.append(Token(TokenKind.EOF, "", None, self.line))
        return self.tokens

    def is_at_end(self) -> bool:
        return self.current >= len(self.source)

    def advance(self) -> str:
        c = self.source[self.current]
        self.current += 1
        return c

    def match(self, expected: str) -> bool:
        if self.is_at_end() or self.source[self.current] != expected:
            return False
        self.current += 1
        return True

    def peek(self) -> str:
        if self.is_at_end():
            return "\0"
        return self.source[self.current]

    def previous(self) -> str:
        return self.source[self.start]

    def scan_token(self) -> None:
        c = self.advance()

        # Single-character tokens
        if c == '(':
            self.add_token(TokenKind.LEFT_PAREN)
        elif c == ')':
            self.add_token(TokenKind.RIGHT_PAREN)
        elif c == '{':
            self.add_token(TokenKind.LEFT_BRACE)
        elif c == '}':
            self.add_token(TokenKind.RIGHT_BRACE)
        elif c == '[':
            self.add_token(TokenKind.LEFT_BRACKET)
        elif c == ']':
            self.add_token(TokenKind.RIGHT_BRACKET)
        elif c == ',':
            self.add_token(TokenKind.COMMA)
        elif c == '.':
            self.add_token(TokenKind.DOT)
        elif c == ';':
            self.add_token(TokenKind.SEMICOLON)
        elif c == ':':
            if self.match('='):
                self.add_token(TokenKind.LESS_EQUAL)
            else:
                self.add_token(TokenKind.COLON)
        elif c == '=':
            if self.match('='):
                self.add_token(TokenKind.EQUAL)
            else:
                self.add_token(TokenKind.ASSIGN)
        elif c == '!':
            if self.match('='):
                self.add_token(TokenKind.NOT_EQUAL)
            else:
                self.add_token(TokenKind.BANG)
        elif c == '<':
            self.add_token(TokenKind.LESS)
        elif c == '>':
            self.add_token(TokenKind.GREATER)
        elif c == '+':
            if self.match('='):
                self.add_token(TokenKind.PLUSEQ)
            else:
                self.add_token(TokenKind.PLUS)
        elif c == '-':
            if self.match('='):
                self.add_token(TokenKind.MINUSEQ)
            elif self.match('>'):
                self.add_token(TokenKind.ARROW)
            else:
                self.add_token(TokenKind.MINUS)
        elif c == '*':
            if self.match('='):
                self.add_token(TokenKind.MUL)
            else:
                self.add_token(TokenKind.STAR)
        elif c == '/':
            if self.match('/'):
                # Comment - consume until newline or EOF
                while not self.is_at_end() and self.peek() != '\n':
                    self.advance()
            elif self.match('*'):
                self.block_comment()
            else:
                if self.match('='):
                    self.add_token(TokenKind.DIVEQ)
                else:
                    self.add_token(TokenKind.SLASH)
        elif c == '%':
            self.add_token(TokenKind.PERCENT)
        elif c == '?':
            self.add_token(TokenKind.QUESTION)
        elif c == '~' or c == '#' or c == '$' or c == '&' or c == '|' or c == '^' or c == '@' or c == '!' or c == '=':
            # Handle multi-character operators
            if c == '=' and self.match('>'):
                self.add_token(TokenKind.FAT_ARROW)
            elif c == '-' and self.match('-') and self.match('>'):
                self.add_token(TokenKind.FAT_ARROW)
            else:
                self.add_token(TokenKind.BANG)  # fallback
        elif is_digit(c):
            self.number()
        elif is_alpha(c) or c == '_':
            self.identifier()
        elif c == '"':
            self.string()
        elif c == "'":
            self.char()

    def block_comment(self) -> None:
        while not self.is_at_end():
            if self.peek() == '*' and self.peek_next() == '/':
                self.advance()
                self.advance()
                return
            self.advance()

    def peek_next(self) -> str:
        if self.current + 1 >= len(self.source):
            return '\0'
        return self.source[self.current + 1]

    def identifier(self) -> None:
        while is_alnum(self.peek()) or self.peek() == '_':
            self.advance()

        text = self.source[self.start:self.current]
        kind = self.KEYWORDS.get(text, TokenKind.IDENTIFIER)
        self.add_token(kind)

    def number(self) -> None:
        while is_digit(self.peek()):
            self.advance()

        if self.peek() == '.':
            self.advance()
            while is_digit(self.peek()):
                self.advance()

        if self.peek() == 'e' or self.peek() == 'E':
            self.advance()
            if self.peek() == '+' or self.peek() == '-':
                self.advance()
            while is_digit(self.peek()):
                self.advance()

        value = self.source[self.start:self.current]
        self.add_token(TokenKind.NUMBER, value)

    def string(self) -> None:
        while self.peek() != '"' and not self.is_at_end():
            if self.peek() == '\\':
                self.advance()
            self.advance()

        if self.is_at_end():
            token = Token(TokenKind.STRING, self.source[self.start + 1:self.current], "", self.line)
            self.tokens.append(token)
            return

        self.advance()  # closing "
        value = self.source[self.start + 1:self.current - 1]
        self.add_token(TokenKind.STRING, value)

    def char(self) -> None:
        if self.is_at_end() or self.peek() == '\n' or self.peek() == '\'':
            # Invalid char literal
            pass

        value = self.advance()
        if self.peek() == '\\':
            self.advance()
            value = self.source[self.start + 1:self.current]
        self.advance()  # closing '

        self.add_token(TokenKind.CHAR, value)

    def add_token(self, kind: TokenKind, literal: Any = None) -> None:
        text = self.source[self.start:self.current]
        self.tokens.append(Token(kind, text, literal, self.line))


def is_digit(c: str) -> bool:
    return '0' <= c <= '9'


def is_alpha(c: str) -> bool:
    return 'a' <= c <= 'z' or 'A' <= c <= 'Z' or c == '_'


def is_alnum(c: str) -> bool:
    return is_alpha(c) or is_digit(c)


# =============================================================================
# Parsing (AST Construction)
# =============================================================================

@dataclass
class Expr:
    pass


@dataclass
class Literal(Expr):
    value: Any


@dataclass
class Grouping(Expr):
    expression: Expr


@dataclass
class Unary(Expr):
    operator: Token
    right: Expr


@dataclass
class Binary(Expr):
    left: Expr
    operator: Token
    right: Expr


@dataclass
class Variable(Expr):
    name: Token


@dataclass
class Assign(Expr):
    name: Token
    value: Expr


@dataclass
class Block(Expr):
    statements: List[Any]
    value: Optional[Expr] = None


@dataclass
class Call(Expr):
    callee: Expr
    arguments: List[Expr]


class Parser:
    """Parses tokens into an Abstract Syntax Tree."""

    def __init__(self, tokens: List[Token]):
        self.tokens = tokens
        self.current = 0

    def parse(self) -> Expr:
        """Parse the main expression."""
        return self.expression()

    def expression(self) -> Expr:
        return self.equality()

    def equality(self) -> Expr:
        expr = self.comparison()

        while self.match(TokenKind.EQUAL, TokenKind.NOT_EQUAL):
            operator = self.previous()
            right = self.comparison()
            expr = Binary(expr, operator, right)

        return expr

    def comparison(self) -> Expr:
        expr = self.term()

        while self.match(TokenKind.LESS, TokenKind.LESS_EQUAL,
                        TokenKind.GREATER, TokenKind.GREATER_EQUAL):
            operator = self.previous()
            right = self.term()
            expr = Binary(expr, operator, right)

        return expr

    def term(self) -> Expr:
        expr = self.unary()

        while self.match(TokenKind.PLUS, TokenKind.MINUS,
                        TokenKind.STAR, TokenKind.SLASH,
                        TokenKind.PLUSEQ, TokenKind.MINUSEQ):
            operator = self.previous()
            right = self.unary()
            expr = Binary(expr, operator, right)

        return expr

    def unary(self) -> Expr:
        if self.match(TokenKind.BANG, TokenKind.MINUS):
            operator = self.previous()
            right = self.unary()
            return Unary(operator, right)

        return self.call_or_primary()

    def finish_call(self, callee: Expr) -> Expr:
        arguments: List[Expr] = []
        if not self.check((TokenKind.RIGHT_PAREN,)):
            while True:
                arguments.append(self.expression())
                if not self.match(TokenKind.COMMA):
                    break
        self.consume(TokenKind.RIGHT_PAREN, "Expect ')' after arguments.")
        return Call(callee, arguments)

    def call_or_primary(self) -> Expr:
        expr = self.primary()
        if self.match(TokenKind.LEFT_PAREN):
            return self.finish_call(expr)
        return expr

    def primary(self) -> Expr:
        if self.match(TokenKind.NUMBER):
            return Literal(float(self.previous().lexeme))
        elif self.match(TokenKind.TRUE):
            return Literal(True)
        elif self.match(TokenKind.FALSE):
            return Literal(False)
        elif self.match(TokenKind.STRING):
            return Literal(self.previous().literal)
        elif self.match(TokenKind.CHAR):
            return Literal(self.previous().literal)
        elif self.match(TokenKind.IDENTIFIER):
            return Variable(self.previous())
        elif self.match(TokenKind.TYPE):
            return Variable(self.previous())
        elif self.match(TokenKind.NIL):
            return Literal(None)

        return Literal(None)

    def match(self, *kinds: TokenKind) -> bool:
        if self.check(kinds):
            self.advance()
            return True
        return False

    def check(self, kinds: tuple) -> bool:
        if self.is_at_end():
            return False
        return self.peek().kind in kinds

    def advance(self) -> Token:
        if not self.is_at_end():
            self.current += 1
        return self.previous()

    def is_at_end(self) -> bool:
        return self.peek().kind == TokenKind.EOF

    def peek(self) -> Token:
        return self.tokens[self.current]

    def previous(self) -> Token:
        return self.tokens[self.current - 1]

    def consume(self, kind: TokenKind, message: str) -> Token:
        if self.check((kind,)):
            return self.advance()
        raise Exception(f"Line {self.peek().line}: {message}")


# =============================================================================
# Interpretation (Value and Environment)
# =============================================================================

class Value:
    """Base class for all values."""

    def equals(self, other: 'Value') -> bool:
        return False


class NumberValue(Value):
    def __init__(self, value: float):
        self.value = value

    def equals(self, other: Value) -> bool:
        return isinstance(other, NumberValue) and self.value == other.value


class BoolValue(Value):
    def __init__(self, value: bool):
        self.value = value

    def equals(self, other: Value) -> bool:
        return isinstance(other, BoolValue) and self.value == other.value


class StringValue(Value):
    def __init__(self, value: str):
        self.value = value

    def equals(self, other: Value) -> bool:
        return isinstance(other, StringValue) and self.value == other.value


class NilValue(Value):
    def equals(self, other: Value) -> bool:
        return isinstance(other, NilValue)


class Environment:
    """Variable environment for the interpreter."""

    def __init__(self, outer: Optional['Environment'] = None):
        self.values: Dict[str, Value] = {}
        self.outer = outer

    def define(self, name: str, value: Value) -> None:
        self.values[name] = value

    def get(self, token: Token) -> Value:
        name = token.lexeme
        if name in self.values:
            return self.values[name]

        if self.outer:
            return self.outer.get(token)

        raise Exception(f"Undefined variable '{name}'")

    def assign(self, token: Token, value: Value) -> None:
        name = token.lexeme
        if name in self.values:
            self.values[name] = value
            return

        if self.outer:
            self.outer.assign(token, value)
            return

        raise Exception(f"Undefined variable '{name}'")


# =============================================================================
# Interpreter
# =============================================================================

class Interpreter:
    """Evaluates expressions in the Omni language."""

    def __init__(self):
        self.environment = Environment()

    def interpret(self, expr: Expr) -> Value:
        """Interpret the AST and return a value."""
        return self.evaluate(expr)

    def evaluate(self, expr: Expr) -> Value:
        if isinstance(expr, Literal):
            return self._literal_to_value(expr.value)

        elif isinstance(expr, Variable):
            return self.environment.get(expr.name)

        elif isinstance(expr, Binary):
            left = self.evaluate(expr.left)
            right = self.evaluate(expr.right)
            return self._binary_op(expr.operator, left, right)

        elif isinstance(expr, Unary):
            right = self.evaluate(expr.right)
            return self._unary_op(expr.operator, right)

        elif isinstance(expr, Assign):
            value = self.evaluate(expr.value)
            self.environment.assign(expr.name, value)
            return value

        elif isinstance(expr, Call):
            return self._call(expr)

        return NilValue()

    def _call(self, call: Call) -> Value:
        name = call.callee
        if isinstance(name, Variable):
            name = name.name.lexeme

        if name == "print":
            args = [self.evaluate(a) for a in call.arguments]
            parts = [self._stringify(v) for v in args]
            print(" ".join(parts))
            return NilValue()

        if name == "len":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"len expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if not isinstance(value, StringValue):
                raise Exception(f"len expects a string, got {type(value).__name__}")
            return NumberValue(float(len(value.value)))

        if name == "type":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"type expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if isinstance(value, NumberValue):
                return StringValue("number")
            if isinstance(value, BoolValue):
                return StringValue("bool")
            if isinstance(value, StringValue):
                return StringValue("string")
            if isinstance(value, NilValue):
                return StringValue("nil")
            return StringValue("nil")

        if name == "int":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"int expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if isinstance(value, NumberValue):
                return NumberValue(float(int(value.value)))
            if isinstance(value, BoolValue):
                return NumberValue(1.0 if value.value else 0.0)
            if isinstance(value, StringValue):
                return NumberValue(float(int(float(value.value))))
            if isinstance(value, NilValue):
                return NumberValue(0.0)
            return NumberValue(0.0)

        if name == "float":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"float expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if isinstance(value, NumberValue):
                return NumberValue(float(value.value))
            if isinstance(value, BoolValue):
                return NumberValue(1.0 if value.value else 0.0)
            if isinstance(value, StringValue):
                return NumberValue(float(value.value))
            if isinstance(value, NilValue):
                return NumberValue(0.0)
            return NumberValue(0.0)

        if name == "str":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"str expects exactly 1 argument, got {len(args)}")
            return StringValue(self._stringify(args[0]))

        if name == "bool":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"bool expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if isinstance(value, NumberValue):
                return BoolValue(value.value != 0.0)
            if isinstance(value, BoolValue):
                return BoolValue(value.value)
            if isinstance(value, StringValue):
                return BoolValue(len(value.value) > 0)
            if isinstance(value, NilValue):
                return BoolValue(False)
            return BoolValue(False)

        if name == "abs":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 1:
                raise Exception(f"abs expects exactly 1 argument, got {len(args)}")
            value = args[0]
            if not isinstance(value, NumberValue):
                raise Exception(f"abs expects a number, got {type(value).__name__}")
            return NumberValue(abs(value.value))

        if name == "min":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 2:
                raise Exception(f"min expects exactly 2 arguments, got {len(args)}")
            left, right = args[0], args[1]
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value if left.value < right.value else right.value)
            if isinstance(left, StringValue) and isinstance(right, StringValue):
                return left if left.value < right.value else right
            raise Exception(f"min requires two numbers or two strings")

        if name == "max":
            args = [self.evaluate(a) for a in call.arguments]
            if len(args) != 2:
                raise Exception(f"max expects exactly 2 arguments, got {len(args)}")
            left, right = args[0], args[1]
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value if left.value > right.value else right.value)
            if isinstance(left, StringValue) and isinstance(right, StringValue):
                return left if left.value > right.value else right
            raise Exception(f"max requires two numbers or two strings")

        raise Exception(f"Undefined function '{name}'")

    @staticmethod
    def _stringify(value: Value) -> str:
        if isinstance(value, NumberValue):
            return str(value.value)
        if isinstance(value, BoolValue):
            return "true" if value.value else "false"
        if isinstance(value, StringValue):
            return value.value
        if isinstance(value, NilValue):
            return "nil"
        return str(value)

    def _literal_to_value(self, value: Any) -> Value:
        if value is None:
            return NilValue()
        elif isinstance(value, bool):
            return BoolValue(value)
        elif isinstance(value, (int, float)):
            return NumberValue(float(value))
        elif isinstance(value, str):
            return StringValue(value)
        return NilValue()

    def _binary_op(self, op: Token, left: Value, right: Value) -> Value:
        if op.kind == TokenKind.PLUS:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value + right.value)
            if isinstance(left, StringValue) and isinstance(right, StringValue):
                return StringValue(left.value + right.value)

        elif op.kind == TokenKind.MINUS:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value - right.value)

        elif op.kind == TokenKind.STAR:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value * right.value)

        elif op.kind == TokenKind.SLASH:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return NumberValue(left.value / right.value)

        elif op.kind == TokenKind.EQUAL:
            return BoolValue(left.equals(right))

        elif op.kind == TokenKind.NOT_EQUAL:
            return BoolValue(not left.equals(right))

        elif op.kind == TokenKind.LESS:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return BoolValue(left.value < right.value)

        elif op.kind == TokenKind.LESS_EQUAL:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return BoolValue(left.value <= right.value)

        elif op.kind == TokenKind.GREATER:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return BoolValue(left.value > right.value)

        elif op.kind == TokenKind.GREATER_EQUAL:
            if isinstance(left, NumberValue) and isinstance(right, NumberValue):
                return BoolValue(left.value >= right.value)

        raise Exception(f"Invalid binary operation: {op.lexeme}")

    def _unary_op(self, op: Token, right: Value) -> Value:
        if op.kind == TokenKind.MINUS:
            if isinstance(right, NumberValue):
                return NumberValue(-right.value)

        elif op.kind == TokenKind.BANG:
            return BoolValue(not self._is_truthy(right))

        raise Exception(f"Invalid unary operation: {op.lexeme}")

    def _is_truthy(self, value: Value) -> bool:
        if isinstance(value, BoolValue):
            return value.value
        if isinstance(value, NilValue):
            return False
        return True


# =============================================================================
# Main Entry Point
# =============================================================================

def run(source: str) -> Any:
    """Run Omni source code and return the result."""
    # Lex
    lexer = Lexer(source)
    tokens = lexer.lex()

    # Parse
    parser = Parser(tokens)
    expr = parser.parse()

    # Interpret
    interpreter = Interpreter()
    value = interpreter.interpret(expr)

    return value


def main():
    if len(sys.argv) < 2:
        print("Usage: python interpret.py <source-file>", file=sys.stderr)
        sys.exit(1)

    with open(sys.argv[1], 'r') as f:
        source = f.read()

    try:
        result = run(source)
        if isinstance(result, NumberValue):
            print(result.value)
        elif isinstance(result, BoolValue):
            print("true" if result.value else "false")
        elif isinstance(result, StringValue):
            print(result.value)
        else:
            print("nil")
    except Exception as e:
        print(f"Runtime error: {e}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()