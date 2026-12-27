p = r"C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\codegen.rs"
s = open(p).read()
old = "            let block = &blocks[block_id];"
marker = "DEBUG_MISSING_BLOCK"
new = old + "\r\n            if !blocks.contains_key(block_id) { eprintln!(\"DEBUG missing block_id={:?} num_blocks={}\", block_id, blocks.len()); panic!(\"missing block\"); }"
assert old in s
open(p, "w").write(s.replace(old, new, 1))
print("done")
