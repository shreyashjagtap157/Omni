//! Mid-level IR (MIR) for the Omni compiler
//!
//! Three-address code representation with basic block structure.
//! MIR is the bridge between typed AST and low-level IR.

use crate::{Expr, Stmt, Type, Token, Location};
use std::collections::HashMap;

/// MIR Value
#[derive(Debug, Clone)]
pub enum Value {
    /// Immediate value
    Immediate(Immediate),
    /// Virtual register
    Register(usize),
    /// Memory location
    Stack(i32),
}

/// Immediate values that can be embedded in instructions
#[derive(Debug, Clone)]
pub enum Immediate {
    I64(i64),
    I32(i32),
    F64(f64),
    F32(f32),
    Bool(bool),
    Label(String),
    Offset(i32),
}

/// MIR Instruction
#[derive(Debug, Clone)]
pub enum Inst {
    // Arithmetic
    Add { dst: Value, lhs: Value, rhs: Value },
    Sub { dst: Value, lhs: Value, rhs: Value },
    Mul { dst: Value, lhs: Value, rhs: Value },
    Div { dst: Value, lhs: Value, rhs: Value },
    Mod { dst: Value, lhs: Value, rhs: Value },

    // Comparisons
    Eq { dst: Value, lhs: Value, rhs: Value },
    Ne { dst: Value, lhs: Value, rhs: Value },
    Lt { dst: Value, lhs: Value, rhs: Value },
    Le { dst: Value, lhs: Value, rhs: Value },
    Gt { dst: Value, lhs: Value, rhs: Value },
    Ge { dst: Value, lhs: Value, rhs: Value },

    // Unary
    Neg { dst: Value, src: Value },
    Not { dst: Value, src: Value },

    // Load/Store
    Load { dst: Value, src: Value, offset: i32 },
    Store { dst: Value, offset: i32, src: Value },

    // Control flow
    Jump { target: Immediate },
    JumpIfFalse { cond: Value, target: Immediate },
    JumpIfTrue { cond: Value, target: Immediate },

    // Function calls
    Call { dst: Value, func: String, args: Vec<Value> },
    Return { value: Option<Value> },

    // Variable handling
    Bind { name: String, src: Value },
    LoadLocal { dst: Value, name: String, offset: i32 },

    // Constants
    Const { dst: Value, imm: Immediate },

    // Phi nodes for SSA
    Phi { dst: Value, sources: Vec<(Value, String)> }, // (value, block_id)
}

/// Basic Block in SSA form
#[derive(Debug, Clone)]
pub struct Block {
    pub id: String,
    pub insts: Vec<Inst>,
    pub terminator: Option<Terminator>,
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Jump { target: String },
    JumpIf { cond: Value, then_target: String, else_target: String },
    Return { value: Option<Value> },
    Unreachable,
}

/// MIR Module
#[derive(Debug, Clone)]
pub struct MirModule {
    pub blocks: HashMap<String, Block>,
    pub entry: String,
    pub globals: Vec<(String, Type)>,
}

/// MIR Builder
pub struct MirBuilder {
    blocks: HashMap<String, Block>,
    current_block: Option<String>,
    current_insts: Vec<Inst>,
    vars: HashMap<String, Value>,
    block_ids: usize,
}

impl MirBuilder {
    pub fn new() -> Self {
        MirBuilder {
            blocks: HashMap::new(),
            current_block: None,
            current_insts: Vec::new(),
            vars: HashMap::new(),
            block_ids: 0,
        }
    }

    pub fn build(mut self, stmts: &[Stmt]) -> Result<MirModule, String> {
        let entry_block = format!("entry{}", self.block_ids);
        self.block_ids += 1;
        self.current_block = Some(entry_block.clone());

        for stmt in stmts {
            self.emit_stmt(stmt)?;
        }

        // Create final block
        if let Some(block_id) = &self.current_block {
            let block = Block {
                id: block_id.clone(),
                insts: std::mem::take(&mut self.current_insts),
                terminator: Some(Terminator::Return { value: None }),
            };
            self.blocks.insert(block_id.clone(), block);
        }

        Ok(MirModule {
            blocks: self.blocks,
            entry: entry_block,
            globals: Vec::new(),
        })
    }

    fn emit_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Expr(expr) => {
                self.emit_expr(expr)?;
            }
            Stmt::Let { name, ty: _, initializer } => {
                if let Some(expr) = initializer {
                    let value = self.emit_expr(expr)?;
                    self.vars.insert(name.clone(), value.clone());
                    let offset = self.current_insts.len() as i32;
                    self.current_insts.push(Inst::Bind { name: name.clone(), src: value });
                    self.current_insts.push(Inst::LoadLocal {
                        dst: Value::Register(0),
                        name: name.clone(),
                        offset,
                    });
                }
            }
            Stmt::If { condition, then_branch, else_branch } => {
                let cond = self.emit_expr(condition)?;

                let then_block = format!("then{}", self.block_ids);
                self.block_ids += 1;
                let else_block = format!("else{}", self.block_ids);
                self.block_ids += 1;
                let merge_block = format!("merge{}", self.block_ids);
                self.block_ids += 1;

                // Jump if false
                let if_block = self.current_block.clone().unwrap();
                self.current_insts.push(Inst::JumpIfFalse {
                    cond,
                    target: Immediate::Label(else_block.clone()),
                });

                // Create else block
                self.emit_block(&else_block, else_branch.as_ref().map(|b| b.as_slice()).unwrap_or(&[]))?;

                // Jump to merge
                self.current_insts.push(Inst::Jump {
                    target: Immediate::Label(merge_block.clone()),
                });

                // Create then block
                self.emit_block(&then_block, then_branch)?;

                // Set current block to merge
                self.current_block = Some(merge_block);
            }
            _ => {}
        }
        Ok(())
    }

    fn emit_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Number(n) => {
                let dst = Value::Register(self.current_insts.len());
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::F64(*n),
                });
                Ok(dst)
            }
            Expr::Boolean(b) => {
                let dst = Value::Register(self.current_insts.len());
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::Bool(*b),
                });
                Ok(dst)
            }
            Expr::Nil => {
                let dst = Value::Register(self.current_insts.len());
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::I64(0),
                });
                Ok(dst)
            }
            Expr::Variable(name) => {
                self.vars.get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {}", name))
            }
            Expr::Unary { op, expr } => {
                let src = self.emit_expr(expr)?;
                let dst = Value::Register(self.current_insts.len());
                match op {
                    Token::Minus => {
                        self.current_insts.push(Inst::Neg { dst: dst.clone(), src });
                    }
                    Token::Bang => {
                        self.current_insts.push(Inst::Not { dst: dst.clone(), src });
                    }
                    _ => {}
                }
                Ok(dst)
            }
            Expr::Binary { left, op, right } => {
                let lhs = self.emit_expr(left)?;
                let rhs = self.emit_expr(right)?;
                let dst = Value::Register(self.current_insts.len());
                match op {
                    Token::Plus => {
                        self.current_insts.push(Inst::Add { dst: dst.clone(), lhs, rhs });
                    }
                    Token::Minus => {
                        self.current_insts.push(Inst::Sub { dst: dst.clone(), lhs, rhs });
                    }
                    Token::Star => {
                        self.current_insts.push(Inst::Mul { dst: dst.clone(), lhs, rhs });
                    }
                    Token::Slashes => {
                        self.current_insts.push(Inst::Div { dst: dst.clone(), lhs, rhs });
                    }
                    Token::Less => {
                        self.current_insts.push(Inst::Lt { dst: dst.clone(), lhs, rhs });
                    }
                    Token::LessEqual => {
                        self.current_insts.push(Inst::Le { dst: dst.clone(), lhs, rhs });
                    }
                    Token::Greater => {
                        self.current_insts.push(Inst::Gt { dst: dst.clone(), lhs, rhs });
                    }
                    Token::GreaterEqual => {
                        self.current_insts.push(Inst::Ge { dst: dst.clone(), lhs, rhs });
                    }
                    Token::EqualEqual => {
                        self.current_insts.push(Inst::Eq { dst: dst.clone(), lhs, rhs });
                    }
                    Token::BangEqual => {
                        self.current_insts.push(Inst::Ne { dst: dst.clone(), lhs, rhs });
                    }
                    _ => {}
                }
                Ok(dst)
            }
            _ => Err("Unsupported expression".to_string())
        }
    }

    fn emit_block(&mut self, block_id: &str, stmts: &[Stmt]) -> Result<(), String> {
        let start_insts = self.current_insts.len();

        for stmt in stmts {
            self.emit_stmt(stmt)?;
        }

        let block = Block {
            id: block_id.to_string(),
            insts: std::mem::take(&mut self.current_insts),
            terminator: Some(Terminator::Jump { target: self.current_block.clone().unwrap_or_default() }),
        };

        self.blocks.insert(block_id.to_string(), block);
        Ok(())
    }
}

impl Default for MirBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// MIR Optimizations (placeholder for Stage B)
pub fn optimize(_module: &mut MirModule) -> Result<(), String> {
    // Dead code elimination
    // Constant folding
    // Copy propagation
    // These will be implemented in Stage B
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const_instructions() {
        let dst = Value::Register(0);
        let inst = Inst::Const {
            dst: dst.clone(),
            imm: Immediate::F64(42.0),
        };
        assert!(matches!(inst, Inst::Const { dst, imm: Immediate::F64(42.0) }));
    }

    #[test]
    fn test_add_instruction() {
        let lhs = Value::Register(0);
        let rhs = Value::Register(1);
        let dst = Value::Register(2);
        let inst = Inst::Add { dst: dst.clone(), lhs: lhs.clone(), rhs: rhs.clone() };
        assert!(matches!(inst, Inst::Add { dst, lhs, rhs }));
    }
}