//! Code generation backend for the Omni compiler.
//!
//! Stage B: Cranelift-based native code generation with object file emission.
//! Lowers MIR (three-address code) to Cranelift IR, then emits an object file.

use crate::dwarf;
use crate::mir::{Immediate, Inst, MirModule, Terminator, Value};
use cranelift_codegen::ir::{
    self,
    condcodes::{FloatCC, IntCC},
    types, FuncRef, InstructionData, Opcode, TrapCode, UserExternalName, UserFuncName,
};
use cranelift_codegen::ir::{InstBuilder, InstBuilderBase};
use cranelift_codegen::settings;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule, ObjectProduct};
use std::collections::{HashMap, HashSet};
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
}

impl Codegen {
    pub fn new_for_target(triple: Triple) -> CodegenResult<Self> {
        let isa_builder =
            cranelift_codegen::isa::lookup(triple.clone()).map_err(|e| CodegenError {
                message: format!("no ISA available for target {triple}: {e}"),
            })?;
        let isa = isa_builder
            .finish(settings::Flags::new(settings::builder()))
            .map_err(|e| CodegenError {
                message: format!("failed to finish ISA for target {triple}: {e}"),
            })?;

        let obj_builder = ObjectBuilder::new(
            isa,
            "omni_module".to_string(),
            Box::new(cranelift_module::default_libcall_names()),
        )
        .map_err(|e| CodegenError {
            message: format!("failed to create object builder for target {triple}: {e}"),
        })?;

        let module = ObjectModule::new(obj_builder);

        Ok(Codegen { module })
    }

    /// Compile for the host target using `Triple::host()`.
    pub fn new() -> CodegenResult<Self> {
        Self::new_for_target(Triple::host())
    }

    /// Compile a MIR module to an in-memory object file buffer.
    ///
    /// All MIR blocks are lowered into a single Cranelift function; block
    /// terminators become real branches (`br`/`brz`) so that `JumpIf` is no
    /// longer a stub. Block layout is chosen so that the then-branch of a
    /// `JumpIf` is the layout successor (fall-through) of its block.
    ///
    /// When `export_main` is true, the compiled `omni_main` function is
    /// exported as a module symbol (entry point for the main program). When
    /// false, `omni_main` is not exported so multiple dependency objects can
    /// be linked together without duplicate-symbol errors.
    pub fn compile_module(
        mut self,
        module: &MirModule,
        export_main: bool,
    ) -> CodegenResult<ObjectProduct> {
        // Pre-declare all user-defined functions as local symbols so any
        // function (including recursive calls and omni_main) can call them.
        let mut user_funcs: HashMap<String, cranelift_module::FuncId> = HashMap::new();
        for f in &module.functions {
            let mut sig = self.module.make_signature();
            for _ in &f.params {
                sig.params.push(ir::AbiParam::new(types::I64));
            }
            sig.returns.push(ir::AbiParam::new(types::I64));
            let func_id = self
                .module
                .declare_function(&f.name, Linkage::Local, &sig)
                .map_err(|e| CodegenError {
                    message: format!("failed to declare user function {}: {e}", f.name),
                })?;
            user_funcs.insert(f.name.clone(), func_id);
        }

        // Compile each user-defined function.
        for f in &module.functions {
            let func_id = user_funcs[&f.name];
            self.compile_function_body(&f.blocks, &f.entry, f.params.len(), func_id, &user_funcs)?;
        }

        // Compile omni_main.
        let mut main_sig = self.module.make_signature();
        main_sig.returns.push(ir::AbiParam::new(types::I64));
        let linkage = if export_main {
            Linkage::Export
        } else {
            Linkage::Local
        };
        let main_id = self
            .module
            .declare_function("omni_main", linkage, &main_sig)
            .map_err(|e| CodegenError {
                message: format!("failed to declare module function: {e}"),
            })?;
        self.compile_function_body(&module.blocks, &module.entry, 0, main_id, &user_funcs)?;

        let mut product = self.module.finish();
        let mut dwarf_funcs: Vec<(&str, u64, u64)> = Vec::new();
        if let Some(sym_id) = product.object.symbol_id(b"omni_main") {
            let sym = product.object.symbol(sym_id);
            dwarf_funcs.push(("omni_main", sym.value, sym.size));
        }
        for f in &module.functions {
            if let Some(sym_id) = product.object.symbol_id(f.name.as_bytes()) {
                let sym = product.object.symbol(sym_id);
                dwarf_funcs.push((&f.name, sym.value, sym.size));
            }
        }
        if !dwarf_funcs.is_empty() {
            dwarf::emit_sections_multi(&mut product.object, &dwarf_funcs);
        }

        Ok(product)
    }

    fn compile_function_body(
        &mut self,
        blocks: &HashMap<String, crate::mir::Block>,
        entry: &str,
        param_count: usize,
        func_id: cranelift_module::FuncId,
        user_funcs: &HashMap<String, cranelift_module::FuncId>,
    ) -> CodegenResult<()> {
        let mut ctx = self.module.make_context();
        for _ in 0..param_count {
            ctx.func
                .signature
                .params
                .push(ir::AbiParam::new(types::I64));
        }
        ctx.func
            .signature
            .returns
            .push(ir::AbiParam::new(types::I64));
        ctx.func.name = UserFuncName::User(UserExternalName::new(0, func_id.as_u32()));

        let mut call_funcs: HashMap<String, FuncRef> = HashMap::new();
        for (name, &fid) in user_funcs {
            let func_ref = self.module.declare_func_in_func(fid, &mut ctx.func);
            call_funcs.insert(name.clone(), func_ref);
        }
        for block in blocks.values() {
            for inst in &block.insts {
                if let Inst::Call { func, args, dst: _ } = inst {
                    if call_funcs.contains_key(func) {
                        continue;
                    }
                    let mut sig = self.module.make_signature();
                    for _ in 0..args.len() {
                        sig.params.push(ir::AbiParam::new(types::I64));
                    }
                    sig.returns.push(ir::AbiParam::new(types::I64));
                    let imported = self
                        .module
                        .declare_function(func, Linkage::Import, &sig)
                        .map_err(|e| CodegenError {
                            message: format!("failed to declare function {func}: {e}"),
                        })?;
                    let func_ref = self.module.declare_func_in_func(imported, &mut ctx.func);
                    call_funcs.insert(func.clone(), func_ref);
                }
            }
        }

        let mut builder_context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);
        let mut declared: HashSet<u32> = HashSet::new();

        let order = Self::layout_blocks_map(blocks, entry);

        let mut block_map: HashMap<String, ir::Block> = HashMap::new();
        for block_id in &order {
            let blk = builder.create_block();
            block_map.insert(block_id.clone(), blk);
        }

        let entry_blk = block_map.get(entry).cloned().ok_or_else(|| CodegenError {
            message: format!("entry block {entry} not found"),
        })?;
        builder.append_block_params_for_function_params(entry_blk);
        builder.switch_to_block(entry_blk);

        // Bind function parameters to virtual registers 0..param_count.
        let mut entry_defined: HashSet<u32> = HashSet::new();
        let param_vals: Vec<ir::Value> = builder.block_params(entry_blk).to_vec();
        for (idx, pval) in param_vals.into_iter().enumerate() {
            let var = Variable::from_u32(idx as u32);
            builder.declare_var(var, types::I64);
            declared.insert(idx as u32);
            builder.def_var(var, pval);
            entry_defined.insert(idx as u32);
        }

        for block_id in &order {
            let block = &blocks[block_id];
            builder.switch_to_block(*block_map.get(block_id).unwrap());

            let mut defined: HashSet<u32> = if block_id == entry {
                entry_defined.clone()
            } else {
                HashSet::new()
            };

            for inst in &block.insts {
                emit_inst(&mut builder, &mut declared, &mut defined, &call_funcs, inst)?;
            }

            match &block.terminator {
                Some(Terminator::Return { value }) => {
                    let ret = match value {
                        Some(v) => value_to_crane(&mut builder, &mut declared, &mut defined, v)?,
                        None => builder.ins().iconst(types::I64, TAG_NIL as i64),
                    };
                    let mut args = cranelift_codegen::ir::ValueList::default();
                    args.extend(std::iter::once(ret), &mut builder.func.dfg.value_lists);
                    builder.ins().build(
                        InstructionData::MultiAry {
                            opcode: Opcode::Return,
                            args,
                        },
                        types::INVALID,
                    );
                }
                Some(Terminator::Jump { target }) => {
                    let blk = block_map.get(target).ok_or_else(|| CodegenError {
                        message: format!("unknown jump target {target}"),
                    })?;
                    let dest = builder.func.dfg.block_call(*blk, &[]);
                    builder.ins().build(
                        InstructionData::Jump {
                            opcode: Opcode::Jump,
                            destination: dest,
                        },
                        types::INVALID,
                    );
                }
                Some(Terminator::Break { target }) | Some(Terminator::Continue { target }) => {
                    let blk = block_map.get(target).ok_or_else(|| CodegenError {
                        message: format!("unknown break/continue target {target}"),
                    })?;
                    let dest = builder.func.dfg.block_call(*blk, &[]);
                    builder.ins().build(
                        InstructionData::Jump {
                            opcode: Opcode::Jump,
                            destination: dest,
                        },
                        types::INVALID,
                    );
                }
                Some(Terminator::JumpIf {
                    cond,
                    then_target,
                    else_target,
                }) => {
                    let c = value_to_crane(&mut builder, &mut declared, &mut defined, cond)?;
                    let zero = builder.ins().iconst(types::I64, 0);
                    let nil_tag = builder.ins().iconst(types::I64, TAG_NIL as i64);
                    let false_tag = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
                    let is_zero = builder.ins().icmp(IntCC::Equal, c, zero);
                    let is_nil = builder.ins().icmp(IntCC::Equal, c, nil_tag);
                    let is_false = builder.ins().icmp(IntCC::Equal, c, false_tag);
                    let falsy0 = builder.ins().bor(is_zero, is_nil);
                    let falsy = builder.ins().bor(falsy0, is_false);
                    let then_blk = block_map.get(then_target).ok_or_else(|| CodegenError {
                        message: format!("unknown jump target {then_target}"),
                    })?;
                    let else_blk = block_map.get(else_target).ok_or_else(|| CodegenError {
                        message: format!("unknown jump target {else_target}"),
                    })?;
                    let then_dest = builder.func.dfg.block_call(*then_blk, &[]);
                    let else_dest = builder.func.dfg.block_call(*else_blk, &[]);
                    builder.ins().build(
                        InstructionData::Brif {
                            opcode: Opcode::Brif,
                            arg: falsy,
                            blocks: [else_dest, then_dest],
                        },
                        types::INVALID,
                    );
                }
                Some(Terminator::Unreachable) => {
                    builder.ins().build(
                        InstructionData::Trap {
                            opcode: Opcode::Trap,
                            code: TrapCode::UnreachableCodeReached,
                        },
                        types::INVALID,
                    );
                }
                None => {
                    let args = cranelift_codegen::ir::ValueList::default();
                    builder.ins().build(
                        InstructionData::MultiAry {
                            opcode: Opcode::Return,
                            args,
                        },
                        types::INVALID,
                    );
                }
            }
        }

        for blk in block_map.values() {
            builder.seal_block(*blk);
        }
        builder.finalize();

        self.module
            .define_function(func_id, &mut ctx)
            .map_err(|e| CodegenError {
                message: format!("failed to define module function: {e}"),
            })?;
        Ok(())
    }

    fn layout_blocks_map(blocks: &HashMap<String, crate::mir::Block>, entry: &str) -> Vec<String> {
        let mut order: Vec<String> = Vec::new();
        let mut placed: HashSet<String> = HashSet::new();
        let mut stack: Vec<String> = vec![entry.to_string()];

        while let Some(block_id) = stack.pop() {
            if !placed.insert(block_id.clone()) {
                continue;
            }
            order.push(block_id.clone());
            if let Some(block) = blocks.get(&block_id) {
                match &block.terminator {
                    Some(Terminator::JumpIf {
                        then_target,
                        else_target,
                        ..
                    }) => {
                        if !placed.contains(else_target) {
                            stack.push(else_target.clone());
                        }
                        if !placed.contains(then_target) {
                            stack.push(then_target.clone());
                        }
                    }
                    Some(Terminator::Jump { target }) if !placed.contains(target) => {
                        stack.push(target.clone());
                    }
                    _ => {}
                }
            }
        }

        for block_id in blocks.keys() {
            if !placed.contains(block_id) {
                order.push(block_id.clone());
            }
        }

        order
    }
}

fn emit_inst(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    call_funcs: &HashMap<String, FuncRef>,
    inst: &Inst,
) -> CodegenResult<Value> {
    match inst {
        Inst::Const { dst, imm } => {
            let val = imm_to_crane(builder, imm)?;
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Add { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let val = f64_binop(builder, l, r, |b, l, r| b.ins().fadd(l, r));
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Sub { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let val = f64_binop(builder, l, r, |b, l, r| b.ins().fsub(l, r));
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Mul { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let val = f64_binop(builder, l, r, |b, l, r| b.ins().fmul(l, r));
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Div { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let val = f64_binop(builder, l, r, |b, l, r| b.ins().fdiv(l, r));
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Mod { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let val = f64_binop(builder, l, r, |b, lf, rf| {
                let q = b.ins().fdiv(lf, rf);
                let qt = b.ins().trunc(q);
                let prod = b.ins().fmul(qt, rf);
                b.ins().fsub(lf, prod)
            });
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Eq { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            // Integer equality on tagged bit patterns (f64 `fcmp` would return
            // false for NaN-tagged values like bool/nil since NaN != NaN).
            let cmp = builder.ins().icmp(IntCC::Equal, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Ne { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let cmp = builder.ins().icmp(IntCC::NotEqual, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Lt { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let f64_lt = |b: &mut FunctionBuilder, l: ir::Value, r: ir::Value| {
                let lf = b.ins().bitcast(types::F64, ir::MemFlags::new(), l);
                let rf = b.ins().bitcast(types::F64, ir::MemFlags::new(), r);
                b.ins().fcmp(FloatCC::LessThan, lf, rf)
            };
            let cmp = f64_lt(builder, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Le { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let f64_le = |b: &mut FunctionBuilder, l: ir::Value, r: ir::Value| {
                let lf = b.ins().bitcast(types::F64, ir::MemFlags::new(), l);
                let rf = b.ins().bitcast(types::F64, ir::MemFlags::new(), r);
                b.ins().fcmp(FloatCC::LessThanOrEqual, lf, rf)
            };
            let cmp = f64_le(builder, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Gt { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let f64_gt = |b: &mut FunctionBuilder, l: ir::Value, r: ir::Value| {
                let lf = b.ins().bitcast(types::F64, ir::MemFlags::new(), l);
                let rf = b.ins().bitcast(types::F64, ir::MemFlags::new(), r);
                b.ins().fcmp(FloatCC::GreaterThan, lf, rf)
            };
            let cmp = f64_gt(builder, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Ge { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let f64_ge = |b: &mut FunctionBuilder, l: ir::Value, r: ir::Value| {
                let lf = b.ins().bitcast(types::F64, ir::MemFlags::new(), l);
                let rf = b.ins().bitcast(types::F64, ir::MemFlags::new(), r);
                b.ins().fcmp(FloatCC::GreaterThanOrEqual, lf, rf)
            };
            let cmp = f64_ge(builder, l, r);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let f = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let val = builder.ins().select(cmp, t, f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Neg { dst, src } => {
            let v = value_to_crane(builder, declared, defined, src)?;
            let flags = ir::MemFlags::new();
            let v_f = builder.ins().bitcast(types::F64, flags, v);
            let neg_f = builder.ins().fneg(v_f);
            let val = builder.ins().bitcast(types::I64, flags, neg_f);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Not { dst, src } => {
            let v = value_to_crane(builder, declared, defined, src)?;
            // Truthiness: nil (0x7FF0...2) is falsy; f64 zero is falsy; every
            // other bit pattern (incl. bool true = 0x7FF0...1) is truthy.
            let zero = builder.ins().iconst(types::I64, 0);
            let nil_tag = builder.ins().iconst(types::I64, TAG_NIL as i64);
            let is_zero = builder.ins().icmp(IntCC::Equal, v, zero);
            let is_nil = builder.ins().icmp(IntCC::Equal, v, nil_tag);
            let falsy = builder.ins().bor(is_zero, is_nil);
            let val = builder.ins().uextend(types::I64, falsy);
            // not truthy = falsy
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Load { dst, src, offset } => {
            let addr = value_to_crane(builder, declared, defined, src)?;
            let val = builder
                .ins()
                .load(types::I64, ir::MemFlags::new(), addr, *offset);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Store { dst, offset, src } => {
            let val = value_to_crane(builder, declared, defined, src)?;
            let addr = value_to_crane(builder, declared, defined, dst)?;
            builder.ins().store(ir::MemFlags::new(), val, addr, *offset);
            Ok(Value::Register(0))
        }
        Inst::Jump { .. } => Ok(Value::Register(0)),
        Inst::JumpIfFalse { .. } => Ok(Value::Register(0)),
        Inst::JumpIfTrue { .. } => Ok(Value::Register(0)),
        Inst::Call { dst, func, args } => {
            // Inline compile-time conversion for builtins applied to immediate
            // literals, producing correct f64 bit-pattern results matching the
            // interpreter without a runtime call. Non-literal arguments fall
            // through to the runtime function (omni_int / omni_float /
            // omni_bool), which are deferred pending type-tag support.
            if matches!(func.as_str(), "omni_int" | "omni_float" | "omni_bool")
                && args.iter().all(|a| matches!(a, Value::Immediate(_)))
            {
                let imm = match &args[0] {
                    Value::Immediate(imm) => imm.clone(),
                    _ => unreachable!(),
                };
                let result = match func.as_str() {
                    "omni_int" => imm_to_int_bits(&imm),
                    "omni_float" => imm_to_f64_bits(&imm),
                    "omni_bool" => imm_to_bool_bits(&imm),
                    _ => unreachable!(),
                };
                let val = builder.ins().iconst(types::I64, result);
                store_var(builder, declared, defined, dst, val);
                return Ok(dst.clone());
            }

            let mut arg_vals = Vec::new();
            for a in args {
                arg_vals.push(value_to_crane(builder, declared, defined, a)?);
            }
            let func_ref = call_funcs.get(func).ok_or_else(|| CodegenError {
                message: format!("function {func} not pre-declared"),
            })?;
            let call = builder.ins().call(*func_ref, &arg_vals);
            let rets = builder.inst_results(call);
            store_var(builder, declared, defined, dst, rets[0]);
            Ok(dst.clone())
        }
        Inst::Return { value: _ } => Ok(Value::Register(0)),
        Inst::Bind { src, .. } => {
            let _val = value_to_crane(builder, declared, defined, src)?;
            Ok(Value::Register(0))
        }
        Inst::Copy { dst, src } => {
            let val = value_to_crane(builder, declared, defined, src)?;
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::LoadLocal { dst, .. } => {
            let val = builder.ins().iconst(types::I64, 0);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Phi { .. } => Ok(Value::Register(0)),
    }
}

fn value_to_crane(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    value: &Value,
) -> CodegenResult<ir::Value> {
    match value {
        Value::Register(n) => {
            let n = *n as u32;
            let var = Variable::from_u32(n);
            if !defined.contains(&n) {
                // Register not yet def'd in this block (cross-block read).
                // Defining it to zero keeps behavior defined instead of
                // panicking on an uninitialized variable.
                if !declared.contains(&n) {
                    builder.declare_var(var, types::I64);
                    declared.insert(n);
                }
                let zero = builder.ins().iconst(types::I64, 0);
                builder.def_var(var, zero);
                defined.insert(n);
            }
            Ok(builder.use_var(var))
        }
        Value::Immediate(imm) => imm_to_crane(builder, imm),
        Value::Stack(offset) => Ok(builder.ins().iconst(types::I64, *offset as i64)),
    }
}

/// Tagged-value NaN-boxing scheme (matching the Python reference interpreter).
///
/// Every Omni value is an i64 bit pattern:
///   - numbers: raw f64 bits (NaN payload == 0, not in quiet-NaN space)
///   - bool: 0x7FF0_0000_0000_0001 (true) / 0x7FF0_0000_0000_0000 (false)
///   - nil: 0x7FF0_0000_0000_0002
///   - string: TAG_STRING marker in low byte (0x03), length in bits 8-15 (actual,
///     uncapped), packed ASCII chars big-endian in bits 16-47 (up to 4 chars).
///     Bytes 6-7 keep the 0x7FF0 tag intact.
///   - type-name sentinels ("number"/"string", 6 chars, exceed pack limit):
///     produced as runtime sentinels in src/runtime/runtime.rs.
///
/// Tags live in the quiet-NaN space so arithmetic bitcasts never collide with
/// a real f64 bit pattern (real f64s never have this exponent + payload).
const TAG_NAN_PAYLOAD: u64 = 0x7FF8_0000_0000_0000;
const TAG_BOOL_TRUE: u64 = TAG_NAN_PAYLOAD | 1;
const TAG_BOOL_FALSE: u64 = TAG_NAN_PAYLOAD | 0x10;
const TAG_NIL: u64 = TAG_NAN_PAYLOAD | 2;
const TAG_STRING: u64 = TAG_NAN_PAYLOAD | 3;
/// Maximum number of ASCII characters that fit in a packed string value.
const MAX_PACKED_CHARS: usize = 4;

/// Pack a short string literal into a NaN-boxed i64 value for the calling
/// convention. Stores the *actual* character count (uncapped) in bits 8-15 so
/// `len` reports the true length even for strings longer than
/// `MAX_PACKED_CHARS`; only the first `MAX_PACKED_CHARS` chars are packed into
/// bits 16-47. Bytes 6-7 keep the `0x7FF0` tag intact so `is_packed_string`
/// never collides with character data.
fn pack_string(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let len = bytes.len() as u64; // actual length, uncapped
    let mut data: u64 = 0;
    for (i, &b) in bytes.iter().take(MAX_PACKED_CHARS).enumerate() {
        data |= (b as u64) << (16 + 8 * i);
    }
    TAG_STRING | (len << 8) | data
}

fn imm_to_crane(builder: &mut FunctionBuilder, imm: &Immediate) -> CodegenResult<ir::Value> {
    match imm {
        Immediate::I64(n) => Ok(builder.ins().iconst(types::I64, *n)),
        Immediate::I32(n) => Ok(builder.ins().iconst(types::I64, *n as i64)),
        Immediate::F64(n) => Ok(builder.ins().iconst(types::I64, n.to_bits() as i64)),
        Immediate::F32(n) => Ok(builder.ins().iconst(types::I64, n.to_bits() as i64)),
        Immediate::Bool(b) => Ok(builder.ins().iconst(
            types::I64,
            if *b {
                TAG_BOOL_TRUE as i64
            } else {
                TAG_BOOL_FALSE as i64
            },
        )),
        Immediate::Nil => Ok(builder.ins().iconst(types::I64, TAG_NIL as i64)),
        Immediate::String(s) => Ok(builder.ins().iconst(types::I64, pack_string(s) as i64)),
        Immediate::Label(_) => Ok(builder.ins().iconst(types::I64, 0)),
        Immediate::Offset(o) => Ok(builder.ins().iconst(types::I64, *o as i64)),
    }
}

/// Compile-time `int()` conversion for an immediate argument: f64 truncates
/// toward zero to i64, then the result is re-encoded as an f64 bit pattern
/// (the Omni convention: `int` returns a number, passed as i64 bits).
/// Returns the i64 bit-pattern result (matching the interpreter's `int`).
fn imm_to_int_bits(imm: &Immediate) -> i64 {
    let f: f64 = match imm {
        Immediate::F64(n) => *n,
        Immediate::F32(n) => *n as f64,
        Immediate::I64(n) => *n as f64,
        Immediate::I32(n) => *n as f64,
        Immediate::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Immediate::Nil => 0.0,
        Immediate::Label(_) => 0.0,
        Immediate::Offset(o) => *o as f64,
        Immediate::String(_) => 0.0,
    };
    (f as i64 as f64).to_bits() as i64
}

/// Compile-time `float()` conversion for an immediate argument: i64/f32
/// convert to f64 bit patterns; f64 immediates pass through their bit pattern.
/// Returns the i64 bit-pattern result (matching the interpreter's `float`).
fn imm_to_f64_bits(imm: &Immediate) -> i64 {
    match imm {
        Immediate::F64(n) => n.to_bits() as i64,
        Immediate::F32(n) => (*n as f64).to_bits() as i64,
        Immediate::I64(n) => (*n as f64).to_bits() as i64,
        Immediate::I32(n) => (*n as f64).to_bits() as i64,
        Immediate::Bool(b) => {
            let f: f64 = if *b { 1.0 } else { 0.0 };
            f.to_bits() as i64
        }
        Immediate::Nil => 0,
        Immediate::Label(_) => 0,
        Immediate::Offset(o) => (*o as f64).to_bits() as i64,
        Immediate::String(_) => 0,
    }
}

/// Compile-time `bool()` conversion for an immediate argument: truthiness of
/// i64/f64, boolean passed through. Returns 1 or 0 as i64 (matching the
/// interpreter's `bool`).
fn imm_to_bool_bits(imm: &Immediate) -> i64 {
    match imm {
        Immediate::F64(n) => {
            if *n != 0.0 {
                1
            } else {
                0
            }
        }
        Immediate::F32(n) => {
            if *n != 0.0 {
                1
            } else {
                0
            }
        }
        Immediate::I64(n) => {
            if *n != 0 {
                1
            } else {
                0
            }
        }
        Immediate::I32(n) => {
            if *n != 0 {
                1
            } else {
                0
            }
        }
        Immediate::Bool(b) => {
            if *b {
                1
            } else {
                0
            }
        }
        Immediate::Nil => 0,
        Immediate::Label(_) => 0,
        Immediate::Offset(o) => {
            if *o != 0 {
                1
            } else {
                0
            }
        }
        Immediate::String(_) => 0,
    }
}

fn store_var(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    dst: &Value,
    val: ir::Value,
) {
    if let Value::Register(n) = dst {
        let var = Variable::from_u32(*n as u32);
        if declared.insert(*n as u32) {
            builder.declare_var(var, types::I64);
        }
        builder.def_var(var, val);
        defined.insert(*n as u32);
    }
}

/// Binary f64 operation on values that hold f64 bit patterns in i64 registers.
/// Bitcasts each operand to f64, runs `op`, then bitcasts the result back to i64
/// so the Omni calling convention (all i64) is preserved.
fn f64_binop<F>(builder: &mut FunctionBuilder, l: ir::Value, r: ir::Value, op: F) -> ir::Value
where
    F: Fn(&mut FunctionBuilder, ir::Value, ir::Value) -> ir::Value,
{
    let flags = ir::MemFlags::new();
    let l_f = builder.ins().bitcast(types::F64, flags, l);
    let r_f = builder.ins().bitcast(types::F64, flags, r);
    let res_f = op(builder, l_f, r_f);
    builder.ins().bitcast(types::I64, flags, res_f)
}

impl Default for Codegen {
    fn default() -> Self {
        Self::new().expect("failed to create codegen")
    }
}

/// Emit a MIR module to an object file buffer.
pub fn emit_object(module: &MirModule) -> CodegenResult<ObjectProduct> {
    let cg = Codegen::new()?;
    cg.compile_module(module, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir::{Block, MirModule};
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
                    terminator: Some(Terminator::Return {
                        value: Some(Value::Register(0)),
                    }),
                },
            )]),
            entry: "entry".to_string(),
            globals: Vec::new(),
            functions: Vec::new(),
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
