p = r"C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\codegen.rs"
s = open(p).read()
old = "            let block = &blocks[block_id];"
new = "            let block = match blocks.get(block_id) { Some(b) => b, None => { eprintln!(\"DEBUG missing block_id={:?}; num_blocks={}\", block_id, blocks.len()); for k in blocks.keys() { eprintln!(\"  block key: {:?}\", k); } panic!(\"missing block in order\"); } };"
assert old in s, "old not found at line 375"
open(p, "w").write(s.replace(old, new, 1))
print("replaced indexing")
