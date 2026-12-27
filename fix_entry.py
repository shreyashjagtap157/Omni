path = r"C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\codegen.rs"
text = open(path, "r", encoding="utf-8").read()
old = "        for bid in blocks.keys() {\n            let mut regs: Vec<usize> =\n"
insert = "            // The entry block has no predecessors, so it receives no\n            // edge-passed block parameters: its live-in values are the\n            // function parameters, bound separately via\n            // append_block_params_for_function_params above.\n            if bid == entry {\n                block_param_regs.insert(bid.clone(), Vec::new());\n                continue;\n            }\n"
new = "        for bid in blocks.keys() {\n" + insert + "            let mut regs: Vec<usize> =\n"
if old in text:
    text = text.replace(old, new, 1)
    open(path, "w", encoding="utf-8").write(text)
    print("REPLACED")
else:
    print("OLD_NOT_FOUND")

