//! IR text parser: converts Stage 1's `omni_quad_v1` output into Omni AST
//! statements. This enables Stage 0 (the Rust omni-compile) to compile Stage
//! 1's IR text into object files and executables, completing the bootstrap
//! chain for Stage-2→Stage-3 executable bit-identity verification.
//!
#![allow(clippy::manual_strip)]
//! IR format (produced by Stage 1's `generate_code`):
//!   omni_quad_v1\n
//!   MODULE(
//!     FN(name,param1,param2,...)
//!     BLOCK(stmt1\n  stmt2\n  ...)
//!     FN(name,param)
//!     BLOCK(...)
//!     stmt1
//!     stmt2
//!   )
//!
//! Statements: LET(name,expr) | RETURN(expr) | EXPR(expr)
//!             | WHILE(cond,body) | IF(cond,then,else)
//! Expressions: IDENT(name) | INT(n) | FLOAT(n) | STRING(text)
//!            | BOOL(true|false) | BINOP(op,l,r) | UNARO(op,e)
//!            | CALL(name,arg,...) | PAREN(e)

use crate::{Expr, Location, Stmt, Token};

/// Error type for IR parsing
#[derive(Debug, Clone, PartialEq)]
pub struct IrError {
    pub message: String,
}

/// Stage 1's code generator can emit IR with unbalanced parens due to bugs in
/// its `parse_call_args` function. Two variants occur:
///
///   `STRING(()),BLOCK(`   — missing CALL close  →  `STRING(())) ,BLOCK(`
///   `STRING())),BLOCK(`   — extra CALL close   →  `STRING()) ,BLOCK(`
///
/// This pre-processor restores the correct structure so `find_top_level_comma`
/// can locate IF's cond/then separator at depth 1.
fn fix_ir_string_parens(text: &str) -> String {
    let stmt_starts = ["BLOCK(", "LET(", "IF(", "WHILE(", "RETURN(", "EXPR("];
    let mut result = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Pattern A: STRING(()),STATEMENT( — add missing CALL close paren.
        if i + 11 <= chars.len()
            && chars[i..i + 11] == ['S', 'T', 'R', 'I', 'N', 'G', '(', '(', ')', ')', ',']
        {
            let after = i + 11;
            let is_stmt = stmt_starts
                .iter()
                .any(|s| chars[after..].starts_with(s.chars().collect::<Vec<_>>().as_slice()));
            if is_stmt {
                result.push_str("STRING(())) ,");
                i += 11;
                continue;
            }
        }
        // Pattern B: STRING())),STATEMENT( — remove extra CALL close paren.
        if i + 11 <= chars.len()
            && chars[i..i + 11] == ['S', 'T', 'R', 'I', 'N', 'G', '(', ')', ')', ')', ',']
        {
            let after = i + 11;
            let is_stmt = stmt_starts
                .iter()
                .any(|s| chars[after..].starts_with(s.chars().collect::<Vec<_>>().as_slice()));
            if is_stmt {
                result.push_str("STRING()) ,");
                i += 11;
                continue;
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Parse `omni_quad_v1` IR text into a vector of top-level statements.
pub fn parse_ir(text: &str) -> Result<Vec<Stmt>, IrError> {
    let text = text.strip_prefix("omni_quad_v1\n").ok_or_else(|| IrError {
        message: "missing omni_quad_v1 header".to_string(),
    })?;

    if !text.starts_with("MODULE(") {
        return Err(IrError {
            message: "expected MODULE( after header".to_string(),
        });
    }

    let inner = &text[7..]; // skip "MODULE("

    // Find matching closing paren for MODULE. Stage 1 can emit unbalanced
    // parens, so fall back to the last ')' if depth-based matching fails.
    let content = find_matching_paren_content(inner)?;

    // Fix Stage 1's unbalanced parens AFTER extracting MODULE content,
    // so fix_ir_string_parens doesn't affect MODULE boundary detection.
    let content = fix_ir_string_parens(content);

    // Split content into top-level items using indentation-based grouping:
    // non-indented lines start new items (FN headers, BLOCK bodies, statements),
    // indented lines are continuations of the previous BLOCK body.
    let items = split_module_items(&content);

    let mut stmts = Vec::new();
    let mut i = 0;
    while i < items.len() {
        let item = items[i].trim();
        if item.is_empty() {
            i += 1;
            continue;
        }
        // Skip MODULE's closing paren if it appears as a separate item.
        if item == ")" {
            i += 1;
            continue;
        }
        if item.starts_with("FN(") {
            // Function: FN(name,params)\n<body>
            // Collect lines until we hit another FN( or end of items
            let fn_text = collect_function(&items, &mut i)?;
            let fn_stmt = parse_function(&fn_text)?;
            stmts.push(fn_stmt);
        } else {
            let stmt = parse_statement(item)?;
            stmts.push(stmt);
            i += 1;
        }
    }

    Ok(stmts)
}

/// Split MODULE content into top-level items using indentation-based grouping.
/// Non-indented lines start new items; indented lines are continuations of
/// the previous item (typically a BLOCK body). This is more robust than
/// depth-based splitting when Stage 1 emits unbalanced parens.
///
/// Additionally, if a line contains `FN(` at a non-start position (which can
/// happen when Stage 1 emits a function definition on the same line as the
/// previous block's closing parens), we split there so the function
/// definition becomes its own item.
fn split_module_items(s: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut current: Option<String> = None;

    for line in s.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let is_indented = line.starts_with(' ');

        if !is_indented {
            // Non-indented line: potentially a new MODULE-level item.
            // Check if this line contains FN( at the start of a function def
            let fn_start = trimmed.find("FN(");
            match fn_start {
                Some(0) => {
                    // Line starts with FN( - new item.
                    if let Some(item) = current.take() {
                        items.push(item);
                    }
                    current = Some(line.to_string());
                }
                Some(fn_pos) => {
                    // FN( appears in the middle - split here.
                    if let Some(item) = current.take() {
                        items.push(item);
                    }
                    current = Some(trimmed[fn_pos..].to_string());
                }
                None => {
                    // Regular new item.
                    if let Some(item) = current.take() {
                        items.push(item);
                    }
                    current = Some(line.to_string());
                }
            }
        } else {
            // Indented line: continuation of previous item.
            // But if it contains FN(, treat the FN(...) part as a new item
            // (Stage 1 sometimes puts FN( on the same line as a BLOCK close).
            let fn_start = trimmed.find("FN(");
            if let Some(fn_pos) = fn_start {
                // Push current item first
                if let Some(item) = current.take() {
                    items.push(item);
                }
                // Start new item from FN(
                current = Some(trimmed[fn_pos..].to_string());
            } else if let Some(item) = current.as_mut() {
                item.push('\n');
                item.push_str(line);
            } else {
                current = Some(line.to_string());
            }
        }
    }

    if let Some(item) = current {
        items.push(item);
    }

    items
}

/// Find the content inside matching parens, starting right after an opening paren.
/// Stage 1 can emit unbalanced parens, so MODULE's close is simply the last ')'.
fn find_matching_paren_content(s: &str) -> Result<&str, IrError> {
    let close_pos = s.rfind(')').ok_or_else(|| IrError {
        message: "unmatched parenthesis in MODULE".to_string(),
    })?;
    Ok(&s[..close_pos])
}

/// Collect a function definition: FN(...) header line + optional BLOCK(...) body line.
fn collect_function(items: &[String], index: &mut usize) -> Result<String, IrError> {
    let header = items[*index].clone();
    *index += 1;
    let mut lines = vec![header];
    if *index < items.len() {
        let next = items[*index].trim();
        if next.starts_with("BLOCK(") {
            lines.push(items[*index].clone());
            *index += 1;
        }
    }
    Ok(lines.join("\n"))
}

/// Parse a function definition: `FN(name,param1,param2,...)\n<body>`
fn parse_function(text: &str) -> Result<Stmt, IrError> {
    // Find the header line (up to first newline)
    let newline_pos = text.find('\n').unwrap_or(text.len());
    let header = &text[..newline_pos];
    let body = if newline_pos < text.len() {
        &text[newline_pos + 1..]
    } else {
        ""
    };

    // header = "FN(name,param1,param2,...)"
    if !header.starts_with("FN(") || !header.ends_with(')') {
        return Err(IrError {
            message: format!("invalid function header: {header}"),
        });
    }
    let inner = &header[3..header.len() - 1];
    let parts: Vec<&str> = inner.splitn(2, ',').collect();
    let name = parts[0].trim().to_string();
    let params = if parts.len() > 1 {
        split_top_level_commas(parts[1], 0)
            .iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect()
    } else {
        Vec::new()
    };

    // Parse body: either BLOCK(...) or a sequence of statements
    let body = body.trim();
    let block_stmts = if body.starts_with("BLOCK(") && body.ends_with(')') {
        let block_inner = &body[6..body.len() - 1];
        parse_block_stmts(block_inner)?
    } else {
        // Single statement body
        vec![parse_statement(body)?]
    };

    Ok(Stmt::Fn {
        name,
        params,
        body: block_stmts,
    })
}

/// Parse block contents: `stmt1\n  stmt2\n  ...`
/// Statements are split by newlines. Stage 1's unbalanced parens can split
/// multi-line statements across lines, so we merge lines until each statement
/// parses successfully.
/// Parse block contents: `stmt1\n  stmt2\n  ...`
/// Statements are split by newlines at paren depth 0. Stage 1's unbalanced
/// parens can split multi-line statements across depth-0 newlines, so we
/// merge lines until each statement parses successfully.
/// Parse block contents: `stmt1\n  stmt2\n  ...`
/// Statements are split by newlines at paren depth 0. Stage 1's unbalanced
/// parens can split multi-line statements across depth-0 newlines, so we
/// merge lines until each statement parses successfully.
fn parse_block_stmts(s: &str) -> Result<Vec<Stmt>, IrError> {
    let mut stmts = Vec::new();
    let lines = split_newlines_at_depth(s, 0);
    let mut i = 0;
    while i < lines.len() {
        let mut acc = lines[i].trim().to_string();
        // Strip leading indentation
        if let Some(rest) = acc.strip_prefix("  ") {
            acc = rest.to_string();
        }
        if acc.is_empty() {
            i += 1;
            continue;
        }
        // Stage 1's code generator can emit FN definitions inside BLOCK bodies.
        if acc.starts_with("FN(") {
            let fn_stmt = parse_function(&acc)?;
            stmts.push(fn_stmt);
            i += 1;
            continue;
        }
        // Merge lines until the statement parses. Stage 1's unbalanced parens
        // can split multi-line statements across depth-0 newlines.
        let mut j = i;
        while j + 1 < lines.len() && parse_statement(&acc).is_err() {
            j += 1;
            let mut next = lines[j].trim().to_string();
            if let Some(rest) = next.strip_prefix("  ") {
                next = rest.to_string();
            }
            acc = format!("{}\n{}", acc, next);
        }
        let stmt = parse_statement(&acc)?;
        stmts.push(stmt);
        i = j + 1;
    }
    Ok(stmts)
}

/// Balance parentheses by appending missing ')' characters.
/// Stage 1's code generator can emit statements with unbalanced parens;
/// this ensures we don't fail on missing closing parens.
///
/// Under Stage 1's transport escaping every paren that belongs to a STRING
/// value is backslash-escaped, so any *unescaped* paren is structural; quote
/// state therefore does not need to be tracked here.
fn balance_parens(s: &str) -> String {
    let mut depth: i32 = 0;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    if depth > 0 {
        format!("{}{}", s, ")".repeat(depth as usize))
    } else {
        s.to_string()
    }
}

/// Parse a single statement.
fn parse_statement(s: &str) -> Result<Stmt, IrError> {
    let s = s.trim();

    // Stage 1 can emit statements with missing closing parens due to unbalanced
    // codegen. Balance parens by appending missing ')' characters.
    let s = balance_parens(s);

    if s.starts_with("LET(") && s.ends_with(')') {
        let inner = &s[4..s.len() - 1];
        let comma = find_top_level_comma(inner, 1).ok_or_else(|| IrError {
            message: format!("invalid LET: {s}"),
        })?;
        let name = inner[..comma].trim().to_string();
        let expr = parse_expression(&inner[comma + 1..])?;
        Ok(Stmt::Let {
            name,
            ty: None,
            initializer: Some(expr),
        })
    } else if s.starts_with("RETURN(") && s.ends_with(')') {
        let inner = &s[7..s.len() - 1];
        let expr = parse_expression(inner)?;
        Ok(Stmt::Return(Some(expr)))
    } else if s.starts_with("EXPR(") && s.ends_with(')') {
        let inner = &s[5..s.len() - 1];
        let expr = parse_expression(inner)?;
        Ok(Stmt::Expr(expr))
    } else if s.starts_with("WHILE(") {
        // WHILE(cond,body)
        let inner = &s[6..];
        let comma = find_top_level_comma(inner, 1).ok_or_else(|| IrError {
            message: format!("invalid WHILE: {s}"),
        })?;
        let cond = parse_expression(&inner[..comma])?;
        let body_str = &inner[comma + 1..];
        let body = if body_str.starts_with("BLOCK(") && body_str.ends_with(')') {
            parse_block_stmts(&body_str[6..body_str.len() - 1])?
        } else {
            vec![parse_statement(body_str)?]
        };
        Ok(Stmt::While {
            condition: cond,
            body,
        })
    } else if s.starts_with("IF(") {
        // IF(cond,then[,else]) — else is optional (Stage 1 omits it when absent)
        //
        // Stage 1 can emit an extra `)` that closes IF early (e.g. after a
        // `STRING()` argument), putting IF's cond/then comma at depth 0
        // instead of depth 1. Try depth 1 first, then depth 0 as fallback.
        let inner = &s[3..];
        let (comma1, if_depth) = find_top_level_comma(inner, 1)
            .map(|c| (c, 1u32))
            .or_else(|| find_top_level_comma(inner, 0).map(|c| (c, 0u32)))
            .ok_or_else(|| IrError {
                message: format!("invalid IF (no comma1): {s}"),
            })?;
        let cond = parse_expression(&inner[..comma1])?;
        let after1 = &inner[comma1 + 1..];

        let (then_branch, else_branch) = match find_top_level_comma(after1, if_depth) {
            Some(comma2) => {
                let then_str = &after1[..comma2];
                let else_str = &after1[comma2 + 1..];
                let then_block = if then_str.starts_with("BLOCK(") && then_str.ends_with(')') {
                    parse_block_stmts(&then_str[6..then_str.len() - 1])?
                } else {
                    vec![parse_statement(then_str)?]
                };
                let else_block = if else_str.starts_with("BLOCK(") && else_str.ends_with(')') {
                    parse_block_stmts(&else_str[6..else_str.len() - 1])?
                } else {
                    vec![parse_statement(else_str)?]
                };
                (then_block, Some(else_block))
            }
            None => {
                let then_block = if after1.starts_with("BLOCK(") && after1.ends_with(')') {
                    parse_block_stmts(&after1[6..after1.len() - 1])?
                } else {
                    vec![parse_statement(after1)?]
                };
                (then_block, None)
            }
        };

        Ok(Stmt::If {
            condition: cond,
            then_branch,
            else_branch,
        })
    } else {
        Err(IrError {
            message: format!("unknown statement: {s}"),
        })
    }
}

/// Parse an expression. The input string may contain trailing characters
/// after the expression's closing paren (from the enclosing construct).
/// Only the expression itself is consumed.
fn parse_expression(s: &str) -> Result<Expr, IrError> {
    let s = s.trim();

    if s.starts_with("IDENT(") {
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid IDENT: {s}"),
        })?;
        let name = &inner[..end];
        Ok(Expr::Variable(name.to_string()))
    } else if s.starts_with("INT(") {
        let inner = &s[4..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid INT: {s}"),
        })?;
        let num_str = &inner[..end];
        let n: f64 = num_str.trim().parse().map_err(|e| IrError {
            message: format!("invalid INT: {:?} (error: {e})", num_str),
        })?;
        Ok(Expr::Number(n))
    } else if s.starts_with("FLOAT(") {
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid FLOAT: {s}"),
        })?;
        let num_str = &inner[..end];
        let n: f64 = num_str.trim().parse().map_err(|e| IrError {
            message: format!("invalid FLOAT: {:?} (error: {e})", num_str),
        })?;
        Ok(Expr::Number(n))
    } else if s.starts_with("STRING(") {
        let inner = &s[7..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid STRING: {s}"),
        })?;
        let raw = transport_unescape(&inner[..end])?;
        let text = unescape_string(&raw)?;
        Ok(Expr::String(text))
    } else if s.starts_with("BOOL(") {
        let inner = &s[5..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid BOOL: {s}"),
        })?;
        let b = &inner[..end];
        match b {
            "true" => Ok(Expr::Boolean(true)),
            "false" => Ok(Expr::Boolean(false)),
            _ => Err(IrError {
                message: format!("invalid BOOL: {b}"),
            }),
        }
    } else if s.starts_with("BINOP(") {
        // BINOP(op,left,right)
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid BINOP: {s}"),
        })?;
        let full_inner = &inner[..end];
        let op_end = find_top_level_comma(full_inner, 1).ok_or_else(|| IrError {
            message: format!("invalid BINOP (no op comma): {s}"),
        })?;
        let op = full_inner[..op_end].trim().to_string();
        let after_op = &full_inner[op_end + 1..];
        let comma2 = find_top_level_comma(after_op, 1).ok_or_else(|| IrError {
            message: format!("invalid BINOP (no arg comma): {s}"),
        })?;
        let left = parse_expression(&after_op[..comma2])?;
        let right = parse_expression(&after_op[comma2 + 1..])?;
        let op_token = match op.as_str() {
            "+" => Token::Plus,
            "-" => Token::Minus,
            "*" => Token::Star,
            "/" => Token::Slashes,
            "%" => Token::Percent,
            "==" => Token::EqualEqual,
            "!=" => Token::BangEqual,
            "<" => Token::Less,
            "<=" => Token::LessEqual,
            ">" => Token::Greater,
            ">=" => Token::GreaterEqual,
            "&&" => Token::LogicalAnd,
            "||" => Token::LogicalOr,
            _ => {
                return Err(IrError {
                    message: format!("unknown BINOP operator: {op}"),
                })
            }
        };
        Ok(Expr::Binary {
            left: Box::new(left),
            op: op_token,
            right: Box::new(right),
            location: Location {
                start: 0,
                end: 0,
                line: 0,
                column: 0,
            },
        })
    } else if s.starts_with("UNARO(") {
        // UNARO(op,expr)
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid UNARO: {s}"),
        })?;
        let full_inner = &inner[..end];
        let comma = find_top_level_comma(full_inner, 1).ok_or_else(|| IrError {
            message: format!("invalid UNARO: {s}"),
        })?;
        let op = full_inner[..comma].trim().to_string();
        let expr = parse_expression(&full_inner[comma + 1..])?;
        let op_token = match op.as_str() {
            "!" => Token::Bang,
            "-" => Token::Minus,
            _ => {
                return Err(IrError {
                    message: format!("unknown UNARO operator: {op}"),
                })
            }
        };
        Ok(Expr::Unary {
            op: op_token,
            expr: Box::new(expr),
        })
    } else if s.starts_with("UNARY(") {
        // UNARY(op,expr) — Stage 1 emits this instead of UNARO
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid UNARY: {s}"),
        })?;
        let full_inner = &inner[..end];
        let comma = find_top_level_comma(full_inner, 1).ok_or_else(|| IrError {
            message: format!("invalid UNARY: {s}"),
        })?;
        let op = full_inner[..comma].trim().to_string();
        let expr = parse_expression(&full_inner[comma + 1..])?;
        let op_token = match op.as_str() {
            "!" => Token::Bang,
            "-" => Token::Minus,
            _ => {
                return Err(IrError {
                    message: format!("unknown UNARY operator: {op}"),
                })
            }
        };
        Ok(Expr::Unary {
            op: op_token,
            expr: Box::new(expr),
        })
    } else if s.starts_with("CALL(") {
        // CALL(name,arg1,arg2,...)
        let inner = &s[5..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid CALL: {s}"),
        })?;
        let full_inner = &inner[..end];
        let comma = find_top_level_comma(full_inner, 1).ok_or_else(|| IrError {
            message: format!("invalid CALL (no arg comma): {s}"),
        })?;
        let callee_name = full_inner[..comma].trim().to_string();
        let args_str = &full_inner[comma + 1..];
        let arg_strings = split_top_level_commas(args_str, 1);
        let mut arguments = Vec::new();
        for arg_str in arg_strings {
            let trimmed = arg_str.trim();
            if trimmed.is_empty() {
                continue;
            }
            arguments.push(parse_expression(trimmed)?);
        }
        if callee_name == "str_concat" && arguments.len() == 1 {
            if let Expr::String(s) = &arguments[0] {
                let s = s.clone();
                let split_args = split_top_level_commas(&s, 0);
                if split_args.len() > 1 {
                    arguments = Vec::new();
                    for arg_str in split_args {
                        let trimmed = arg_str.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if let Ok(expr) = parse_expression(trimmed) {
                            arguments.push(expr);
                        }
                    }
                }
            }
        }
        Ok(Expr::Call {
            callee: Box::new(Expr::Variable(callee_name)),
            arguments,
        })
    } else if s.starts_with("PAREN(") {
        let inner = &s[6..];
        let end = find_matching_paren_idx(inner).ok_or_else(|| IrError {
            message: format!("invalid PAREN: {s}"),
        })?;
        parse_expression(&inner[..end])
    } else {
        Err(IrError {
            message: format!("unknown expression: {s}"),
        })
    }
}

/// Find the index of the matching closing paren.
/// Assumes the opening paren has already been consumed (depth starts at 1).
fn find_matching_paren_idx(s: &str) -> Option<usize> {
    let mut depth: u32 = 1;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            // Transport escape: the next char is literal, never structural.
            i += 2;
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    // If we never reached depth 0 (unbalanced parens from Stage 1 codegen),
    // fall back to the last ')' in the string.
    s.rfind(')')
}

/// Split content by newlines at a specific paren depth.
/// Used to split BLOCK contents (depth 2+) inside `parse_block_stmts`.
/// Parens are balanced within individual statements inside BLOCK bodies,
/// so depth-based splitting works correctly here.
fn split_newlines_at_depth(s: &str, target_depth: u32) -> Vec<String> {
    let mut items = Vec::new();
    let mut start = 0;
    let mut depth: u32 = 0;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
            }
            '\\' => {
                if i + 1 < chars.len() {
                    i += 1;
                }
            }
            '\n' if depth == target_depth => {
                items.push(s[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if start < chars.len() {
        items.push(s[start..].to_string());
    }
    items
}

/// Find the first top-level comma (not inside parens), starting at given depth.
fn find_top_level_comma(s: &str, start_depth: u32) -> Option<usize> {
    let mut depth: u32 = start_depth;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
            }
            ',' if depth == start_depth => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Split by top-level commas, starting at given depth.
fn split_top_level_commas(s: &str, start_depth: u32) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut depth: u32 = start_depth;
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
            }
            ',' if depth == start_depth => {
                result.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    result.push(&s[start..]);
    result
}

/// Reverse Stage 1's transport escaping of STRING contents.
///
/// Stage 1's `escape_ir` doubles every backslash and prefixes the structural
/// characters `(`, `)`, `,` with a backslash so they cannot be confused with
/// IR delimiters. This restores the raw string-literal interior, which is
/// then passed to [`unescape_string`] for Omni-level escape processing.
fn transport_unescape(s: &str) -> Result<String, IrError> {
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            match chars[i + 1] {
                '\\' => result.push('\\'),
                '(' => result.push('('),
                ')' => result.push(')'),
                ',' => result.push(','),
                // Not a transport escape: preserve both bytes so Omni
                // unescaping (e.g. \n, \t, \") still sees the original escape.
                other => {
                    result.push('\\');
                    result.push(other);
                }
            }
            i += 2;
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    Ok(result)
}

/// Unescape a string literal (handle \\n, \\t, \\\\, \\").
fn unescape_string(s: &str) -> Result<String, IrError> {
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            match chars[i + 1] {
                'n' => result.push('\n'),
                't' => result.push('\t'),
                'r' => result.push('\r'),
                '\\' => result.push('\\'),
                '"' => result.push('"'),
                c => result.push(c),
            }
            i += 2;
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    Ok(result)
}

/// Compile IR text to object file bytes using the full pipeline.
pub fn compile_ir(
    source: &[u8],
    target: Option<target_lexicon::Triple>,
    export_main: bool,
    profile: bool,
) -> Result<Vec<u8>, crate::CompilerError> {
    let source = String::from_utf8_lossy(source);
    let stmts = parse_ir(source.as_ref()).map_err(|e| crate::CompilerError {
        message: format!("IR parse: {}", e.message),
    })?;

    let mut tc = crate::TypeChecker::new();
    for stmt in &stmts {
        tc.check_statement(stmt);
    }
    if tc.has_errors() {
        return Err(crate::CompilerError {
            message: format!("type errors: {:?}", tc.errors()),
        });
    }

    let builder = crate::mir::MirBuilder::new();
    let mut module = builder.build(&stmts).map_err(|e| crate::CompilerError {
        message: format!("MIR lowering: {e}"),
    })?;

    crate::mir::verify(&module).map_err(|e| crate::CompilerError {
        message: format!("MIR verify (pre-opt): {e}"),
    })?;

    crate::mir::optimize(&mut module).map_err(|e| crate::CompilerError {
        message: format!("optimize: {e}"),
    })?;

    crate::mir::verify(&module).map_err(|e| crate::CompilerError {
        message: format!("MIR verify (post-opt): {e}"),
    })?;
    if profile {
        crate::profiling::instrument(&mut module);
    }

    let cg = match target {
        Some(triple) => crate::codegen::Codegen::new_for_target(triple),
        None => crate::codegen::Codegen::new(),
    }?;
    let product = cg.compile_module(&module, export_main)?;
    product.emit().map_err(|e| crate::CompilerError {
        message: format!("object emission: {e}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_call() {
        let ir = "omni_quad_v1\nMODULE(FN(f,x)\nBLOCK(LET(y,CALL(str_slice,IDENT(x),FLOAT(1.0))))\nRETURN(IDENT(y)))\n";
        match parse_ir(ir) {
            Ok(stmts) => {
                println!("Parsed {} statements OK", stmts.len());
                for s in &stmts {
                    println!("  stmt: {:?}", s);
                }
            }
            Err(e) => panic!("Parse error: {}", e.message),
        }
    }

    #[test]
    fn test_parse_binop_call() {
        let ir = "omni_quad_v1\nMODULE(FN(f,x)\nBLOCK(LET(y,CALL(str_slice,IDENT(x),BINOP(+,IDENT(i),FLOAT(1.0)))))\n)\n";
        match parse_ir(ir) {
            Ok(stmts) => {
                println!("Binop call parsed {} statements OK", stmts.len());
            }
            Err(e) => panic!("Parse error: {}", e.message),
        }
    }

    #[test]
    fn test_parse_multiline_while_with_nested_binop_call() {
        // Mirrors Stage 1 IR: a WHILE whose BLOCK body spans multiple lines,
        // containing a CALL with a nested BINOP argument.
        let ir = "omni_quad_v1\n\
MODULE(\n\
FN(f,x,i)\n\
BLOCK(WHILE(BINOP(<,IDENT(x),IDENT(i)),BLOCK(LET(y,CALL(str_slice,IDENT(x),IDENT(i),BINOP(+,IDENT(i),FLOAT(1.0)))))))\n\
)\n";
        match parse_ir(ir) {
            Ok(stmts) => {
                assert_eq!(stmts.len(), 1);
                match &stmts[0] {
                    Stmt::Fn { name, body, .. } => {
                        assert_eq!(name, "f");
                        assert_eq!(body.len(), 1);
                    }
                    _ => panic!("expected Fn stmt, got {:?}", stmts[0]),
                }
            }
            Err(e) => panic!("Parse error: {}", e.message),
        }
    }

    #[test]
    fn test_find_comma_after_string_parens() {
        let inner = "CALL(str_contains,IDENT(op_val),STRING(())) ,BLOCK(LET(x,IDENT(y)))";
        let comma = find_top_level_comma(inner, 1);
        assert!(comma.is_some());
    }

    #[test]
    fn test_debug_real_ir_parse() {
        // Debug aid over a generated artifact (not committed). Skip cleanly
        // in fresh checkouts instead of failing the suite.
        let path = "../../target/stage2_ir.txt";
        if !std::path::Path::new(path).exists() {
            eprintln!("skipping: {path} not present (generated artifact)");
            return;
        }
        let text = std::fs::read_to_string(path).unwrap();
        match parse_ir(&text) {
            Ok(stmts) => {
                println!("Total stmts: {}", stmts.len());
                let mut fn_count = 0;
                let mut other_count = 0;
                for s in &stmts {
                    match s {
                        Stmt::Fn { .. } => fn_count += 1,
                        _ => other_count += 1,
                    }
                }
                println!("Fns: {}, Others: {}", fn_count, other_count);
            }
            Err(e) => println!("Parse error: {}", e.message),
        }
    }

    #[test]
    fn test_transport_escaped_string_with_structural_chars() {
        // Stage 1 escape_ir output for source literal "a)(,b":
        // raw interior a)(,b -> a\)\(\,b
        let ir = "omni_quad_v1\nMODULE(EXPR(CALL(print,STRING(a\\)\\(\\,b))))\n";
        let stmts = parse_ir(ir).expect("escaped IR must parse");
        assert_eq!(stmts.len(), 1);
        match &stmts[0] {
            Stmt::Expr(Expr::Call { arguments, .. }) => match &arguments[0] {
                Expr::String(s) => assert_eq!(s, "a)(,b"),
                other => panic!("expected string arg, got {other:?}"),
            },
            other => panic!("expected print call expr, got {other:?}"),
        }
    }

    #[test]
    fn test_transport_escaped_backslash_then_omni_newline() {
        // Source literal "a\nb": raw interior is a,\,n,b. Stage 1 doubles the
        // backslash for transport: IR bytes a,\\,n,b (Rust: a\\\\nb).
        let ir = "omni_quad_v1\nMODULE(EXPR(CALL(print,STRING(a\\\\nb))))\n";
        let stmts = parse_ir(ir).expect("escaped newline IR must parse");
        match &stmts[0] {
            Stmt::Expr(Expr::Call { arguments, .. }) => match &arguments[0] {
                Expr::String(s) => assert_eq!(s, "a\nb"),
                other => panic!("expected string arg, got {other:?}"),
            },
            other => panic!("expected print call expr, got {other:?}"),
        }
    }
}
