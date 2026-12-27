p = 'src/compiler/src/mir.rs'
lines = open(p, encoding='utf-8').read().split(chr(10))

start = None
for i, l in enumerate(lines):
    if l.strip() == 'Stmt::While { condition, body } => {':
        start = i
        break
assert start is not None, 'while arm start not found'

end = None
for i in range(start, len(lines)):
    if lines[i].strip() == 'Stmt::Break => {':
        end = i
        break
assert end is not None, 'while arm end not found'

print(f'Replacing lines {start+1} to {end} (1-indexed)')

new_arm = '''            Stmt::While { condition, body } => {
                let body_block = format!("while_body{}", self.block_ids);
                self.block_ids += 1;
                let recheck_block = format!("while_recheck{}", self.block_ids);
                self.block_ids += 1;
                let exit_block = format!("while_exit{}", self.block_ids);
                self.block_ids += 1;

                // Push loop targets so break/continue inside the body can
                // target the condition re-check / exit blocks.
                self.loop_stack
                    .push((recheck_block.clone(), exit_block.clone()));

                // Snapshot variable bindings before the loop so we can build
                // SSA phi nodes at the loop join points (body entry and exit)
                // for loop-carried variables (defined before the loop and
                // re-defined in the body).
                let vars_pre_loop = self.vars.clone();

                // Current block ends with JumpIf(cond) -> body/exit.
                let parent_id = self.current_block.take().unwrap();
                let cond = self.emit_expr(condition)?;
                let parent_block = Block {
                    id: parent_id.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::JumpIf {
                        cond,
                        then_target: body_block.clone(),
                        else_target: exit_block.clone(),
                    }),
                };
                self.blocks.insert(parent_id.clone(), parent_block);

                // Body block: run statements. Loop-carried variables are
                // remapped to phi placeholders so reads inside the body see
                // the value from the edge that was actually taken (pre-loop
                // value on the first iteration, back-edge value afterwards).
                self.current_block = Some(body_block.clone());
                self.current_insts = Vec::new();
                let mut placeholders: std::collections::HashMap<String, Value> =
                    std::collections::HashMap::new();
                for (name, &pre_reg) in &vars_pre_loop {
                    let ph = self.next_reg();
                    placeholders.insert(name.clone(), ph.clone());
                    self.vars.insert(name.clone(), ph);
                }
                for s in body {
                    self.emit_stmt(s)?;
                }
                let post_vars = self.vars.clone();

                // Terminate the open body block so control reaches the
                // re-check block. A `break`/`continue` already finalized the
                // body (or left current_block on exit/recheck); a structured
                // statement such as `if` may have moved current_block to a
                // merge block, which we also route to the re-check.
                if let Some(ref current) = self.current_block {
                    if current == &body_block
                        || (current != &exit_block && current != &recheck_block)
                    {
                        self.finalize_block(Terminator::Jump {
                            target: recheck_block.clone(),
                        });
                    }
                }

                // Re-check block: JumpIf(cond) -> body / exit.
                self.current_block = Some(recheck_block.clone());
                self.current_insts = Vec::new();
                let cond = self.emit_expr(condition)?;
                let recheck_obj = Block {
                    id: recheck_block.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::JumpIf {
                        cond,
                        then_target: body_block.clone(),
                        else_target: exit_block.clone(),
                    }),
                };
                self.blocks.insert(recheck_block.clone(), recheck_obj);

                // Pop the loop targets now that the body is fully lowered.
                self.loop_stack.pop();

                // Insert body-entry phi nodes at the start of the body block
                // for every loop-carried variable that was reassigned in the
                // body. The phi merges the pre-loop value (from the parent
                // edge) with the last body value (from the back edge).
                let body_block_obj = self.blocks.get_mut(&body_block).unwrap();
                for (name, &pre_reg) in &vars_pre_loop {
                    let ph = &placeholders[name];
                    let post_reg = &post_vars[name];
                    // Variable not reassigned in the body: keep the pre-loop
                    // binding, discard the unused placeholder.
                    if post_reg == ph {
                        self.vars.insert(name.clone(), pre_reg.clone());
                        continue;
                    }
                    let phi_dst = self.next_reg();
                    body_block_obj.insts.insert(
                        0,
                        Inst::Phi {
                            dst: phi_dst.clone(),
                            sources: vec![
                                (pre_reg.clone(), parent_id.clone()),
                                (post_reg.clone(), recheck_block.clone()),
                            ],
                        },
                    );
                    self.vars.insert(name.clone(), phi_dst);
                }

                // Continue in exit block.
                self.current_block = Some(exit_block);
                self.current_insts = Vec::new();

                // Build SSA phi nodes at the loop exit for every loop-carried
                // variable that was reassigned in the loop body. On the
                // fall-through path (loop never executed) the variable holds
                // its pre-loop binding; on the back-edge path it holds the
                // last body value. The phi merges them so codegen can lower
                // via Cranelift block parameters.
                let post_phi_vars = self.vars.clone();
                for (name, pre_reg) in &vars_pre_loop {
                    let post_reg = match post_phi_vars.get(name) {
                        Some(r) => r,
                        None => continue,
                    };
                    if pre_reg == post_reg {
                        continue;
                    }
                    let phi_dst = self.next_reg();
                    self.current_insts.push(Inst::Phi {
                        dst: phi_dst.clone(),
                        sources: vec![
                            (pre_reg.clone(), parent_id.clone()),
                            (post_reg.clone(), recheck_block.clone()),
                        ],
                    });
                    self.vars.insert(name.clone(), phi_dst);
                }
            }'''

new_lines = new_arm.split(chr(10))
lines[start:end] = new_lines
open(p, 'w', encoding='utf-8').write(chr(10).join(lines))
print('DONE replaced while arm')
