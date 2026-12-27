p = r"C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\codegen.rs"
s = open(p).read()
old = "            let block = &blocks[block_id];"
new = "            let block = blocks.get(block_id).unwrap_or_else(|| { eprintln!(\"DEBUG MISSING block_id={:?}; blocks_keys={:?}\", block_id, blocks.keys().collect::<Vec<_>>()); panic!(\"missing block\"); });"
assert old in s, "old not found"
open(p, "w").write(s.replace(old, new, 1))
print("debug added")
