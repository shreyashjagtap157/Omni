//! Low-level IR (LIR): register-based target-independent IR.
//!
//! Stage B: lowers MIR three-address code to a register-based LIR with
//! explicit load/store, before final Cranelift codegen.

use crate::mir::{MirModule, Terminator, Value};

/// LIR instruction
#[derive(Debug, Clone)]
pub enum LInst {
    /// r = imm
    Const { dst: u32, imm: i64 },
    /// r = lhs + rhs
    Add { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs - rhs
    Sub { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs * rhs
    Mul { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs / rhs (signed)
    Div { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs % rhs
    Mod { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs == rhs
    Eq { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs != rhs
    Ne { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs < rhs (signed)
    Lt { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs <= rhs
    Le { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs > rhs
    Gt { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs >= rhs
    Ge { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs && rhs
    And { dst: u32, lhs: u32, rhs: u32 },
    /// r = lhs || rhs
    Or { dst: u32, lhs: u32, rhs: u32 },
    /// r = func(args...)
    Call {
        dst: u32,
        func: String,
        args: Vec<u32>,
    },
    /// r = src
    Copy { dst: u32, src: u32 },
    /// r = -src
    Neg { dst: u32, src: u32 },
    /// r = (src == 0) ? 1 : 0
    Not { dst: u32, src: u32 },
    /// r = [addr + offset]
    Load { dst: u32, addr: u32, offset: i32 },
    /// [addr + offset] = r
    Store { addr: u32, offset: i32, src: u32 },
    /// jump to label
    Jump { target: String },
    /// if r != 0 jump to then, else jump to else
    BrIf {
        cond: u32,
        then_target: String,
        else_target: String,
    },
    /// return r
    Return { value: u32 },
    /// unreachable
    Unreachable,
    /// label definition
    Label(String),
}

/// LIR basic block
#[derive(Debug, Clone)]
pub struct LBlock {
    pub id: String,
    pub insts: Vec<LInst>,
}

/// LIR module
#[derive(Debug, Clone)]
pub struct LModule {
    pub blocks: Vec<LBlock>,
    pub entry: String,
}

/// Lower a MirModule to an LModule. MIR virtual registers are mapped to
/// LIR register numbers by their register index; each MIR block becomes an
/// LIR block with a label.
pub fn lower(module: &MirModule) -> Result<LModule, String> {
    let mut blocks = Vec::new();
    let mut entry = None;
    let mut next_reg: u32 = 0;

    for (block_id, block) in &module.blocks {
        if entry.is_none() {
            entry = Some(block_id.clone());
        }

        let mut insts = vec![LInst::Label(block_id.clone())];

        for inst in &block.insts {
            insts.extend(lower_inst(inst, &mut next_reg)?);
        }

        match &block.terminator {
            Some(Terminator::Return { value }) => match value {
                Some(v) => insts.push(LInst::Return { value: reg_of(v)? }),
                None => insts.push(LInst::Return { value: 0 }),
            },
            Some(Terminator::Jump { target }) => {
                insts.push(LInst::Jump {
                    target: target.clone(),
                });
            }
            Some(Terminator::JumpIf {
                cond,
                then_target,
                else_target,
            }) => {
                let cond = materialize(cond, &mut next_reg, &mut insts)?;
                insts.push(LInst::BrIf {
                    cond,
                    then_target: then_target.clone(),
                    else_target: else_target.clone(),
                });
            }
            Some(Terminator::Unreachable) => {
                insts.push(LInst::Unreachable);
            }
            Some(Terminator::Break { target }) | Some(Terminator::Continue { target }) => {
                insts.push(LInst::Jump {
                    target: target.clone(),
                });
            }
            None => {}
        }

        blocks.push(LBlock {
            id: block_id.clone(),
            insts,
        });
    }

    Ok(LModule {
        blocks,
        entry: entry.ok_or_else(|| "module has no blocks".to_string())?,
    })
}

/// Lower a single MIR instruction to zero or more LIR instructions.
fn lower_inst(inst: &crate::mir::Inst, next_reg: &mut u32) -> Result<Vec<LInst>, String> {
    Ok(match inst {
        crate::mir::Inst::Const { dst, imm } => {
            let n = imm_as_i64(imm)?;
            vec![LInst::Const {
                dst: reg_of(dst)?,
                imm: n,
            }]
        }
        crate::mir::Inst::Add { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Add {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Sub { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Sub {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Mul { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Mul {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Div { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Div {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Eq { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Eq {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Ne { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Ne {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Lt { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Lt {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Neg { dst, src } => {
            let mut insts = Vec::new();
            let src = materialize(src, next_reg, &mut insts)?;
            insts.push(LInst::Neg {
                dst: reg_of(dst)?,
                src,
            });
            insts
        }
        crate::mir::Inst::Not { dst, src } => {
            let mut insts = Vec::new();
            let src = materialize(src, next_reg, &mut insts)?;
            insts.push(LInst::Not {
                dst: reg_of(dst)?,
                src,
            });
            insts
        }
        crate::mir::Inst::Load { dst, src, offset } => {
            let mut insts = Vec::new();
            let addr = materialize(src, next_reg, &mut insts)?;
            insts.push(LInst::Load {
                dst: reg_of(dst)?,
                addr,
                offset: *offset,
            });
            insts
        }
        crate::mir::Inst::Store { dst, offset, src } => {
            let mut insts = Vec::new();
            let addr = materialize(dst, next_reg, &mut insts)?;
            let src = materialize(src, next_reg, &mut insts)?;
            insts.push(LInst::Store {
                addr,
                offset: *offset,
                src,
            });
            insts
        }
        // Pure control-flow / bookkeeping: no LIR instruction emitted here,
        // handled at the terminator level.
        crate::mir::Inst::Bind { .. }
        | crate::mir::Inst::LoadLocal { .. }
        | crate::mir::Inst::Jump { .. }
        | crate::mir::Inst::JumpIfFalse { .. }
        | crate::mir::Inst::JumpIfTrue { .. }
        | crate::mir::Inst::Return { .. }
        | crate::mir::Inst::Phi { .. } => Vec::new(),
        crate::mir::Inst::Copy { dst, src } => {
            let mut insts = Vec::new();
            let src = materialize(src, next_reg, &mut insts)?;
            insts.push(LInst::Copy {
                dst: reg_of(dst)?,
                src,
            });
            insts
        }
        crate::mir::Inst::Call { dst, func, args } => {
            let mut insts = Vec::new();
            let mut arg_regs = Vec::with_capacity(args.len());
            for a in args {
                arg_regs.push(materialize(a, next_reg, &mut insts)?);
            }
            insts.push(LInst::Call {
                dst: reg_of(dst)?,
                func: func.clone(),
                args: arg_regs,
            });
            insts
        }
        crate::mir::Inst::Mod { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Mod {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Le { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Le {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Gt { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Gt {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Ge { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Ge {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::And { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::And {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
        crate::mir::Inst::Or { dst, lhs, rhs } => {
            let mut insts = Vec::new();
            let lhs = materialize(lhs, next_reg, &mut insts)?;
            let rhs = materialize(rhs, next_reg, &mut insts)?;
            insts.push(LInst::Or {
                dst: reg_of(dst)?,
                lhs,
                rhs,
            });
            insts
        }
    })
}

/// Extract the register number from a MIR Value.
/// Ensure a MIR value is an LIR register, materializing immediates into fresh
/// registers via Const instructions. Returns the register number.
fn materialize(value: &Value, next_reg: &mut u32, insts: &mut Vec<LInst>) -> Result<u32, String> {
    match value {
        Value::Register(n) => Ok(*n as u32),
        Value::Immediate(imm) => {
            let r = *next_reg;
            *next_reg += 1;
            insts.push(LInst::Const {
                dst: r,
                imm: imm_as_i64(imm)?,
            });
            Ok(r)
        }
        Value::Stack(_) => Err(format!(
            "cannot lower stack value {:?} to LIR register",
            value
        )),
    }
}

fn reg_of(value: &Value) -> Result<u32, String> {
    match value {
        Value::Register(n) => Ok(*n as u32),
        Value::Immediate(_) | Value::Stack(_) => Err(format!(
            "cannot lower non-register value {:?} to LIR register",
            value
        )),
    }
}

/// Extract an i64 from an Immediate.
fn imm_as_i64(imm: &crate::mir::Immediate) -> Result<i64, String> {
    match imm {
        crate::mir::Immediate::I64(n) => Ok(*n),
        crate::mir::Immediate::I32(n) => Ok(*n as i64),
        crate::mir::Immediate::F64(n) => Ok(*n as i64),
        crate::mir::Immediate::F32(n) => Ok(*n as i64),
        crate::mir::Immediate::Bool(b) => Ok(if *b { 1 } else { 0 }),
        crate::mir::Immediate::Nil => Ok(0),
        crate::mir::Immediate::String(_) => Ok(0),
        _ => Err(format!("cannot fold immediate {:?} to i64", imm)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir::{Block, Immediate, MirModule, Terminator};
    use std::collections::HashMap;

    fn block(id: &str, insts: Vec<crate::mir::Inst>, term: Terminator) -> Block {
        Block {
            id: id.to_string(),
            insts,
            terminator: Some(term),
        }
    }

    #[test]
    fn test_lower_simple_module() {
        let m = MirModule {
            blocks: HashMap::from([(
                "entry".to_string(),
                block(
                    "entry",
                    vec![crate::mir::Inst::Const {
                        dst: crate::mir::Value::Register(0),
                        imm: Immediate::I64(42),
                    }],
                    Terminator::Return {
                        value: Some(crate::mir::Value::Register(0)),
                    },
                ),
            )]),
            entry: "entry".to_string(),
            globals: Vec::new(),
            functions: Vec::new(),
        };
        let lir = lower(&m).unwrap();
        assert_eq!(lir.entry, "entry");
        assert_eq!(lir.blocks.len(), 1);
        assert!(matches!(lir.blocks[0].insts[0], LInst::Label(_)));
        assert!(matches!(
            lir.blocks[0].insts.last().unwrap(),
            LInst::Return { value: 0 }
        ));
    }
}
