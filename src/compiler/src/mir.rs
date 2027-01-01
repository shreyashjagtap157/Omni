//! Mid-level IR (MIR) for the Omni compiler
//!
//! Three-address code representation with basic block structure.
//! MIR is the bridge between typed AST and low-level IR.

use crate::{Expr, Stmt, Token, Type};
use std::collections::HashMap;
use std::hash::Hash;

/// MIR Value
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum Value {
    /// Immediate value
    Immediate(Immediate),
    /// Virtual register
    Register(usize),
    /// Memory location
    Stack(i32),
}

/// Immediate values that can be embedded in instructions
#[derive(Debug, Clone, PartialEq)]
pub enum Immediate {
    I64(i64),
    I32(i32),
    F64(f64),
    F32(f32),
    Bool(bool),
    Nil,
    /// A packed string literal carried through the NaN-boxed i64 calling
    /// convention. The actual bit pattern is produced by codegen's
    /// `pack_string` / runtime's string-table lookup.
    String(String),
    Label(String),
    Offset(i32),
}

impl Eq for Immediate {}

impl Hash for Immediate {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Immediate::I64(n) => n.hash(state),
            Immediate::I32(n) => n.hash(state),
            Immediate::F64(n) => n.to_bits().hash(state),
            Immediate::F32(n) => n.to_bits().hash(state),
            Immediate::Bool(b) => b.hash(state),
            Immediate::Nil => 0u8.hash(state),
            Immediate::String(s) => s.hash(state),
            Immediate::Label(s) => s.hash(state),
            Immediate::Offset(o) => o.hash(state),
        }
    }
}

/// MIR Instruction
#[derive(Debug, Clone)]
pub enum Inst {
    // Arithmetic
    Add {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Sub {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Mul {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Div {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Mod {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },

    // Comparisons
    Eq {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Ne {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Lt {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Le {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Gt {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Ge {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },

    // Logical
    And {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },
    Or {
        dst: Value,
        lhs: Value,
        rhs: Value,
    },

    // Unary
    Neg {
        dst: Value,
        src: Value,
    },
    Not {
        dst: Value,
        src: Value,
    },

    // Load/Store
    Load {
        dst: Value,
        src: Value,
        offset: i32,
    },
    Store {
        dst: Value,
        offset: i32,
        src: Value,
    },

    // Control flow
    Jump {
        target: Immediate,
    },
    JumpIfFalse {
        cond: Value,
        target: Immediate,
    },
    JumpIfTrue {
        cond: Value,
        target: Immediate,
    },

    // Function calls
    Call {
        dst: Value,
        func: String,
        args: Vec<Value>,
    },
    Return {
        value: Option<Value>,
    },

    // Variable handling
    Bind {
        name: String,
        src: Value,
    },
    Copy {
        dst: Value,
        src: Value,
    },
    LoadLocal {
        dst: Value,
        name: String,
        offset: i32,
    },

    // Constants
    Const {
        dst: Value,
        imm: Immediate,
    },

    // Phi nodes for SSA
    Phi {
        dst: Value,
        sources: Vec<(Value, String)>,
    }, // (value, block_id)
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
    Jump {
        target: String,
    },
    JumpIf {
        cond: Value,
        then_target: String,
        else_target: String,
    },
    Return {
        value: Option<Value>,
    },
    /// Break out of the enclosing loop (jump to its exit block).
    Break {
        target: String,
    },
    /// Continue to the next iteration (jump to its condition re-check block).
    Continue {
        target: String,
    },
    Unreachable,
}

/// A standalone compiled MIR function.
#[derive(Debug, Clone)]
pub struct MirFunction {
    pub name: String,
    pub params: Vec<String>,
    pub blocks: HashMap<String, Block>,
    pub entry: String,
}

/// MIR Module
#[derive(Debug, Clone)]
pub struct MirModule {
    pub blocks: HashMap<String, Block>,
    pub entry: String,
    pub globals: Vec<(String, Type)>,
    pub functions: Vec<MirFunction>,
}

/// MIR Builder
pub struct MirBuilder {
    blocks: HashMap<String, Block>,
    current_block: Option<String>,
    current_insts: Vec<Inst>,
    vars: HashMap<String, Value>,
    block_ids: usize,
    next_register: usize,
    /// Stack of (continue_target, break_target) for enclosing loops.
    loop_stack: Vec<(String, String)>,
    /// User-defined functions collected during lowering; keyed by name. Their
    /// bodies are inlined at each call site rather than emitted as standalone
    /// MIR blocks (no calling convention yet).
    functions: HashMap<String, (Vec<String>, Vec<Stmt>)>,
    /// Tracks the last expression value for block return semantics.
    /// When the current block is finalized without an explicit return,
    /// this becomes the return value.
    last_block_value: Option<Value>,
    /// Heap-allocated array handles created in this scope, dropped automatically at exit.
    heap_arrays: Vec<Value>,
}

impl MirBuilder {
    pub fn new() -> Self {
        MirBuilder {
            blocks: HashMap::new(),
            current_block: None,
            current_insts: Vec::new(),
            vars: HashMap::new(),
            block_ids: 0,
            next_register: 0,
            loop_stack: Vec::new(),
            functions: HashMap::new(),
            last_block_value: None,
            heap_arrays: Vec::new(),
        }
    }

    /// Allocate the next globally-unique virtual register.
    fn next_reg(&mut self) -> Value {
        let r = Value::Register(self.next_register);
        self.next_register += 1;
        r
    }

    pub fn build(mut self, stmts: &[Stmt]) -> Result<MirModule, String> {
        let entry_block = format!("entry{}", self.block_ids);
        self.block_ids += 1;
        self.current_block = Some(entry_block.clone());
        self.current_insts = Vec::new();
        self.last_block_value = None;

        let mut lowered_functions = Vec::new();
        for stmt in stmts {
            if let Stmt::Fn { name, params, body } = stmt {
                self.functions
                    .insert(name.clone(), (params.clone(), body.clone()));
            }
        }
        for stmt in stmts {
            match stmt {
                Stmt::Fn { name, params, body } => {
                    let mut fn_builder = MirBuilder::new();
                    fn_builder.functions = self.functions.clone();
                    let fn_entry = format!("{name}_entry{}", fn_builder.block_ids);
                    fn_builder.block_ids += 1;
                    fn_builder.current_block = Some(fn_entry.clone());
                    for param in params {
                        let reg = fn_builder.next_reg();
                        fn_builder.vars.insert(param.clone(), reg);
                    }
                    for s in body {
                        fn_builder.emit_stmt(s)?;
                    }
                    if let Some(block_id) = &fn_builder.current_block {
                        if !fn_builder.blocks.contains_key(block_id) {
                            let block = Block {
                                id: block_id.clone(),
                                insts: std::mem::take(&mut fn_builder.current_insts),
                                terminator: Some(Terminator::Return {
                                    value: fn_builder.last_block_value.take(),
                                }),
                            };
                            fn_builder.blocks.insert(block_id.clone(), block);
                        }
                    }
                    lowered_functions.push(MirFunction {
                        name: name.clone(),
                        params: params.clone(),
                        blocks: fn_builder.blocks,
                        entry: fn_entry,
                    });
                }
                _ => self.emit_stmt(stmt)?,
            }
        }

        // Create final block only if the current block hasn't been finalized yet
        // (e.g. a Stmt::Return already terminated it).
        // The return value is the last expression value (if any).
        if let Some(block_id) = self.current_block.clone() {
            if !self.blocks.contains_key(&block_id) {
                let drops = std::mem::take(&mut self.heap_arrays);
                for arr in drops {
                    let tmp = self.next_reg();
                    self.current_insts.push(Inst::Call {
                        dst: tmp,
                        func: "omni_drop_array".to_string(),
                        args: vec![arr],
                    });
                }
                let block = Block {
                    id: block_id.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::Return {
                        value: self.last_block_value.take(),
                    }),
                };
                self.blocks.insert(block_id.clone(), block);
            }
        }

        Ok(MirModule {
            blocks: self.blocks,
            entry: entry_block,
            globals: Vec::new(),
            functions: lowered_functions,
        })
    }

    /// Finalize the current block with a terminator and start a fresh block.
    fn finalize_block(&mut self, terminator: Terminator) -> String {
        let block_id = self.current_block.take().unwrap();
        let block = Block {
            id: block_id.clone(),
            insts: std::mem::take(&mut self.current_insts),
            terminator: Some(terminator),
        };
        self.blocks.insert(block_id.clone(), block);
        let next_id = format!("block{}", self.block_ids);
        self.block_ids += 1;
        self.current_block = Some(next_id.clone());
        self.current_insts = Vec::new();
        let dead = Block {
            id: next_id.clone(),
            insts: Vec::new(),
            terminator: Some(Terminator::Unreachable),
        };
        self.blocks.insert(next_id, dead);
        block_id
    }

    fn emit_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Expr(expr) => {
                // Store the expression result for block return semantics
                self.last_block_value = Some(self.emit_expr(expr)?);
            }
            Stmt::Let {
                name,
                ty: _,
                initializer,
            } => {
                if let Some(expr) = initializer {
                    let value = self.emit_expr(expr)?;
                    // Always bind the name to a fresh register (proper SSA).
                    // Copy-in-place would alias the new value into an existing
                    // register and break loop-carried SSA (the value would be
                    // both a phi input and its own back-edge source).
                    self.vars.insert(name.clone(), value.clone());
                    self.current_insts.push(Inst::Bind {
                        name: name.clone(),
                        src: value,
                    });
                }
            }
            Stmt::Block(stmts) => {
                for s in stmts {
                    self.emit_stmt(s)?;
                }
            }
            Stmt::Return(expr) => {
                let value = match expr {
                    Some(e) => Some(self.emit_expr(e)?),
                    None => None,
                };
                self.finalize_block(Terminator::Return { value });
            }
            Stmt::While { condition, body } => {
                let header_block = format!("while_header{}", self.block_ids);
                self.block_ids += 1;
                let body_block = format!("while_body{}", self.block_ids);
                self.block_ids += 1;
                let exit_block = format!("while_exit{}", self.block_ids);
                self.block_ids += 1;

                // continue re-checks the condition; break leaves the loop.
                self.loop_stack
                    .push((header_block.clone(), exit_block.clone()));

                // Snapshot variable bindings before the loop so we can build
                // SSA phi nodes at the loop header for loop-carried variables
                // (defined before the loop on the entry edge and re-defined in
                // the body on the back edge).
                let vars_pre_loop = self.vars.clone();

                // The block that falls into the loop header on the first
                // iteration (the current block before the loop).
                let parent_id = self.current_block.take().unwrap();
                // Preserve instructions already emitted in the parent block;
                // resetting current_insts for the header must not drop them.
                let parent_insts = std::mem::take(&mut self.current_insts);
                let saved_last_value = self.last_block_value.clone();

                // ---- Header block: phis + condition ----
                // Create the phi destination registers before emitting the
                // condition so the condition reads the phi destinations (the
                // current loop-carried values) rather than undefined registers.
                // Only variables reassigned in the body need a loop-carried
                // phi; unmodified variables would otherwise get a self-
                // referential phi and lose their value across the back edge.
                let mut assigned = HashSet::new();
                collect_assigned_vars(body, &mut assigned);
                let mut phi_specs: Vec<(String, Value, Value)> = Vec::new();
                // Canonical (sorted-name) order: phi destination registers are
                // numbered here, so HashMap iteration order would change the
                // emitted register numbering between compilations.
                let mut pre_loop_names: Vec<&String> = vars_pre_loop.keys().collect();
                pre_loop_names.sort();
                for name in pre_loop_names {
                    let pre_reg = &vars_pre_loop[name];
                    if !assigned.contains(name) {
                        continue;
                    }
                    let phi_dst = self.next_reg();
                    self.vars.insert(name.clone(), phi_dst.clone());
                    phi_specs.push((name.clone(), phi_dst, pre_reg.clone()));
                }

                self.current_block = Some(header_block.clone());
                self.current_insts = Vec::new();
                let cond = self.emit_expr(condition)?;
                let header_block_obj = Block {
                    id: header_block.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::JumpIf {
                        cond,
                        then_target: body_block.clone(),
                        else_target: exit_block.clone(),
                    }),
                };
                self.blocks.insert(header_block.clone(), header_block_obj);

                // Parent block ends with Jump( header ): the header performs
                // the condition check on every entry, including the first.
                let parent_block = Block {
                    id: parent_id.clone(),
                    insts: parent_insts,
                    terminator: Some(Terminator::Jump {
                        target: header_block.clone(),
                    }),
                };
                self.blocks.insert(parent_id.clone(), parent_block);

                // ---- Body block ----
                self.current_block = Some(body_block.clone());
                self.current_insts = Vec::new();
                for s in body {
                    self.emit_stmt(s)?;
                }
                let post_vars = self.vars.clone();

                // If control-flow constructs (if/break/continue) inside the
                // body changed current_block away from body_block, insert that
                // block into self.blocks so all referenced jump targets exist.
                let current_id = self.current_block.take().unwrap();
                if current_id != body_block
                    && current_id != exit_block
                    && current_id != header_block
                    && !self.blocks.contains_key(&current_id)
                {
                    let block = Block {
                        id: current_id.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::Jump {
                            target: header_block.clone(),
                        }),
                    };
                    self.blocks.insert(current_id.clone(), block);
                }

                // The block that actually reaches the header back edge: the
                // body block normally, or an inner merge block when the body
                // ends in nested control flow.
                let back_edge_id = current_id;

                // Body jumps back to the header to re-check the condition.
                // Only insert body_block if it hasn't been finalized already
                // (e.g. by break/continue at the top level of the body).
                if !self.blocks.contains_key(&body_block) {
                    let body_block_obj = Block {
                        id: body_block.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::Jump {
                            target: header_block.clone(),
                        }),
                    };
                    self.blocks.insert(body_block.clone(), body_block_obj);
                }

                // Insert the phi instructions at the start of the header block,
                // merging the pre-loop value (from the parent edge) with the
                // back-edge value produced by the body (from the body edge).
                let header_block_obj = self.blocks.get_mut(&header_block).unwrap();
                for (name, phi_dst, pre_reg) in &phi_specs {
                    let back_edge_src = post_vars.get(name).unwrap();
                    header_block_obj.insts.insert(
                        0,
                        Inst::Phi {
                            dst: phi_dst.clone(),
                            sources: vec![
                                (pre_reg.clone(), parent_id.clone()),
                                (back_edge_src.clone(), back_edge_id.clone()),
                            ],
                        },
                    );
                }

                // Continue in exit block. A loop's body expressions must not
                // become the enclosing block's return value.
                self.current_block = Some(exit_block);
                self.current_insts = Vec::new();
                self.last_block_value = saved_last_value;

                // After the loop, each loop-carried variable holds the value
                // computed by the last iteration (a persistent register), so
                // reads after the loop resolve correctly.
                for (name, phi_dst, pre_reg) in &phi_specs {
                    let post_reg = post_vars.get(name);
                    match post_reg {
                        Some(_) if post_reg.map(|p| p != pre_reg).unwrap_or(false) => {
                            self.vars.insert(name.clone(), phi_dst.clone());
                        }
                        _ => {
                            // Not reassigned in the body: keep the pre-loop
                            // binding.
                            self.vars.insert(name.clone(), pre_reg.clone());
                        }
                    }
                }
                // Drop bindings first introduced inside the loop body:
                // they are not defined on the zero-trip path, and retaining
                // them fabricates stale registers for later phis/reads
                // (DBS-REQ-007). Loop-carried variables keep their phi
                // bindings above; pre-loop bindings remain.
                self.vars.retain(|k, _| vars_pre_loop.contains_key(k));
            }
            Stmt::Break => {
                let (_continue_target, exit_block) = self
                    .loop_stack
                    .last()
                    .ok_or_else(|| "break outside of loop".to_string())?;
                let target = exit_block.clone();
                self.finalize_block(Terminator::Break {
                    target: target.clone(),
                });
                self.current_block = Some(target);
                self.current_insts = Vec::new();
            }
            Stmt::Continue => {
                let (continue_target, _exit_block) = self
                    .loop_stack
                    .last()
                    .ok_or_else(|| "continue outside of loop".to_string())?;
                let target = continue_target.clone();
                self.finalize_block(Terminator::Continue {
                    target: target.clone(),
                });
                self.current_block = Some(target);
                self.current_insts = Vec::new();
            }
            Stmt::Mod { name: _, items } => {
                // Module body is type-checked at the AST level; at MIR level a
                // module is a compile-time namespace, so we lower its items into
                // the current block without introducing control flow.
                for s in items {
                    self.emit_stmt(s)?;
                }
            }
            Stmt::Use { path: _, alias: _ } => {
                // `use` is a compile-time name binding; no MIR instruction is
                // emitted. Real symbol resolution is deferred to codegen/link.
            }
            Stmt::Fn { .. } | Stmt::Struct { .. } | Stmt::Enum { .. } | Stmt::Trait { .. } => {
                // Type-level declarations; no runtime instructions emitted here.
            }
            Stmt::Impl { target: _, methods } => {
                for m in methods {
                    if let Stmt::Fn { name, params, body } = m {
                        self.functions
                            .insert(name.clone(), (params.clone(), body.clone()));
                    }
                }
            }
            Stmt::For {
                var,
                start,
                end,
                body,
            } => {
                let init_val = self.emit_expr(start)?;
                self.vars.insert(var.clone(), init_val);
                let cond = Expr::Binary {
                    left: Box::new(Expr::Variable(var.clone())),
                    op: Token::Less,
                    right: Box::new(end.clone()),
                    location: crate::Location {
                        start: 0,
                        end: 0,
                        line: 1,
                        column: 1,
                    },
                };
                let mut loop_body = body.clone();
                loop_body.push(Stmt::Let {
                    name: var.clone(),
                    ty: None,
                    initializer: Some(Expr::Binary {
                        left: Box::new(Expr::Variable(var.clone())),
                        op: Token::Plus,
                        right: Box::new(Expr::Number(1.0)),
                        location: crate::Location {
                            start: 0,
                            end: 0,
                            line: 1,
                            column: 1,
                        },
                    }),
                });
                self.emit_stmt(&Stmt::While {
                    condition: cond,
                    body: loop_body,
                })?;
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond = self.emit_expr(condition)?;

                let then_block = format!("then{}", self.block_ids);
                self.block_ids += 1;
                let else_block = format!("else{}", self.block_ids);
                self.block_ids += 1;
                let merge_block = format!("merge{}", self.block_ids);
                self.block_ids += 1;

                // Snapshot variable bindings before the branches so each
                // branch starts from the same pre-if state and we can build
                // SSA phi nodes at the merge block for variables bound
                // differently on the then/else paths.
                let vars_pre_if = self.vars.clone();
                let saved_last_value = self.last_block_value.clone();

                // Current block ends with JumpIf -> then/else.
                let parent_id = self.current_block.take().unwrap();
                let parent_block = Block {
                    id: parent_id.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::JumpIf {
                        cond,
                        then_target: then_block.clone(),
                        else_target: else_block.clone(),
                    }),
                };
                self.blocks.insert(parent_id.clone(), parent_block);

                // Emit then block -> jump to merge. Branch-local expression
                // values must not leak out as the enclosing block's value.
                self.current_block = Some(then_block.clone());
                self.current_insts = Vec::new();
                self.vars = vars_pre_if.clone();
                self.last_block_value = saved_last_value.clone();
                for s in then_branch {
                    self.emit_stmt(s)?;
                }
                let vars_then = self.vars.clone();
                let cur_then = self.current_block.take().unwrap_or(then_block.clone());
                // Finalize whatever block the branch ended in (a nested if
                // leaves its own merge block current) with a Jump to merge.
                // Skip blocks already finalized (return/break/continue).
                if !self.blocks.contains_key(&cur_then) {
                    let then_block_obj = Block {
                        id: cur_then.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::Jump {
                            target: merge_block.clone(),
                        }),
                    };
                    self.blocks.insert(cur_then.clone(), then_block_obj);
                } else {
                    self.current_insts.clear();
                }

                // Emit else block -> jump to merge.
                self.current_block = Some(else_block.clone());
                self.current_insts = Vec::new();
                self.vars = vars_pre_if.clone();
                self.last_block_value = saved_last_value.clone();
                if let Some(stmts) = else_branch {
                    for s in stmts {
                        self.emit_stmt(s)?;
                    }
                }
                let vars_else = self.vars.clone();
                let cur_else = self.current_block.take().unwrap_or(else_block.clone());
                if !self.blocks.contains_key(&cur_else) {
                    let else_block_obj = Block {
                        id: cur_else.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::Jump {
                            target: merge_block.clone(),
                        }),
                    };
                    self.blocks.insert(cur_else.clone(), else_block_obj);
                } else {
                    self.current_insts.clear();
                }

                // Continue in merge block.
                self.current_block = Some(merge_block.clone());
                self.current_insts = Vec::new();
                self.last_block_value = saved_last_value;
                // Build SSA phi nodes at the merge block for every variable
                // bound to different registers on the then and else paths.
                // Each phi merges the incoming values so codegen can lower
                // via Cranelift block parameters.
                // Sorted-name order for deterministic phi register numbering.
                let mut pre_if_names: Vec<&String> = vars_pre_if.keys().collect();
                pre_if_names.sort();
                for name in pre_if_names {
                    let pre_reg = &vars_pre_if[name];
                    let v_then = vars_then.get(name);
                    let v_else = vars_else.get(name);
                    match (v_then, v_else) {
                        (Some(t), Some(e)) if t != e => {
                            let phi_dst = self.next_reg();
                            self.current_insts.push(Inst::Phi {
                                dst: phi_dst.clone(),
                                sources: vec![
                                    (t.clone(), cur_then.clone()),
                                    (e.clone(), cur_else.clone()),
                                ],
                            });
                            self.vars.insert(name.clone(), phi_dst);
                        }
                        _ => {
                            // Variable not re-defined differently on both
                            // paths: keep the pre-if binding (conservative;
                            // use-before-def is a source-level error).
                            self.vars.insert(name.clone(), pre_reg.clone());
                        }
                    }
                }
                // Branch-local bindings do not escape the if statement.
                self.vars.retain(|k, _| vars_pre_if.contains_key(k));
            }
        }
        Ok(())
    }

    fn emit_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Number(n) => {
                let dst = self.next_reg();
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::F64(*n),
                });
                Ok(dst)
            }
            Expr::Boolean(b) => {
                let dst = self.next_reg();
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::Bool(*b),
                });
                Ok(dst)
            }
            Expr::String(s) => {
                if s.len() <= 4 {
                    let dst = self.next_reg();
                    self.current_insts.push(Inst::Const {
                        dst: dst.clone(),
                        imm: Immediate::String(s.clone()),
                    });
                    Ok(dst)
                } else {
                    // Split >4-byte string literals into 4-byte packed chunks
                    // and concatenate via `omni_str_concat` into a heap string.
                    let bytes = s.as_bytes();
                    let mut chunks = bytes.chunks(4);
                    let first = String::from_utf8_lossy(chunks.next().unwrap()).to_string();
                    let mut acc = self.next_reg();
                    self.current_insts.push(Inst::Const {
                        dst: acc.clone(),
                        imm: Immediate::String(first),
                    });
                    for chunk in chunks {
                        let part = String::from_utf8_lossy(chunk).to_string();
                        let rhs = self.next_reg();
                        self.current_insts.push(Inst::Const {
                            dst: rhs.clone(),
                            imm: Immediate::String(part),
                        });
                        let next_acc = self.next_reg();
                        self.current_insts.push(Inst::Call {
                            dst: next_acc.clone(),
                            func: "omni_str_concat".to_string(),
                            args: vec![acc, rhs],
                        });
                        acc = next_acc;
                    }
                    Ok(acc)
                }
            }
            Expr::Nil => {
                let dst = self.next_reg();
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::Nil,
                });
                Ok(dst)
            }
            Expr::Variable(name) => {
                if name.is_empty() {
                    return Err("undefined variable: empty name".to_string());
                }
                // Strict: an undefined variable is a compile error, never a
                // silently substituted 0.0 (goal §8 implementation integrity;
                // DEC-2026-12-27-009). Malformed Stage 1 IR is rejected here
                // rather than masked.
                self.vars
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable: {name}"))
            }
            Expr::Unary { op, expr } => {
                let src = self.emit_expr(expr)?;
                let dst = self.next_reg();
                match op {
                    Token::Minus => {
                        self.current_insts.push(Inst::Neg {
                            dst: dst.clone(),
                            src,
                        });
                    }
                    Token::Bang => {
                        self.current_insts.push(Inst::Not {
                            dst: dst.clone(),
                            src,
                        });
                    }
                    _ => {}
                }
                Ok(dst)
            }
            Expr::Binary {
                left,
                op,
                right,
                location: _,
            } => {
                let lhs = self.emit_expr(left)?;
                let rhs = self.emit_expr(right)?;
                let dst = self.next_reg();
                match op {
                    Token::Plus => {
                        self.current_insts.push(Inst::Add {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Minus => {
                        self.current_insts.push(Inst::Sub {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Star => {
                        self.current_insts.push(Inst::Mul {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Slashes => {
                        self.current_insts.push(Inst::Div {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Percent => {
                        self.current_insts.push(Inst::Mod {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Less => {
                        self.current_insts.push(Inst::Lt {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::LessEqual => {
                        self.current_insts.push(Inst::Le {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::Greater => {
                        self.current_insts.push(Inst::Gt {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::GreaterEqual => {
                        self.current_insts.push(Inst::Ge {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::EqualEqual => {
                        self.current_insts.push(Inst::Eq {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::BangEqual => {
                        self.current_insts.push(Inst::Ne {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::LogicalAnd => {
                        self.current_insts.push(Inst::And {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    Token::LogicalOr => {
                        self.current_insts.push(Inst::Or {
                            dst: dst.clone(),
                            lhs,
                            rhs,
                        });
                    }
                    _ => {}
                }
                Ok(dst)
            }
            Expr::Call { callee, arguments } => {
                if let Expr::Variable(name) = callee.as_ref() {
                    let builtin_func = match name.as_str() {
                        "print" => Some("omni_print"),
                        "len" => Some("omni_len"),
                        "type" => Some("omni_type"),
                        "int" => Some("omni_int"),
                        "float" => Some("omni_float"),
                        "str" => Some("omni_str"),
                        "bool" => Some("omni_bool"),
                        "abs" => Some("omni_abs"),
                        "min" => Some("omni_min"),
                        "max" => Some("omni_max"),
                        "arr_new" => Some("omni_arr_new"),
                        "arr_push" => Some("omni_arr_push"),
                        "arr_get" => Some("omni_arr_get"),
                        "str_join" => Some("omni_str_join"),
                        "file_write" => Some("omni_file_write"),
                        "file_read" => Some("omni_file_read"),
                        "str_concat" => Some("omni_str_concat"),
                        "str_trim" => Some("omni_str_trim"),
                        "str_contains" => Some("omni_str_contains"),
                        "str_slice" => Some("omni_str_slice"),
                        "tcp_connect" => Some("omni_tcp_connect"),
                        "tcp_send" => Some("omni_tcp_send"),
                        "tcp_recv" => Some("omni_tcp_recv"),
                        "string_builder_new" => Some("omni_string_builder_new"),
                        "string_builder_append" => Some("omni_string_builder_append"),
                        "string_builder_to_string" => Some("omni_string_builder_to_string"),
                        _ => None,
                    };
                    if let Some(func) = builtin_func {
                        // Emit argument expressions and collect their result
                        // values so the call passes real operands to the
                        // runtime function instead of a placeholder.
                        let mut arg_vals = Vec::new();
                        for arg in arguments {
                            arg_vals.push(self.emit_expr(arg)?);
                        }
                        let dst = self.next_reg();
                        self.current_insts.push(Inst::Call {
                            dst: dst.clone(),
                            func: func.to_string(),
                            args: arg_vals,
                        });
                        return Ok(dst);
                    }
                    // User-defined function: emit a direct call to the standalone function.
                    if let Some((params, _body)) = self.functions.get(name) {
                        if params.len() != arguments.len() {
                            return Err(format!(
                                "function '{name}' expects {} arguments, got {}",
                                params.len(),
                                arguments.len()
                            ));
                        }
                        let mut arg_vals = Vec::new();
                        for arg in arguments {
                            arg_vals.push(self.emit_expr(arg)?);
                        }
                        let dst = self.next_reg();
                        self.current_insts.push(Inst::Call {
                            dst: dst.clone(),
                            func: name.clone(),
                            args: arg_vals,
                        });
                        return Ok(dst);
                    }
                }
                Err(format!(
                    "User-defined function calls are not supported: {callee:?}"
                ))
            }
            Expr::Array(elems) => {
                let arr = self.next_reg();
                self.current_insts.push(Inst::Call {
                    dst: arr.clone(),
                    func: "omni_arr_new".to_string(),
                    args: Vec::new(),
                });
                for elem in elems {
                    let val = self.emit_expr(elem)?;
                    let tmp = self.next_reg();
                    self.current_insts.push(Inst::Call {
                        dst: tmp,
                        func: "omni_arr_push".to_string(),
                        args: vec![arr.clone(), val],
                    });
                }
                self.heap_arrays.push(arr.clone());
                Ok(arr)
            }
            Expr::Index { target, index } => {
                let arr = self.emit_expr(target)?;
                let idx = self.emit_expr(index)?;
                let dst = self.next_reg();
                self.current_insts.push(Inst::Call {
                    dst: dst.clone(),
                    func: "omni_arr_get".to_string(),
                    args: vec![arr, idx],
                });
                Ok(dst)
            }
            Expr::Match { scrutinee, arms } => {
                let s_val = self.emit_expr(scrutinee)?;
                let result = self.next_reg();
                self.current_insts.push(Inst::Const {
                    dst: result.clone(),
                    imm: Immediate::Nil,
                });
                let exit_block = format!("match_exit{}", self.block_ids);
                self.block_ids += 1;

                for (pat, body) in arms {
                    let p_val = self.emit_expr(pat)?;
                    let cond = self.next_reg();
                    self.current_insts.push(Inst::Eq {
                        dst: cond.clone(),
                        lhs: s_val.clone(),
                        rhs: p_val,
                    });
                    let arm_block = format!("match_arm{}", self.block_ids);
                    self.block_ids += 1;
                    let next_block = format!("match_next{}", self.block_ids);
                    self.block_ids += 1;

                    let parent_id = self.current_block.take().unwrap();
                    let parent_obj = Block {
                        id: parent_id.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::JumpIf {
                            cond,
                            then_target: arm_block.clone(),
                            else_target: next_block.clone(),
                        }),
                    };
                    self.blocks.insert(parent_id, parent_obj);

                    self.current_block = Some(arm_block.clone());
                    self.current_insts = Vec::new();
                    let b_val = self.emit_expr(body)?;
                    self.current_insts.push(Inst::Copy {
                        dst: result.clone(),
                        src: b_val,
                    });
                    let arm_obj = Block {
                        id: arm_block.clone(),
                        insts: std::mem::take(&mut self.current_insts),
                        terminator: Some(Terminator::Jump {
                            target: exit_block.clone(),
                        }),
                    };
                    self.blocks.insert(arm_block, arm_obj);

                    self.current_block = Some(next_block);
                    self.current_insts = Vec::new();
                }

                let fallthrough_id = self.current_block.take().unwrap();
                let fallthrough_obj = Block {
                    id: fallthrough_id.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::Jump {
                        target: exit_block.clone(),
                    }),
                };
                self.blocks.insert(fallthrough_id, fallthrough_obj);

                self.current_block = Some(exit_block);
                self.current_insts = Vec::new();
                Ok(result)
            }
            _ => Err("Unsupported expression".to_string()),
        }
    }

    /// Inline a user-defined function body at a call site.
    ///
    /// Each parameter is bound to the corresponding argument value via a `Bind`
    /// instruction, then the body statements are emitted. A final `Return` in
    /// the body produces a value; if the body falls off the end without
    /// returning, the result is `nil` (an f64 zero register).
    #[allow(dead_code)]
    fn emit_inline_fn(
        &mut self,
        params: &[String],
        arg_vals: &[Value],
        body: &[Stmt],
    ) -> Result<Value, String> {
        // Bind parameters to argument values.
        for (param, arg) in params.iter().zip(arg_vals.iter()) {
            self.vars.insert(param.clone(), arg.clone());
            // NOTE: Inst::Bind is intentionally not emitted here because
            // codegen does not use Bind instructions; the variable mapping
            // is handled entirely via self.vars during expression lowering.
        }

        // Emit the body, capturing any return value.
        let mut result: Option<Value> = None;
        for stmt in body {
            match stmt {
                Stmt::Return(expr) => {
                    let value = match expr {
                        Some(e) => Some(self.emit_expr(e)?),
                        None => None,
                    };
                    result = value;
                    break;
                }
                other => self.emit_stmt(other)?,
            }
        }

        Ok(match result {
            Some(v) => v,
            None => {
                // No return: yield nil (f64 zero).
                let dst = self.next_reg();
                self.current_insts.push(Inst::Const {
                    dst: dst.clone(),
                    imm: Immediate::Nil,
                });
                dst
            }
        })
    }

    #[allow(dead_code)]
    fn emit_block(&mut self, block_id: &str, stmts: &[Stmt]) -> Result<(), String> {
        for stmt in stmts {
            self.emit_stmt(stmt)?;
        }

        let block = Block {
            id: block_id.to_string(),
            insts: std::mem::take(&mut self.current_insts),
            terminator: Some(Terminator::Jump {
                target: self.current_block.clone().unwrap_or_default(),
            }),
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

/// Collect variable names rebound (`let` / `for`) anywhere in a statement list.
fn collect_assigned_vars(stmts: &[Stmt], out: &mut HashSet<String>) {
    for stmt in stmts {
        match stmt {
            Stmt::Let { name, .. } => {
                out.insert(name.clone());
            }
            Stmt::Block(items) | Stmt::Mod { items, .. } => collect_assigned_vars(items, out),
            Stmt::If {
                then_branch,
                else_branch,
                ..
            } => {
                collect_assigned_vars(then_branch, out);
                if let Some(items) = else_branch {
                    collect_assigned_vars(items, out);
                }
            }
            Stmt::While { body, .. } => collect_assigned_vars(body, out),
            Stmt::For { var, body, .. } => {
                out.insert(var.clone());
                collect_assigned_vars(body, out);
            }
            Stmt::Impl { methods, .. } => collect_assigned_vars(methods, out),
            _ => {}
        }
    }
}

/// Verify structural invariants of a `MirModule`:
/// - `entry` block exists in `module.blocks`
/// - Every basic block has a `Terminator`
/// - Every jump target exists in `module.blocks`
pub fn verify(module: &MirModule) -> Result<(), String> {
    if !module.blocks.contains_key(&module.entry) {
        return Err(format!(
            "MIR verify: missing entry block '{}'",
            module.entry
        ));
    }
    for (id, block) in &module.blocks {
        let term = block
            .terminator
            .as_ref()
            .ok_or_else(|| format!("MIR verify: block '{id}' has no terminator"))?;
        match term {
            Terminator::Jump { target }
            | Terminator::Break { target }
            | Terminator::Continue { target } => {
                if !module.blocks.contains_key(target) {
                    return Err(format!(
                        "MIR verify: block '{id}' jumps to missing target '{target}'"
                    ));
                }
            }
            Terminator::JumpIf {
                then_target,
                else_target,
                ..
            } => {
                if !module.blocks.contains_key(then_target) {
                    return Err(format!(
                        "MIR verify: block '{id}' branches to missing then_target '{then_target}'"
                    ));
                }
                if !module.blocks.contains_key(else_target) {
                    return Err(format!(
                        "MIR verify: block '{id}' branches to missing else_target '{else_target}'"
                    ));
                }
            }
            Terminator::Return { .. } | Terminator::Unreachable => {}
        }
    }
    Ok(())
}

/// MIR Optimizations (Stage B).
///
/// Runs constant folding, copy propagation, and dead code elimination to a
/// fixpoint. All passes are conservative: control-flow and side-effecting
/// instructions are never removed or reordered.
pub fn optimize(module: &mut MirModule) -> Result<(), String> {
    let mut changed = true;
    while changed {
        changed = false;
        changed |= constant_folding(module)?;
        changed |= copy_propagation(module)?;
        changed |= common_subexpression_elimination(module)?;
        changed |= dead_code_elimination(module)?;
    }
    Ok(())
}

/// Fold arithmetic/comparison/unary operations whose operands are all
/// immediate constants into a single `Const` instruction.
fn constant_folding(module: &mut MirModule) -> Result<bool, String> {
    let mut changed = false;

    for block in module.blocks.values_mut() {
        let mut i = 0;
        while i < block.insts.len() {
            let replacement = match &block.insts[i] {
                Inst::Add { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::I64(a + b)),
                    dst,
                )?,
                Inst::Sub { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::I64(a - b)),
                    dst,
                )?,
                Inst::Mul { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::I64(a * b)),
                    dst,
                )?,
                Inst::Div { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| {
                        if b == 0 {
                            None
                        } else {
                            Some(Immediate::I64(a / b))
                        }
                    },
                    dst,
                )?,
                Inst::Mod { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| {
                        if b == 0 {
                            None
                        } else {
                            Some(Immediate::I64(a % b))
                        }
                    },
                    dst,
                )?,
                Inst::Eq { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a == b)),
                    dst,
                )?,
                Inst::Ne { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a != b)),
                    dst,
                )?,
                Inst::Lt { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a < b)),
                    dst,
                )?,
                Inst::Le { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a <= b)),
                    dst,
                )?,
                Inst::Gt { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a > b)),
                    dst,
                )?,
                Inst::Ge { dst, lhs, rhs } => fold_bin(
                    block.insts[i].clone(),
                    lhs,
                    rhs,
                    |a, b| Some(Immediate::Bool(a >= b)),
                    dst,
                )?,
                Inst::Neg { dst, src } => {
                    fold_unary(block.insts[i].clone(), src, |a| Immediate::I64(-a), dst)?
                }
                Inst::Not { dst, src } => fold_unary(
                    block.insts[i].clone(),
                    src,
                    |a| Immediate::Bool(a == 0),
                    dst,
                )?,
                _ => None,
            };

            if let Some(inst) = replacement {
                block.insts[i] = inst;
                changed = true;
            }
            i += 1;
        }
    }

    Ok(changed)
}

fn fold_bin<F>(
    _inst: Inst,
    lhs: &Value,
    rhs: &Value,
    f: F,
    dst: &Value,
) -> Result<Option<Inst>, String>
where
    F: Fn(i64, i64) -> Option<Immediate>,
{
    let (Some(a), Some(b)) = (imm_of(lhs), imm_of(rhs)) else {
        return Ok(None);
    };
    let Some(imm) = f(a, b) else {
        return Ok(None);
    };
    Ok(Some(Inst::Const {
        dst: dst.clone(),
        imm,
    }))
}

fn fold_unary<F>(_inst: Inst, src: &Value, f: F, dst: &Value) -> Result<Option<Inst>, String>
where
    F: Fn(i64) -> Immediate,
{
    let Some(a) = imm_of(src) else {
        return Ok(None);
    };
    Ok(Some(Inst::Const {
        dst: dst.clone(),
        imm: f(a),
    }))
}

fn imm_of(value: &Value) -> Option<i64> {
    match value {
        Value::Immediate(Immediate::I64(n)) => Some(*n),
        Value::Immediate(Immediate::I32(n)) => Some(*n as i64),
        Value::Immediate(Immediate::Bool(b)) => Some(if *b { 1 } else { 0 }),
        _ => None,
    }
}

/// Replace uses of registers defined by a single `Const` instruction with the
/// immediate value itself. The now-unused `Const` is removed by dead code
/// elimination.
fn copy_propagation(module: &mut MirModule) -> Result<bool, String> {
    // Collect register -> immediate definitions from Const instructions.
    let mut consts: HashMap<usize, Immediate> = HashMap::new();
    for block in module.blocks.values() {
        for inst in &block.insts {
            if let Inst::Const {
                dst: Value::Register(n),
                imm,
            } = inst
            {
                consts.insert(*n, imm.clone());
            }
        }
    }

    if consts.is_empty() {
        return Ok(false);
    }

    let mut changed = false;
    for block in module.blocks.values_mut() {
        for inst in &mut block.insts {
            replace_value_in_inst(inst, &|n| consts.get(&n).cloned(), &mut changed);
        }
    }

    Ok(changed)
}

fn replace_value_in_inst<F>(inst: &mut Inst, lookup: &F, changed: &mut bool)
where
    F: Fn(usize) -> Option<Immediate>,
{
    match inst {
        Inst::Add { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Sub { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Mul { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Div { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Mod { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Eq { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Ne { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Lt { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Le { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Gt { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Ge { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::And { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Or { lhs, rhs, .. } => {
            replace_value(lhs, lookup, changed);
            replace_value(rhs, lookup, changed);
        }
        Inst::Neg { src, .. } => {
            replace_value(src, lookup, changed);
        }
        Inst::Not { src, .. } => {
            replace_value(src, lookup, changed);
        }
        Inst::Load { src, .. } => {
            replace_value(src, lookup, changed);
        }
        Inst::Store { src, dst, .. } => {
            replace_value(src, lookup, changed);
            replace_value(dst, lookup, changed);
        }
        Inst::Call { args, dst, .. } => {
            for a in args {
                replace_value(a, lookup, changed);
            }
            replace_value(dst, lookup, changed);
        }
        Inst::JumpIfFalse { cond, .. } | Inst::JumpIfTrue { cond, .. } => {
            replace_value(cond, lookup, changed);
        }
        Inst::Bind { src, .. } => {
            replace_value(src, lookup, changed);
        }
        Inst::LoadLocal { .. } => {}
        Inst::Const { .. } => {}
        Inst::Jump { .. } => {}
        Inst::Return { value } => {
            if let Some(v) = value {
                replace_value(v, lookup, changed);
            }
        }
        Inst::Phi { sources, .. } => {
            for (v, _) in sources {
                replace_value(v, lookup, changed);
            }
        }
        Inst::Copy { src, .. } => {
            replace_value(src, lookup, changed);
        }
    }
}

fn replace_value<F>(value: &mut Value, lookup: &F, changed: &mut bool)
where
    F: Fn(usize) -> Option<Immediate>,
{
    if let Value::Register(n) = value {
        if let Some(imm) = lookup(*n) {
            *value = Value::Immediate(imm);
            *changed = true;
        }
    }
}

/// Eliminate common subexpressions: when the same pure operation is computed
/// twice with identical operands in the same block, all subsequent uses of
/// the second result register are replaced by the first result register, and
/// the now-dead second instruction is removed.
fn common_subexpression_elimination(module: &mut MirModule) -> Result<bool, String> {
    let mut changed = false;

    for block in module.blocks.values_mut() {
        // Map from instruction signature to the register that first produced it.
        let mut seen: HashMap<(String, Vec<Value>), usize> = HashMap::new();
        let mut i = 0;
        while i < block.insts.len() {
            let key = match &block.insts[i] {
                Inst::Add { lhs, rhs, .. } => ("add".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Sub { lhs, rhs, .. } => ("sub".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Mul { lhs, rhs, .. } => ("mul".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Div { lhs, rhs, .. } => ("div".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Mod { lhs, rhs, .. } => ("mod".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Eq { lhs, rhs, .. } => ("eq".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Ne { lhs, rhs, .. } => ("ne".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Lt { lhs, rhs, .. } => ("lt".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Le { lhs, rhs, .. } => ("le".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Gt { lhs, rhs, .. } => ("gt".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Ge { lhs, rhs, .. } => ("ge".to_string(), vec![lhs.clone(), rhs.clone()]),
                Inst::Load { src, offset, .. } => (
                    "load".to_string(),
                    vec![src.clone(), Value::Immediate(Immediate::Offset(*offset))],
                ),
                Inst::Neg { src, .. } => ("neg".to_string(), vec![src.clone()]),
                Inst::Not { src, .. } => ("not".to_string(), vec![src.clone()]),
                _ => {
                    i += 1;
                    continue;
                }
            };

            if let Some(prev_reg) = seen.get(&key) {
                // Found a duplicate: replace all subsequent uses of this
                // instruction's dst register with the earlier one, then remove
                // this instruction (its result is now dead).
                if let Some(Value::Register(dst)) = dst_of(&block.insts[i]) {
                    replace_register_uses_in_block(
                        block,
                        Value::Register(dst),
                        Value::Register(*prev_reg),
                    );
                    // The instruction at slot i now defines the same value as
                    // prev_reg but its dst register is dead after replacement;
                    // remove it so DCE won't need to.
                    block.insts.remove(i);
                    changed = true;
                    continue; // don't increment i; next inst shifts into this slot
                }
            } else if let Some(Value::Register(dst_n)) = dst_of(&block.insts[i]) {
                seen.insert(key, dst_n);
            }
            i += 1;
        }
    }

    Ok(changed)
}

/// Replace every read of register `from` with register `to` in all
/// instructions and the terminator of `block`. Does not modify the
/// defining instruction's own dst field.
fn replace_register_uses_in_block(block: &mut Block, from: Value, to: Value) {
    if let Value::Register(from_n) = from {
        if let Value::Register(to_n) = to {
            for inst in &mut block.insts {
                replace_register_in_inst(inst, from_n, to_n);
            }
            if let Some(term) = &mut block.terminator {
                replace_register_in_terminator(term, from_n, to_n);
            }
        }
    }
}

fn replace_register_in_inst(inst: &mut Inst, from: usize, to: usize) {
    match inst {
        Inst::Add { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Sub { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Mul { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Div { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Mod { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Eq { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Ne { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Lt { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Le { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Gt { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Ge { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::And { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Or { lhs, rhs, .. } => {
            replace_register_value(lhs, from, to);
            replace_register_value(rhs, from, to);
        }
        Inst::Neg { src, .. } => {
            replace_register_value(src, from, to);
        }
        Inst::Not { src, .. } => {
            replace_register_value(src, from, to);
        }
        Inst::Load { src, .. } => {
            replace_register_value(src, from, to);
        }
        Inst::Store { src, dst, .. } => {
            replace_register_value(src, from, to);
            replace_register_value(dst, from, to);
        }
        Inst::Call { args, dst, .. } => {
            for a in args {
                replace_register_value(a, from, to);
            }
            replace_register_value(dst, from, to);
        }
        Inst::JumpIfFalse { cond, .. } | Inst::JumpIfTrue { cond, .. } => {
            replace_register_value(cond, from, to);
        }
        Inst::Bind { src, .. } => {
            replace_register_value(src, from, to);
        }
        Inst::LoadLocal { .. } => {}
        Inst::Const { .. } => {}
        Inst::Jump { .. } => {}
        Inst::Return { value } => {
            if let Some(v) = value {
                replace_register_value(v, from, to);
            }
        }
        Inst::Phi { sources, .. } => {
            for (v, _) in sources {
                replace_register_value(v, from, to);
            }
        }
        Inst::Copy { dst, src } => {
            replace_register_value(dst, from, to);
            replace_register_value(src, from, to);
        }
    }
}

fn replace_register_in_terminator(term: &mut Terminator, from: usize, to: usize) {
    match term {
        Terminator::JumpIf { cond, .. } => {
            replace_register_value(cond, from, to);
        }
        Terminator::Return { value } => {
            if let Some(v) = value {
                replace_register_value(v, from, to);
            }
        }
        Terminator::Jump { .. }
        | Terminator::Unreachable
        | Terminator::Break { .. }
        | Terminator::Continue { .. } => {}
    }
}

fn replace_register_value(value: &mut Value, from: usize, to: usize) {
    if let Value::Register(n) = value {
        if *n == from {
            *n = to;
        }
    }
}

/// Remove instructions that define a register which is never read anywhere in
/// the module. Control-flow and side-effecting instructions are never removed.
fn dead_code_elimination(module: &mut MirModule) -> Result<bool, String> {
    // Collect every register read as an operand anywhere in the module.
    let mut used: HashSet<usize> = HashSet::new();
    for block in module.blocks.values() {
        for inst in &block.insts {
            read_values(inst, &mut used);
        }
        if let Some(term) = &block.terminator {
            read_terminator(term, &mut used);
        }
    }

    let mut changed = false;
    for block in module.blocks.values_mut() {
        let before = block.insts.len();
        block.insts.retain(|inst| {
            if let Some(Value::Register(dst)) = dst_of(inst) {
                // Pure instructions whose result is unused can be dropped.
                if is_pure(inst) && !used.contains(&dst) {
                    changed = true;
                    return false;
                }
            }
            true
        });
        // Also drop Const instructions whose defined register is unused.
        block.insts.retain(|inst| {
            if let Inst::Const {
                dst: Value::Register(dst),
                ..
            } = inst
            {
                if !used.contains(dst) {
                    changed = true;
                    return false;
                }
            }
            true
        });
        if block.insts.len() != before {
            changed = true;
        }
    }

    Ok(changed)
}

fn read_values(inst: &Inst, used: &mut HashSet<usize>) {
    match inst {
        Inst::Add { lhs, rhs, .. }
        | Inst::Sub { lhs, rhs, .. }
        | Inst::Mul { lhs, rhs, .. }
        | Inst::Div { lhs, rhs, .. }
        | Inst::Mod { lhs, rhs, .. }
        | Inst::Eq { lhs, rhs, .. }
        | Inst::Ne { lhs, rhs, .. }
        | Inst::Lt { lhs, rhs, .. }
        | Inst::Le { lhs, rhs, .. }
        | Inst::Gt { lhs, rhs, .. }
        | Inst::Ge { lhs, rhs, .. }
        | Inst::And { lhs, rhs, .. }
        | Inst::Or { lhs, rhs, .. } => {
            mark(lhs, used);
            mark(rhs, used);
        }
        Inst::Neg { src, .. } | Inst::Not { src, .. } => {
            mark(src, used);
        }
        Inst::Load { src, .. } => {
            mark(src, used);
        }
        Inst::Store { src, dst, .. } => {
            mark(src, used);
            mark(dst, used);
        }
        Inst::Call { args, dst, .. } => {
            for a in args {
                mark(a, used);
            }
            mark(dst, used);
        }
        Inst::JumpIfFalse { cond, .. } | Inst::JumpIfTrue { cond, .. } => {
            mark(cond, used);
        }
        Inst::Bind { src, .. } => {
            mark(src, used);
        }
        Inst::LoadLocal { dst, .. } => {
            mark(dst, used);
        }
        Inst::Const { .. } => {}
        Inst::Jump { .. } => {}
        Inst::Return { value } => {
            if let Some(v) = value {
                mark(v, used);
            }
        }
        Inst::Phi { sources, .. } => {
            for (v, _) in sources {
                mark(v, used);
            }
        }
        Inst::Copy { src, .. } => {
            mark(src, used);
        }
    }
}

fn read_terminator(term: &Terminator, used: &mut HashSet<usize>) {
    match term {
        Terminator::Jump { .. }
        | Terminator::Unreachable
        | Terminator::Break { .. }
        | Terminator::Continue { .. } => {}
        Terminator::JumpIf { cond, .. } => {
            mark(cond, used);
        }
        Terminator::Return { value } => {
            if let Some(v) = value {
                mark(v, used);
            }
        }
    }
}

fn mark(value: &Value, used: &mut HashSet<usize>) {
    if let Value::Register(n) = value {
        used.insert(*n);
    }
}

/// The register defined by an instruction, if any.
fn dst_of(inst: &Inst) -> Option<Value> {
    match inst {
        Inst::Add { dst, .. }
        | Inst::Sub { dst, .. }
        | Inst::Mul { dst, .. }
        | Inst::Div { dst, .. }
        | Inst::Mod { dst, .. }
        | Inst::Eq { dst, .. }
        | Inst::Ne { dst, .. }
        | Inst::Lt { dst, .. }
        | Inst::Le { dst, .. }
        | Inst::Gt { dst, .. }
        | Inst::Ge { dst, .. }
        | Inst::And { dst, .. }
        | Inst::Or { dst, .. }
        | Inst::Neg { dst, .. }
        | Inst::Not { dst, .. }
        | Inst::Load { dst, .. }
        | Inst::Const { dst, .. }
        | Inst::Copy { dst, .. }
        | Inst::LoadLocal { dst, .. } => Some(dst.clone()),
        Inst::Call { dst, .. } => Some(dst.clone()),
        Inst::Bind { .. }
        | Inst::Store { .. }
        | Inst::Jump { .. }
        | Inst::JumpIfFalse { .. }
        | Inst::JumpIfTrue { .. }
        | Inst::Return { .. }
        | Inst::Phi { .. } => None,
    }
}

/// Pure instructions (no side effects, result consumed only via their dst).
fn is_pure(inst: &Inst) -> bool {
    matches!(
        inst,
        Inst::Add { .. }
            | Inst::Sub { .. }
            | Inst::Mul { .. }
            | Inst::Div { .. }
            | Inst::Mod { .. }
            | Inst::Eq { .. }
            | Inst::Ne { .. }
            | Inst::Lt { .. }
            | Inst::Le { .. }
            | Inst::Gt { .. }
            | Inst::Ge { .. }
            | Inst::Neg { .. }
            | Inst::Not { .. }
            | Inst::Load { .. }
    )
}

use std::collections::HashSet;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn block(id: &str, insts: Vec<Inst>, term: Terminator) -> Block {
        Block {
            id: id.to_string(),
            insts,
            terminator: Some(term),
        }
    }

    fn module(blocks: Vec<(&str, Vec<Inst>, Terminator)>) -> MirModule {
        let blocks: HashMap<String, Block> = blocks
            .into_iter()
            .map(|(id, insts, term)| (id.to_string(), block(id, insts, term)))
            .collect();
        let entry = blocks.keys().next().cloned().unwrap_or_default();
        MirModule {
            blocks,
            entry,
            globals: Vec::new(),
            functions: Vec::new(),
        }
    }

    #[test]
    fn test_constant_folding_add() {
        let mut m = module(vec![(
            "entry",
            vec![
                Inst::Const {
                    dst: Value::Register(0),
                    imm: Immediate::I64(2),
                },
                Inst::Const {
                    dst: Value::Register(1),
                    imm: Immediate::I64(3),
                },
                Inst::Add {
                    dst: Value::Register(2),
                    lhs: Value::Register(0),
                    rhs: Value::Register(1),
                },
            ],
            Terminator::Return {
                value: Some(Value::Register(2)),
            },
        )]);
        optimize(&mut m).unwrap();
        let insts = &m.blocks["entry"].insts;
        // The Add should be folded into a single Const(5).
        let folded = insts.iter().any(|inst| {
            matches!(
                inst,
                Inst::Const {
                    dst: Value::Register(2),
                    imm: Immediate::I64(5),
                }
            )
        });
        assert!(
            folded,
            "expected Add(2,3) folded to Const(5), got {insts:?}"
        );
    }

    #[test]
    fn test_copy_propagation() {
        let mut m = module(vec![(
            "entry",
            vec![
                Inst::Const {
                    dst: Value::Register(0),
                    imm: Immediate::I64(7),
                },
                Inst::Store {
                    dst: Value::Register(2),
                    offset: 0,
                    src: Value::Register(0),
                },
            ],
            Terminator::Return {
                value: Some(Value::Register(2)),
            },
        )]);
        optimize(&mut m).unwrap();
        let insts = &m.blocks["entry"].insts;
        // Register 0's use in the Store should be replaced by Const(7).
        assert!(
            insts.iter().any(|inst| matches!(
                inst,
                Inst::Store {
                    src: Value::Immediate(Immediate::I64(7)),
                    ..
                }
            )),
            "expected copy propagation, got {insts:?}"
        );
        // Register 0 is now dead; its defining Const should be removed.
        assert!(
            insts.iter().all(|inst| !matches!(
                inst,
                Inst::Const {
                    dst: Value::Register(0),
                    ..
                }
            )),
            "expected dead Const(0) removed, got {insts:?}"
        );
    }

    #[test]
    fn test_dead_code_elimination() {
        let mut m = module(vec![(
            "entry",
            vec![
                Inst::Const {
                    dst: Value::Register(0),
                    imm: Immediate::I64(1),
                },
                Inst::Const {
                    dst: Value::Register(1),
                    imm: Immediate::I64(2),
                },
                // Register 1 is used; register 0 is dead.
                Inst::Add {
                    dst: Value::Register(2),
                    lhs: Value::Register(1),
                    rhs: Value::Register(1),
                },
            ],
            Terminator::Return {
                value: Some(Value::Register(2)),
            },
        )]);
        optimize(&mut m).unwrap();
        let insts = &m.blocks["entry"].insts;
        assert!(
            insts.iter().all(|inst| !matches!(
                inst,
                Inst::Const {
                    dst: Value::Register(0),
                    ..
                }
            )),
            "expected dead Const(0) removed, got {insts:?}"
        );
    }

    #[test]
    fn test_common_subexpression_elimination() {
        // Use Loads (not folded by constant folding) so CSE sees duplicates.
        let mut m = module(vec![(
            "entry",
            vec![
                Inst::Const {
                    dst: Value::Register(0),
                    imm: Immediate::I64(100),
                },
                Inst::Load {
                    dst: Value::Register(1),
                    src: Value::Register(0),
                    offset: 0,
                },
                Inst::Load {
                    dst: Value::Register(2),
                    src: Value::Register(0),
                    offset: 0,
                },
            ],
            Terminator::Return {
                value: Some(Value::Register(2)),
            },
        )]);
        optimize(&mut m).unwrap();
        let block = &m.blocks["entry"];
        // Second Load should be gone from insts.
        assert!(
            block.insts.iter().all(|inst| !matches!(
                inst,
                Inst::Load {
                    dst: Value::Register(2),
                    ..
                }
            )),
            "expected duplicate Load removed, got {block:?}"
        );
        // Return terminator should use register 1 now.
        assert!(
            matches!(
                block.terminator,
                Some(Terminator::Return {
                    value: Some(Value::Register(1)),
                })
            ),
            "expected return to use register 1, got {block:?}"
        );
    }
}
