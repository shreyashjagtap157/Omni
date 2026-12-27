p = 'src/compiler/src/codegen.rs'
s = open(p, encoding='utf-8').read()

# 1) Replace block_call_args definition.
old_fn = '''/// Compute the block-call argument values to pass from the current block to
/// 	arget: one value per live-in register of 	arget, in block-parameter
/// order. Each argument is the current block\'s value for that register (its
/// own definition, or its block parameter if live-in here).
fn block_call_args(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    target: &str,
    block_param_regs: &HashMap<String, Vec<usize>>,
) -> CodegenResult<Vec<ir::Value>> {
    let mut args = Vec::new();
    for &reg in block_param_regs
        .get(target)
        .cloned()
        .unwrap_or_default()
        .iter()
    {
        let val = value_to_crane(builder, declared, defined, &Value::Register(reg))?;
        args.push(val);
    }
    Ok(args)
}'''

new_fn = '''/// Compute the block-call argument values to pass from `source_block` to
/// `target`: one value per block-parameter register of `target`, in order.
/// For a phi destination parameter, the value passed is the phi\'s source
/// value on this edge; for an ordinary live-in parameter it is the
/// current block\'s value of that register.
fn block_call_args(
    builder: &mut FunctionBuilder,
    declared: &mut HashSet<u32>,
    defined: &mut HashSet<u32>,
    target: &str,
    source_block: &str,
    block_param_regs: &HashMap<String, Vec<usize>>,
    edge_source_regs: &HashMap<(String, String), Vec<usize>>,
) -> CodegenResult<Vec<ir::Value>> {
    let mut args = Vec::new();
    for &src_reg in edge_source_regs
        .get(&(source_block.to_string(), target.to_string()))
        .cloned()
        .unwrap_or_default()
        .iter()
    {
        let val = value_to_crane(builder, declared, defined, &Value::Register(src_reg))?;
        args.push(val);
    }
    Ok(args)
}'''

assert old_fn in s, 'block_call_args fn not found'
s = s.replace(old_fn, new_fn, 1)

# 2) Update call sites. Each calls block_call_args(builder, &mut declared, &mut defined, target, &block_param_regs)
#    Need to add source_block and &edge_source_regs.
# Jump terminator: block_call_args(&mut builder, &mut declared, &mut defined, target, &block_param_regs)
old_jump = '''                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        &block_param_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);'''
new_jump = '''                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        block_id,
                        &block_param_regs,
                        &edge_source_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);'''
assert old_jump in s, 'jump call site not found'
s = s.replace(old_jump, new_jump, 1)

# Break/Continue terminator: same pattern but source is block_id too.
old_bc = '''                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        &block_param_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);'''
new_bc = '''                    let args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        target,
                        block_id,
                        &block_param_regs,
                        &edge_source_regs,
                    )?;
                    let dest = builder.func.dfg.block_call(*blk, &args);'''
assert old_bc in s, 'break/continue call site not found'
s = s.replace(old_bc, new_bc, 1)

# JumpIf terminator: two calls, then_target and else_target, source = block_id.
old_ji = '''                    let then_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        then_target,
                        &block_param_regs,
                    )?;
                    let else_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        else_target,
                        &block_param_regs,
                    )?;'''
new_ji = '''                    let then_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        then_target,
                        block_id,
                        &block_param_regs,
                        &edge_source_regs,
                    )?;
                    let else_args = block_call_args(
                        &mut builder,
                        &mut declared,
                        &mut defined,
                        else_target,
                        block_id,
                        &block_param_regs,
                        &edge_source_regs,
                    )?;'''
assert old_ji in s, 'jumpif call site not found'
s = s.replace(old_ji, new_ji, 1)

open(p, 'w', encoding='utf-8').write(s)
print('Part 2 done: block_call_args updated')
