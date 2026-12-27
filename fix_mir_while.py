p = r'C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\mir.rs'
s = open(p).read()
old = '''
                // Body jumps back to the header to re-check the condition.
                let body_block_obj = Block {
                    id: body_block.clone(),
                    insts: std::mem::take(&mut self.current_insts),
                    terminator: Some(Terminator::Jump {
                        target: header_block.clone(),
                    }),
                };
                self.blocks.insert(body_block.clone(), body_block_obj);
'''
new = '''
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
'''
if old in s:
    s = s.replace(old, new, 1)
    open(p, 'w').write(s)
    print('PATCH APPLIED')
else:
    print('OLD TEXT NOT FOUND')
