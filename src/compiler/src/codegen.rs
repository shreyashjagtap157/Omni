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
        let mut param_counts: HashMap<String, usize> = HashMap::new();
        // Pre-scan all CALL expressions to determine the max arg count per
        // function name. Stage 1's code generator can emit the same function
        // with different arg counts due to dropped arguments; we declare each
        // function with the maximum arity so all calls can pad accordingly.
        for f in &module.functions {
            for block in f.blocks.values() {
                for inst in &block.insts {
                    if let Inst::Call { func, args, .. } = inst {
                        let current = param_counts.get(func).copied().unwrap_or(0);
                        param_counts.insert(func.clone(), current.max(args.len()));
                    }
                }
            }
        }
        for f in &module.functions {
            let param_count = *param_counts.get(&f.name).unwrap_or(&f.params.len());
            let mut sig = self.module.make_signature();
            for _ in 0..param_count {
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
            param_counts.insert(f.name.clone(), param_count);
        }

        // Compile each user-defined function.
        for f in &module.functions {
            let func_id = user_funcs[&f.name];
            self.compile_function_body(
                &f.blocks,
                &f.entry,
                f.params.len(),
                func_id,
                &user_funcs,
                &param_counts,
            )?;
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
        self.compile_function_body(
            &module.blocks,
            &module.entry,
            0,
            main_id,
            &user_funcs,
            &param_counts,
        )?;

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
        param_counts: &HashMap<String, usize>,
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

        // Canonical block order. Every entity numbering below (FuncRefs,
        // Cranelift blocks, phi edges) must be independent of HashMap's
        // randomized iteration order, or identical IR yields non-bit-identical
        // objects.
        let order = Self::layout_blocks_map(blocks, entry);

        let mut call_funcs: HashMap<String, (FuncRef, usize)> = HashMap::new();
        let mut user_names: Vec<&String> = user_funcs.keys().collect();
        user_names.sort();
        for name in user_names {
            let fid = user_funcs[name];
            let func_ref = self.module.declare_func_in_func(fid, &mut ctx.func);
            let param_count = *param_counts.get(name).unwrap_or(&0);
            call_funcs.insert(name.clone(), (func_ref, param_count));
        }
        for block_id in &order {
            let block = &blocks[block_id];
            for inst in &block.insts {
                if let Inst::Call { func, args, dst: _ } = inst {
                    if let Some((_, existing_count)) = call_funcs.get(func) {
                        if args.len() > *existing_count {
                            // Should not happen for well-formed IR, but handle gracefully
                            call_funcs.insert(func.clone(), (call_funcs[func].0, args.len()));
                        }
                        continue;
                    }
                    let mut sig = self.module.make_signature();
                    let param_count = *param_counts.get(func).unwrap_or(&args.len());
                    for _ in 0..param_count {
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
                    call_funcs.insert(func.clone(), (func_ref, param_count));
                }
            }
        }

        let mut builder_context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);
        let mut declared: HashSet<u32> = HashSet::new();

        let mut block_map: HashMap<String, ir::Block> = HashMap::new();
        for block_id in &order {
            let blk = builder.create_block();
            block_map.insert(block_id.clone(), blk);
        }

        let entry_blk = block_map.get(entry).cloned().ok_or_else(|| CodegenError {
            message: format!("entry block {entry} not found"),
        })?;
        // ---- Control-flow and liveness analysis for block parameters -----
        //
        // A block's live-in registers are values defined on a predecessor edge;
        // they must be passed as Cranelift block parameters (SSA phi inputs) so
        // cross-block reads see the right value.
        let mut preds: HashMap<String, Vec<String>> = HashMap::new();
        let mut succs: HashMap<String, Vec<String>> = HashMap::new();
        let mut early_reads: HashMap<String, Vec<usize>> = HashMap::new();
        let mut defs: HashMap<String, Vec<usize>> = HashMap::new();
        for bid in &order {
            let block = &blocks[bid];
            preds.entry(bid.clone()).or_default();
            succs.entry(bid.clone()).or_default();
            let mut early = Vec::new();
            let mut d = Vec::new();
            let mut defined_so_far: HashSet<usize> = HashSet::new();
            for inst in &block.insts {
                for r in inst_read_regs(inst) {
                    if !defined_so_far.contains(&r) {
                        early.push(r);
                    }
                }
                for r in inst_def_regs(inst) {
                    defined_so_far.insert(r);
                    d.push(r);
                }
            }
            if let Some(term) = &block.terminator {
                let tr: Vec<usize> = match term {
                    Terminator::JumpIf { cond, .. } => reg_of(cond),
                    Terminator::Return { value } => value.iter().flat_map(reg_of).collect(),
                    Terminator::Jump { .. }
                    | Terminator::Break { .. }
                    | Terminator::Continue { .. }
                    | Terminator::Unreachable => Vec::new(),
                };
                for r in tr {
                    if !defined_so_far.contains(&r) {
                        early.push(r);
                    }
                }
            }
            early_reads.insert(bid.clone(), early);
            defs.insert(bid.clone(), d);
            match &block.terminator {
                Some(Terminator::Jump { target }) => {
                    preds.entry(target.clone()).or_default().push(bid.clone());
                    succs.get_mut(bid).unwrap().push(target.clone());
                }
                Some(Terminator::JumpIf {
                    then_target,
                    else_target,
                    ..
                }) => {
                    preds
                        .entry(then_target.clone())
                        .or_default()
                        .push(bid.clone());
                    preds
                        .entry(else_target.clone())
                        .or_default()
                        .push(bid.clone());
                    succs.get_mut(bid).unwrap().push(then_target.clone());
                    succs.get_mut(bid).unwrap().push(else_target.clone());
                }
                Some(Terminator::Break { target }) | Some(Terminator::Continue { target }) => {
                    preds.entry(target.clone()).or_default().push(bid.clone());
                    succs.get_mut(bid).unwrap().push(target.clone());
                }
                _ => {}
            }
        }

        // Collect phi info: phi destination registers are block parameters
        // (fed by block-call arguments on each incoming edge). Block
        // parameters themselves are derived below from early_reads plus
        // these phi destinations, not from a separate liveness fixpoint.
        type PhiInfo = HashMap<String, Vec<(usize, Vec<(Value, String)>)>>;
        let mut phi_info: PhiInfo = HashMap::new();
        for (bid, block) in blocks {
            let mut phis = Vec::new();
            for inst in &block.insts {
                if let Inst::Phi {
                    dst: Value::Register(dst_reg),
                    sources,
                } = inst
                {
                    phis.push((*dst_reg, sources.clone()));
                }
            }
            if !phis.is_empty() {
                phi_info.insert(bid.clone(), phis);
            }
        }

        // Transitive liveness: a live-in register defined in a dominating
        // block must be threaded through every intermediate block as a block
        // parameter, otherwise cross-block reads (e.g. an outer loop variable
        // used after an inner loop) are undefined at the use site.
        let use_sets: HashMap<String, HashSet<usize>> = early_reads
            .iter()
            .map(|(k, v)| (k.clone(), v.iter().cloned().collect()))
            .collect();
        let def_sets: HashMap<String, HashSet<usize>> = defs
            .iter()
            .map(|(k, v)| (k.clone(), v.iter().cloned().collect()))
            .collect();
        let mut live_in: HashMap<String, HashSet<usize>> =
            blocks.keys().map(|b| (b.clone(), HashSet::new())).collect();
        let mut live_out: HashMap<String, HashSet<usize>> = live_in.clone();
        loop {
            let mut changed = false;
            for bid in blocks.keys() {
                let mut out: HashSet<usize> = HashSet::new();
                for succ in succs.get(bid).into_iter().flatten() {
                    out.extend(live_in.get(succ).into_iter().flatten().copied());
                    if let Some(phis) = phi_info.get(succ) {
                        for (_, sources) in phis {
                            let matched = sources
                                .iter()
                                .find(|(_, sblock)| sblock == bid)
                                .or_else(|| sources.get(1));
                            if let Some((Value::Register(r), _)) = matched {
                                out.insert(*r);
                            }
                        }
                    }
                }
                let mut lin = use_sets.get(bid).cloned().unwrap_or_default();
                let defs_b = def_sets.get(bid).cloned().unwrap_or_default();
                for r in &out {
                    if !defs_b.contains(r) {
                        lin.insert(*r);
                    }
                }
                if live_in.get(bid) != Some(&lin) || live_out.get(bid) != Some(&out) {
                    live_in.insert(bid.clone(), lin);
                    live_out.insert(bid.clone(), out);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        // Dominator-based availability filter (DBS-REQ-007): may-liveness can
        // propagate a register into a block where no definition reaches on
        // some incoming path (e.g. a value assigned only inside a loop body
        // and retained after the loop, read by a later phi). Such a register
        // has no value to pass on the entry edge. Keep a live-in register
        // only if some defining block dominates this block, or it is a phi
        // destination of this block.
        let dom: HashMap<String, HashSet<String>> = {
            let all: HashSet<String> = order.iter().cloned().collect();
            let mut dom: HashMap<String, HashSet<String>> = order
                .iter()
                .map(|b| {
                    (
                        b.clone(),
                        if b == entry {
                            HashSet::from([b.clone()])
                        } else {
                            all.clone()
                        },
                    )
                })
                .collect();
            let mut changed = true;
            while changed {
                changed = false;
                for bid in &order {
                    if bid == entry {
                        continue;
                    }
                    let ps = preds.get(bid).cloned().unwrap_or_default();
                    if ps.is_empty() {
                        continue;
                    }
                    let mut new_dom: Option<HashSet<String>> = None;
                    for p in &ps {
                        let dp = dom.get(p).cloned().unwrap_or_default();
                        new_dom = Some(match new_dom {
                            None => dp,
                            Some(cur) => cur.intersection(&dp).cloned().collect(),
                        });
                    }
                    let mut set = new_dom.unwrap_or_default();
                    set.insert(bid.clone());
                    if dom.get(bid) != Some(&set) {
                        dom.insert(bid.clone(), set);
                        changed = true;
                    }
                }
            }
            dom
        };
        let def_blocks_of: HashMap<usize, Vec<String>> = {
            let mut m: HashMap<usize, Vec<String>> = HashMap::new();
            for bid in &order {
                for r in defs.get(bid).into_iter().flatten() {
                    m.entry(*r).or_default().push(bid.clone());
                }
            }
            m
        };
        let available_at = |bid: &str, reg: usize| -> bool {
            if phi_info
                .get(bid)
                .is_some_and(|phis| phis.iter().any(|(dst, _)| *dst == reg))
            {
                return true;
            }
            let doms = dom.get(bid);
            def_blocks_of
                .get(&reg)
                .is_some_and(|dbs| dbs.iter().any(|db| doms.is_some_and(|d| d.contains(db))))
        };

        // Block parameters for each block: registers live at entry plus phi
        // destinations, in deterministic order.
        let mut block_param_regs: HashMap<String, Vec<usize>> = HashMap::new();
        for bid in blocks.keys() {
            // The entry block has no predecessors, so it receives no
            // edge-passed block parameters: its live-in values are the
            // function parameters, bound separately via
            // append_block_params_for_function_params above.
            if bid == entry {
                block_param_regs.insert(bid.clone(), Vec::new());
                continue;
            }
            let mut regs: Vec<usize> = live_in
                .get(bid)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|r| available_at(bid, *r))
                .collect();
            if let Some(phis) = phi_info.get(bid) {
                for (dst, _) in phis {
                    regs.push(*dst);
                }
            }
            regs.sort_unstable();
            regs.dedup();
            block_param_regs.insert(bid.clone(), regs);
        }

        // For each edge (source -> target), the source register to pass for
        // each block-parameter position of `target`. Phi destination
        // parameters take their source value from the edge they came from.
        let mut edge_source_regs: HashMap<(String, String), Vec<Value>> = HashMap::new();
        for (target, preds_list) in &preds {
            for source in preds_list {
                let mut srcs = Vec::new();
                for &reg in block_param_regs
                    .get(target)
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                {
                    let mut src = Value::Register(reg);
                    let mut found_source = false;
                    if let Some(phis) = phi_info.get(target) {
                        for (dst, sources) in phis {
                            if *dst == reg {
                                for (sreg, sblock) in sources {
                                    if sblock == source {
                                        // Keep the full Value: constant propagation
                                        // may have replaced a phi source with an immediate.
                                        src = sreg.clone();
                                        found_source = true;
                                        break;
                                    }
                                }
                                if found_source {
                                    break;
                                }
                            }
                        }
                    }
                    // If no phi source matched this edge's source block (e.g. Continue
                    // from an arbitrary sub-block inside a loop body), default to the
                    // back-edge source (second phi source) instead of the phi destination.
                    if !found_source {
                        // The phi has 2 sources: [0] = parent initial value, [1] = back-edge value
                        // Use back-edge source for Continue edges from inside the loop body.
                        if let Some(phis) = phi_info.get(target) {
                            for (dst, sources) in phis {
                                if *dst == reg {
                                    if let Some((sreg, _)) = sources.get(1) {
                                        src = sreg.clone();
                                    }
                                    break;
                                }
                            }
                        }
                        // If the register is defined in the source block, its value
                        // flows through unchanged on this edge.
                        // src stays as Value::Register(reg) for non-phi live-in
                        // registers; value_to_crane returns 0.0 if not defined
                        // on this edge.
                    }
                    srcs.push(src);
                }
                edge_source_regs.insert((source.clone(), target.clone()), srcs);
            }
        }

        // Append block parameters to every block that needs them.
        let mut block_param_values: HashMap<String, Vec<ir::Value>> = HashMap::new();
        for block_id in &order {
            let blk = *block_map.get(block_id).unwrap();
            let regs = block_param_regs.get(block_id).cloned().unwrap_or_default();
            let mut params = Vec::new();
            for _ in &regs {
                params.push(builder.append_block_param(blk, types::I64));
            }
            block_param_values.insert(block_id.clone(), params);
        }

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

            // Define live-in registers from their block parameters (SSA phi
            // inputs) so cross-block reads see the value from the edge taken.
            let regs = block_param_regs.get(block_id).cloned().unwrap_or_default();
            let params = block_param_values
                .get(block_id)
                .cloned()
                .unwrap_or_default();

            let mut defined: HashSet<u32> = entry_defined.clone();
            for (reg, &param) in regs.iter().zip(params.iter()) {
                let var = Variable::from_u32(*reg as u32);
                if declared.insert(*reg as u32) {
                    builder.declare_var(var, types::I64);
                }
                builder.def_var(var, param);
                defined.insert(*reg as u32);
            }

            for inst in &block.insts {
                if let Err(e) =
                    emit_inst(&mut builder, &mut declared, &mut defined, &call_funcs, inst)
                {
                    return Err(CodegenError {
                        message: format!("{} (block {}, inst {:?})", e.message, block_id, inst),
                    });
                }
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
                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        block_id,
                        &edge_source_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);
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
                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        block_id,
                        &edge_source_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);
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
                    let c = value_to_crane(&mut builder, &mut declared, &mut defined, cond)
                        .map_err(|e| CodegenError {
                            message: format!(
                                "{} (block {}, JumpIf cond {:?})",
                                e.message, block_id, cond
                            ),
                        })?;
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
                    let then_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        then_target,
                        block_id,
                        &edge_source_regs,
                    )?;
                    let else_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        else_target,
                        block_id,
                        &edge_source_regs,
                    )?;
                    let then_dest = builder.func.dfg.block_call(*then_blk, &then_args);
                    let else_dest = builder.func.dfg.block_call(*else_blk, &else_args);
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

        // Seal in canonical layout order: sealing order influences Cranelift
        // SSA value numbering, so HashMap iteration here made object output
        // non-reproducible for large modules.
        for block_id in &order {
            let blk = block_map[block_id];
            builder.seal_block(blk);
        }
        builder.finalize();

        self.module
            .define_function(func_id, &mut ctx)
            .map_err(|e| CodegenError {
                message: format!(
                    "failed to define module function func_id={}: {:?}",
                    func_id.as_u32(),
                    e
                ),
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

        // Deterministic order for blocks unreachable from the entry traversal.
        let mut leftover: Vec<&String> = blocks.keys().filter(|b| !placed.contains(*b)).collect();
        leftover.sort();
        for block_id in leftover {
            order.push(block_id.clone());
        }

        order
    }
}

fn emit_inst(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    call_funcs: &HashMap<String, (FuncRef, usize)>,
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
        Inst::And { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let zero = builder.ins().iconst(types::I64, 0);
            let false_tag = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let eq_zero = builder.ins().icmp(IntCC::Equal, l, zero);
            let eq_false_tag = builder.ins().icmp(IntCC::Equal, l, false_tag);
            // If l == 0 → false; else if l == TAG_BOOL_FALSE → false; else → rhs
            let sel1 = builder.ins().select(eq_zero, t, r);
            let val = builder.ins().select(eq_false_tag, t, sel1);
            store_var(builder, declared, defined, dst, val);
            Ok(dst.clone())
        }
        Inst::Or { dst, lhs, rhs } => {
            let l = value_to_crane(builder, declared, defined, lhs)?;
            let r = value_to_crane(builder, declared, defined, rhs)?;
            let zero = builder.ins().iconst(types::I64, 0);
            let false_tag = builder.ins().iconst(types::I64, TAG_BOOL_FALSE as i64);
            let t = builder.ins().iconst(types::I64, TAG_BOOL_TRUE as i64);
            let eq_zero = builder.ins().icmp(IntCC::Equal, l, zero);
            let eq_false_tag = builder.ins().icmp(IntCC::Equal, l, false_tag);
            // If l != 0 and l != TAG_BOOL_FALSE → true; else → rhs
            let sel1 = builder.ins().select(eq_zero, r, t);
            let val = builder.ins().select(eq_false_tag, r, sel1);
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
            let (func_ref, expected_args) = call_funcs.get(func).ok_or_else(|| CodegenError {
                message: format!("function {func} not pre-declared"),
            })?;
            // Strict arity: never pad missing arguments with 0.0. A call whose
            // argument count differs from the callee declaration is a codegen
            // error (goal §8 implementation integrity).
            if arg_vals.len() != *expected_args {
                return Err(CodegenError {
                    message: format!(
                        "call to {func} with {} args, declared {expected_args}",
                        arg_vals.len()
                    ),
                });
            }
            let call = builder.ins().call(*func_ref, &arg_vals);
            let rets = builder.inst_results(call);
            store_var(builder, declared, defined, dst, rets[0]);
            Ok(dst.clone())
        }
        Inst::Return { value: _ } => Ok(Value::Register(0)),
        Inst::Bind { name: _, src } => {
            let val = value_to_crane(builder, declared, defined, src)?;
            // Store the bound value in Cranelift's variable system so that
            // subsequent Variable(name) reads resolve correctly. Without this,
            // every variable read returns an undefined/zero value, breaking
            // let bindings entirely.
            if let Value::Register(n) = src {
                let var = Variable::from_u32(*n as u32);
                if declared.insert(*n as u32) {
                    builder.declare_var(var, types::I64);
                }
                builder.def_var(var, val);
                defined.insert(*n as u32);
            }
            Ok(src.clone())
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
        Inst::Phi { dst, .. } => Ok(dst.clone()),
    }
}

fn value_to_crane(
    builder: &mut FunctionBuilder,
    _declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    value: &Value,
) -> CodegenResult<ir::Value> {
    match value {
        Value::Register(n) => {
            let n = *n as u32;
            if !defined.contains(&n) {
                // Strict (DBS-REQ-007 resolved): live-in registers are
                // threaded as block parameters only when a definition
                // dominates the block (dominator filter in
                // compile_function_body), and loop-body-only bindings no
                // longer leak past loops in MIR. A read reaching here is a
                // genuine undefined-register error — never substitute 0.
                return Err(CodegenError {
                    message: format!("codegen: use of undefined register r{n}"),
                });
            }
            Ok(builder.use_var(Variable::from_u32(n)))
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

/// Collect the virtual registers defined by a MIR instruction (its `dst`).
fn inst_def_regs(inst: &Inst) -> Vec<usize> {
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
        | Inst::LoadLocal { dst, .. } => {
            if let Value::Register(n) = dst {
                vec![*n]
            } else {
                Vec::new()
            }
        }
        Inst::Call { dst, .. } => {
            if let Value::Register(n) = dst {
                vec![*n]
            } else {
                Vec::new()
            }
        }
        Inst::Phi { dst, .. } => {
            if let Value::Register(n) = dst {
                vec![*n]
            } else {
                Vec::new()
            }
        }
        Inst::Bind { .. }
        | Inst::Store { .. }
        | Inst::Jump { .. }
        | Inst::JumpIfFalse { .. }
        | Inst::JumpIfTrue { .. }
        | Inst::Return { .. } => Vec::new(),
    }
}

/// Collect the virtual registers read by a MIR instruction.
fn inst_read_regs(inst: &Inst) -> Vec<usize> {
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
        | Inst::Or { lhs, rhs, .. } => reg_of(lhs).into_iter().chain(reg_of(rhs)).collect(),
        Inst::Neg { src, .. } | Inst::Not { src, .. } => reg_of(src),
        Inst::Load { src, .. } => reg_of(src),
        Inst::Store { src, dst, .. } => reg_of(src).into_iter().chain(reg_of(dst)).collect(),
        Inst::Call { args, .. } => args.iter().flat_map(reg_of).collect(),
        Inst::JumpIfFalse { cond, .. } | Inst::JumpIfTrue { cond, .. } => reg_of(cond),
        Inst::Bind { src, .. } => reg_of(src),
        Inst::LoadLocal { .. } => Vec::new(),
        Inst::Const { .. } => Vec::new(),
        Inst::Jump { .. } => Vec::new(),
        Inst::Return { value } => value.iter().flat_map(reg_of).collect(),
        // Phi source registers are not early reads of this block; they are
        // passed as block-call arguments on specific incoming edges via
        // edge_source_regs. Only the phi destination is defined here.
        Inst::Phi { .. } => Vec::new(),
        Inst::Copy { src, .. } => reg_of(src),
    }
}

/// Extract the register index from a `Value`, if it is a virtual register.
fn reg_of(value: &Value) -> Vec<usize> {
    match value {
        Value::Register(n) => vec![*n],
        _ => Vec::new(),
    }
}

/// Compute the block-call argument values to pass from `source_block` to
/// `target`: one value per block-parameter register of `target`, in order.
/// For a phi destination parameter, the value passed is the phi's source
/// value on this edge; for an ordinary live-in parameter it is the
/// current block's value of that register.
fn block_call_args(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    target: &str,
    source_block: &str,
    edge_source_regs: &HashMap<(String, String), Vec<Value>>,
) -> CodegenResult<Vec<ir::Value>> {
    let mut args = Vec::new();
    for src in edge_source_regs
        .get(&(source_block.to_string(), target.to_string()))
        .cloned()
        .unwrap_or_default()
        .iter()
    {
        let val = value_to_crane(builder, declared, defined, src).map_err(|e| CodegenError {
            message: format!(
                "{} (edge {} -> {}, src {:?})",
                e.message, source_block, target, src
            ),
        })?;
        args.push(val);
    }
    Ok(args)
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
