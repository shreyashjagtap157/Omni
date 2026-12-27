p = 'src/compiler/src/codegen.rs'
lines = open(p, encoding='utf-8').read().split('\n')

for i, l in enumerate(lines):
    if l.strip() == 'let mut reads: HashMap<String, Vec<usize>> = HashMap::new();':
        lines[i] = '        let mut early_reads: HashMap<String, Vec<usize>> = HashMap::new();'
        break

start = None
for i, l in enumerate(lines):
    if 'let mut r = Vec::new();' in l and 'd.extend(inst_def_regs' in chr(10).join(lines[i:i+6]):
        start = i
        break
assert start is not None, 'collection block not found'
end = None
for i in range(start, start+30):
    if 'defs.insert(bid.clone(), d);' in lines[i]:
        end = i
        break
assert end is not None, 'end not found'

new_block = [
'            let mut early = Vec::new();',
'            let mut d = Vec::new();',
'            let mut defined_so_far: HashSet<usize> = HashSet::new();',
'            for inst in &block.insts {',
'                for r in inst_read_regs(inst) {',
'                    if !defined_so_far.contains(&r) {',
'                        early.push(r);',
'                    }',
'                }',
'                for r in inst_def_regs(inst) {',
'                    defined_so_far.insert(r);',
'                    d.push(r);',
'                }',
'            }',
'            if let Some(term) = &block.terminator {',
'                let tr: Vec<usize> = match term {',
'                    Terminator::JumpIf { cond, .. } => reg_of(cond),',
'                    Terminator::Return { value } => value.iter().flat_map(reg_of).collect(),',
'                    Terminator::Jump { .. }',
'                    | Terminator::Break { .. }',
'                    | Terminator::Continue { .. }',
'                    | Terminator::Unreachable => Vec::new(),',
'                };',
'                for r in tr {',
'                    if !defined_so_far.contains(&r) {',
'                        early.push(r);',
'                    }',
'                }',
'            }',
'            early_reads.insert(bid.clone(), early);',
'            defs.insert(bid.clone(), d);',
]
lines[start:end+1] = new_block

for i, l in enumerate(lines):
    if 'live_in[B] = reads[B] U' in l:
        lines[i] = l.replace('reads[B]', 'early_reads[B]')
for i, l in enumerate(lines):
    if 'new_in: HashSet<usize> = reads' in l:
        lines[i] = l.replace('reads', 'early_reads')

for i in range(len(lines)-1, -1, -1):
    if lines[i].strip() == '}' and 295 < i < 330:
        if 'changed = true' in chr(10).join(lines[max(0,i-6):i]):
            lines.insert(i+1, '        // The entry block has no predecessors, so it has no live-in block')
            lines.insert(i+2, '        // parameters (function parameters are handled separately above).')
            lines.insert(i+3, '        live_in.insert(entry.clone(), HashSet::new());')
            break

open(p, 'w', encoding='utf-8').write(chr(10).join(lines))
print('DONE')
