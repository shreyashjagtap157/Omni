p = 'src/compiler/src/codegen.rs'
lines = open(p, encoding='utf-8').read().split(chr(10))

# 1) Insert phi collection + edge_source_regs after the live_in.insert(entry...) line.
anchor = '        live_in.insert(entry.to_string(), HashSet::new());'
anchor_idx = None
for i, l in enumerate(lines):
    if l.strip() == anchor.strip():
        anchor_idx = i
        break
assert anchor_idx is not None, 'anchor not found'

insert_block = '''        // Collect phi info and force phi destination registers to be live-in
        // block parameters (they are fed by block-call arguments on each edge).
        let mut phi_info: HashMap<String, Vec<(usize, Vec<(usize, String)>)>> = HashMap::new();
        for (bid, block) in blocks {
            let mut phis = Vec::new();
            for inst in &block.insts {
                if let Inst::Phi { dst, sources } = inst {
                    if let Value::Register(dst_reg) = dst {
                        live_in
                            .get_mut(bid)
                            .unwrap()
                            .insert(*dst_reg);
                        phis.push((*dst_reg, sources.clone()));
                    }
                }
            }
            if !phis.is_empty() {
                phi_info.insert(bid.clone(), phis);
            }
        }

        // Re-run liveness once more so phi dst regs propagate as live-in.
        let mut changed = true;
        while changed {
            changed = false;
            for bid in blocks.keys() {
                let mut out = HashSet::new();
                if let Some(succ) = succs.get(bid) {
                    for s in succ {
                        if let Some(sin) = live_in.get(s) {
                            out.extend(sin.iter().cloned());
                        }
                    }
                }
                let mut new_in: HashSet<usize> = early_reads
                    .get(bid)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .collect();
                let block_defs = defs.get(bid).cloned().unwrap_or_default();
                for r in &out {
                    if !block_defs.contains(r) {
                        new_in.insert(*r);
                    }
                }
                let old_in = live_in.get(bid).cloned().unwrap_or_default();
                let old_out = live_out.get(bid).cloned().unwrap_or_default();
                if new_in != old_in || out != old_out {
                    changed = true;
                }
                live_in.insert(bid.clone(), new_in);
                live_out.insert(bid.clone(), out);
            }
        }
        live_in.insert(entry.to_string(), HashSet::new());

        // Block parameters for each block: registers live at entry whose
        // definition is on a predecessor edge, in deterministic order.
        let mut block_param_regs: HashMap<String, Vec<usize>> = HashMap::new();
        for bid in blocks.keys() {
            let mut regs: Vec<usize> =
                live_in.get(bid).cloned().unwrap_or_default().into_iter().collect();
            regs.sort_unstable();
            regs.dedup();
            block_param_regs.insert(bid.clone(), regs);
        }

        // For each edge (source -> target), the source register to pass for
        // each block-parameter position of `target`. Phi destination
        // parameters take their source value from the edge they came from.
        let mut edge_source_regs: HashMap<(String, String), Vec<usize>> = HashMap::new();
        for (target, preds_list) in &preds {
            for source in preds_list {
                let mut srcs = Vec::new();
                for &reg in block_param_regs.get(target).cloned().unwrap_or_default().iter() {
                    let mut src = reg;
                    if let Some(phis) = phi_info.get(target) {
                        for (dst, sources) in phis {
                            if *dst == reg {
                                for (sreg, sblock) in sources {
                                    if sblock == source {
                                        src = *sreg;
                                        break;
                                    }
                                }
                                break;
                            }
                        }
                    }
                    srcs.push(src);
                }
                edge_source_regs.insert((source.clone(), target.clone()), srcs);
            }
        }

        // Append block parameters to every block that needs them.'''

# Replace the original block: from '// Block parameters for each block...' through '// Append block parameters...' 
# Find the start of that original block.
start_block = None
for i in range(anchor_idx + 1, len(lines)):
    if lines[i].strip().startswith('// Block parameters for each block'):
        start_block = i
        break
assert start_block is not None, 'start block not found'
# Find end: the line '        // Append block parameters to every block that needs them.'
end_block = None
for i in range(start_block, len(lines)):
    if lines[i].strip().startswith('// Append block parameters to every block'):
        end_block = i
        break
assert end_block is not None, 'end block not found'

lines[anchor_idx+1:end_block+1] = insert_block.split(chr(10))
open(p, 'w', encoding='utf-8').write(chr(10).join(lines))
print('Part 1 done: phi info + edge source regs inserted')
