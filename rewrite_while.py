p = 'src/compiler/src/mir.rs'
lines = open(p, encoding='utf-8').read().split(chr(10))

start = None
for i, l in enumerate(lines):
    if l.strip() == 'Stmt::While { condition, body } => {':
        start = i
        break
assert start is not None, 'start not found'
end = None
for i in range(start, len(lines)):
    if lines[i].strip() == 'Stmt::Break => {':
        end = i
        break
assert end is not None, 'end not found'

print(f'Replacing while arm lines {start+1} to {end}')

new_arm = '''            Stmt::While { condition, body } => {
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

                // ---- Header block: phis + condition ----
                // Create the phi destination registers before emitting the
                // condition so the condition reads the phi destinations (the
                // current loop-carried values) rather than undefined registers.
                let mut phi_specs: Vec<(String, Value, Value)> = Vec::new();
                for (name, pre_reg) in &vars_pre_loop {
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
                    insts: std::mem::take(&mut self.current_insts),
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

                // Body jumps back to the header to re-check the condition.
                let body_block_obj = Block {
                    id: body_block.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::Jump {
                        target: header_block.clone(),
                    }),
                };
                self.blocks.insert(body_block.clone(), body_block_obj);

                // Insert the phi instructions at the start of the header block,
                // merging the pre-loop value (from the parent edge) with the
                // back-edge value produced by the body (from the body edge).
                let header_block_obj = self.blocks.get_mut(&header_block).unwrap();
                for (name, phi_dst, pre_reg) in &phi_specs {
                    let back_edge_src = post_vars.get(name).unwrap();
                    header_block_obj.insts.insert(0, Inst::Phi {
                        dst: phi_dst.clone(),
                        sources: vec![
                            (pre_reg.clone(), parent_id.clone()),
                            (back_edge_src.clone(), body_block.clone()),
                        ],
                    });
                }

                // Continue in exit block.
                self.current_block = Some(exit_block);
                self.current_insts = Vec::new();

                // After the loop, each loop-carried variable holds the value
                // computed by the last iteration (a persistent register), so
                // reads after the loop resolve correctly.
                for (name, _phi_dst, pre_reg) in &phi_specs {
                    let post_reg = post_vars.get(name);
                    match post_reg {
                        Some(post_reg) if post_reg != pre_reg => {
                            self.vars.insert(name.clone(), post_reg.clone());
                        }
                        _ => {
                            // Not reassigned in the body: keep the pre-loop
                            // binding.
                            self.vars.insert(name.clone(), pre_reg.clone());
                        }
                    }
                }
            }'''

new_lines = new_arm.split(chr(10))
lines[start:end] = new_lines
open(p, 'w', encoding='utf-8').write(chr(10).join(lines))
print('DONE: while arm replaced with header-block SSA')
