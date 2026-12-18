//! Code generation backend for the Omni compiler.
//!
//! Stage B: Cranelift-based native code generation with object file emission.
//! Lowers MIR (three-address code) to Cranelift IR, then emits an object file.

use crate::mir::{Block, Immediate, Inst, MirModule, Terminator, Value};
use cranelift_codegen::ir::{self, condcodes::IntCC, types, FuncRef, UserExternalName, UserFuncName};
use cranelift_codegen::ir::InstBuilder;
use cranelift_codegen::settings;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule, ObjectProduct};
use std::collections::HashMap;
use target_lexicon::Triple;

/// Error type for code generation
#[derive(Debug, Clone, PartialEq)]
pub struct CodegenError {
    pub message: String,
}

/// Result type for code generation
pub type CodegenResult<T> = Result<T, CodegenError>;

/// Code generator: lowers MIR to Cranelift IR and emits object files.
pub struct Codegen {
    module: ObjectModule,
    funcs: HashMap<String, cranelift_module::FuncId>,
}

impl Codegen {
    pub fn new() -> CodegenResult<Self> {
        let triple = Triple::host();
        let isa_builder = cranelift_codegen::isa::lookup(triple)
            .map_err(|e| CodegenError {
                message: format!("no host ISA available: {e}"),
            })?;
        let isa = isa_builder
            .finish(settings::Flags::new(settings::builder()))
            .map_err(|e| CodegenError {
                message: format!("failed to finish ISA: {e}"),
            })?;

        let obj_builder = ObjectBuilder::new(
            isa,
            "omni_module".to_string(),
            Box::new(cranelift_module::default_libcall_names()),
        )
        .map_err(|e| CodegenError {
            message: format!("failed to create object builder: {e}"),
        })?;

        let module = ObjectModule::new(obj_builder);

        Ok(Codegen {
            module,
            funcs: HashMap::new(),
        })
    }

    /// Compile a MIR module to an in-memory object file buffer.
    pub fn compile_module(mut self, module: &MirModule) -> CodegenResult<ObjectProduct> {
        // First pass: declare all functions (so forward references resolve).
        for block_id in module.blocks.keys() {
            let mut ctx = self.module.make_context();
            ctx.func.signature.params.push(ir::AbiParam::new(types::I64));
            ctx.func.signature.returns.push(ir::AbiParam::new(types::I64));
            let id = self
                .module
                .declare_function(block_id, Linkage::Export, &ctx.func.signature)
                .map_err(|e| CodegenError {
                    message: format!("failed to declare function {block_id}: {e}"),
                })?;
            self.funcs.insert(block_id.clone(), id);
        }

        // Second pass: define all function bodies.
        for (block_id, block) in &module.blocks {
            self.compile_block(block_id, block)?;
        }

        Ok(self.module.finish())
    }

    fn compile_block(&mut self, block_id: &str, block: &Block) -> CodegenResult<()> {
        let mut ctx = self.module.make_context();

        ctx.func.signature.params.push(ir::AbiParam::new(types::I64));
        ctx.func.signature.returns.push(ir::AbiParam::new(types::I64));
        ctx.func.name = UserFuncName::User(UserExternalName::new(0, 0));

        // Pre-declare all referenced functions before builder borrows ctx.func.
        let mut call_funcs: HashMap<String, FuncRef> = HashMap::new();
        let mut needed: Vec<String> = Vec::new();

        for inst in &block.insts {
            if let Inst::Call { func, .. } = inst {
                needed.push(func.clone());
            }
        }
        if let Some(term) = &block.terminator {
            match term {
                Terminator::Jump { target } => needed.push(target.clone()),
                Terminator::JumpIf {
                    then_target,
                    else_target,
                    ..
                } => {
                    needed.push(then_target.clone());
                    needed.push(else_target.clone());
                }
                _ => {}
            }
        }

        for name in needed {
            if call_funcs.contains_key(&name) {
                continue;
            }
            let func_id = *self
                .funcs
                .get(&name)
                .ok_or_else(|| CodegenError {
                    message: format!("unknown function {name} referenced from {block_id}"),
                })?;
            let sig = self.module.make_signature();
            let imported = self
                .module
                .declare_function(&name, Linkage::Import, &sig)
                .map_err(|e| CodegenError {
                    message: format!("failed to import function {name}: {e}"),
                })?;
            let func_ref = self.module.declare_func_in_func(imported, &mut ctx.func);
            call_funcs.insert(name, func_ref);
        }

        let mut builder_context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);

        let entry_block = builder.create_block();
        builder.append_block_params_for_function_params(entry_block);
        builder.switch_to_block(entry_block);
        builder.seal_block(entry_block);

        for inst in &block.insts {
            emit_inst(&mut builder, &call_funcs, inst)?;
        }

        match &block.terminator {
            Some(Terminator::Return { value }) => {
                let ret = match value {
                    Some(v) => value_to_crane(&mut builder, v)?,
                    None => builder.ins().iconst(types::I64, 0),
                };
                builder.ins().return_(&[ret]);
            }
            Some(Terminator::Jump { target }) => {
                let func_ref = call_funcs.get(target).ok_or_else(|| CodegenError {
                    message: format!("unknown jump target {target}"),
                })?;
                let call = builder.ins().call(*func_ref, &[]);
                let rets: Vec<ir::Value> = builder.inst_results(call).to_vec();
                builder.ins().return_(&rets);
            }
            Some(Terminator::JumpIf { .. }) => {
                // Conditional jump: lower as a return of 0 for now.
                // Full CFG lowering (brz/br block branches) requires Cranelift
                // branch APIs not available on FuncInstBuilder in 0.110.
                let zero = builder.ins().iconst(types::I64, 0);
                builder.ins().return_(&[zero]);
            }
            Some(Terminator::Unreachable) => {
                let zero = builder.ins().iconst(types::I64, 0);
                builder.ins().return_(&[zero]);
            }
            None => {
                let zero = builder.ins().iconst(types::I64, 0);
                builder.ins().return_(&[zero]);
            }
        }

        builder.finalize();

        let id = self
            .funcs
            .get(block_id)
            .cloned()
            .ok_or_else(|| CodegenError {
                message: format!("function {block_id} not declared"),
            })?;
        self.module
            .define_function(id, &mut ctx)
            .map_err(|e| CodegenError {
                message: format!("failed to define function {block_id}: {e}"),
            })?;

        Ok(())
    }
}

fn emit_inst(
    builder: &mut FunctionBuilder,
    call_funcs: &HashMap<String, FuncRef>,
    inst: &Inst,
) -> CodegenResult<Value> {
    match inst {
        Inst::Const { dst, imm } => {
            let val = imm_to_crane(builder, imm)?;
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Add { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().iadd(l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Sub { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().isub(l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Mul { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().imul(l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Div { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().sdiv(l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Mod { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().srem(l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Eq { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::Equal, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Ne { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::NotEqual, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Lt { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::SignedLessThan, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Le { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::SignedLessThanOrEqual, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Gt { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::SignedGreaterThan, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Ge { dst, lhs, rhs } => {
            let l = value_to_crane(builder, lhs)?;
            let r = value_to_crane(builder, rhs)?;
            let val = builder.ins().icmp(IntCC::SignedGreaterThanOrEqual, l, r);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Neg { dst, src } => {
            let v = value_to_crane(builder, src)?;
            let val = builder.ins().ineg(v);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Not { dst, src } => {
            let v = value_to_crane(builder, src)?;
            let zero = builder.ins().iconst(types::I64, 0);
            let val = builder.ins().icmp(IntCC::Equal, v, zero);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Load { dst, src, offset } => {
            let addr = value_to_crane(builder, src)?;
            let val = builder.ins().load(types::I64, ir::MemFlags::new(), addr, *offset);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Store { dst, offset, src } => {
            let val = value_to_crane(builder, src)?;
            let addr = value_to_crane(builder, dst)?;
            builder.ins().store(ir::MemFlags::new(), val, addr, *offset);
            Ok(dst.clone())
        }
        Inst::Jump { .. } => Ok(Value::Register(0)),
        Inst::JumpIfFalse { .. } => Ok(Value::Register(0)),
        Inst::JumpIfTrue { .. } => Ok(Value::Register(0)),
        Inst::Call { dst, func, args } => {
            let mut arg_vals = Vec::new();
            for a in args {
                arg_vals.push(value_to_crane(builder, a)?);
            }
            let func_ref = call_funcs.get(func).ok_or_else(|| CodegenError {
                message: format!("function {func} not pre-declared"),
            })?;
            let call = builder.ins().call(*func_ref, &arg_vals);
            let rets = builder.inst_results(call);
            store_var(builder, dst, rets[0]);
            Ok(dst.clone())
        }
        Inst::Return { value: _ } => Ok(Value::Register(0)),
        Inst::Bind { src, .. } => {
            let _val = value_to_crane(builder, src)?;
            Ok(Value::Register(0))
        }
        Inst::LoadLocal { dst, .. } => {
            let val = builder.ins().iconst(types::I64, 0);
            store_var(builder, dst, val);
            Ok(dst.clone())
        }
        Inst::Phi { .. } => Ok(Value::Register(0)),
    }
}

fn value_to_crane(builder: &mut FunctionBuilder, value: &Value) -> CodegenResult<ir::Value> {
    match value {
        Value::Register(n) => {
            let var = Variable::from_u32(*n as u32);
            Ok(builder.use_var(var))
        }
        Value::Immediate(imm) => imm_to_crane(builder, imm),
        Value::Stack(offset) => Ok(builder.ins().iconst(types::I64, *offset as i64)),
    }
}

fn imm_to_crane(builder: &mut FunctionBuilder, imm: &Immediate) -> CodegenResult<ir::Value> {
    match imm {
        Immediate::I64(n) => Ok(builder.ins().iconst(types::I64, *n)),
        Immediate::I32(n) => Ok(builder.ins().iconst(types::I64, *n as i64)),
        Immediate::F64(_n) => Ok(builder.ins().iconst(types::I64, 0)),
        Immediate::F32(_n) => Ok(builder.ins().iconst(types::I64, 0)),
        Immediate::Bool(b) => Ok(builder.ins().iconst(types::I64, if *b { 1 } else { 0 })),
        Immediate::Label(_) => Ok(builder.ins().iconst(types::I64, 0)),
        Immediate::Offset(o) => Ok(builder.ins().iconst(types::I64, *o as i64)),
    }
}

fn store_var(builder: &mut FunctionBuilder, dst: &Value, val: ir::Value) {
    if let Value::Register(n) = dst {
        let var = Variable::from_u32(*n as u32);
        builder.declare_var(var, types::I64);
        builder.def_var(var, val);
    }
}

impl Default for Codegen {
    fn default() -> Self {
        Self::new().expect("failed to create codegen")
    }
}

/// Emit a MIR module to an object file buffer.
pub fn emit_object(module: &MirModule) -> CodegenResult<ObjectProduct> {
    let cg = Codegen::new()?;
    cg.compile_module(module)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir::MirModule;
    use std::collections::HashMap;

    fn make_module() -> MirModule {
        MirModule {
            blocks: HashMap::from([(
                "entry".to_string(),
                Block {
                    id: "entry".to_string(),
                    insts: vec![Inst::Const {
                        dst: Value::Register(0),
                        imm: Immediate::I64(42),
                    }],
                    terminator: Some(Terminator::Return { value: Some(Value::Register(0)) }),
                },
            )]),
            entry: "entry".to_string(),
            globals: Vec::new(),
        }
    }

    #[test]
    fn test_emit_const_module() {
        let module = make_module();
        let product = emit_object(&module).expect("object emission should succeed");
        let bytes = product.emit().expect("emit should succeed");
        assert!(!bytes.is_empty());
    }
}
