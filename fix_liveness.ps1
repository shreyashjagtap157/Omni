$path = "C:\Users\siddh\Downloads\ABC\Omni\src\compiler\src\codegen.rs"
$text = [System.IO.File]::ReadAllText($path)
$newBlock = @"
        // Collect phi info: phi destination registers are block parameters
        // (fed by block-call arguments on each incoming edge). Block
        // parameters themselves are derived below from early_reads plus
        // these phi destinations, not from a separate liveness fixpoint.
        let mut phi_info: HashMap<String, Vec<(usize, Vec<(Value, String)>)>> = HashMap::new();
        for (bid, block) in blocks {
            let mut phis = Vec::new();
            for inst in &block.insts {
                if let Inst::Phi { dst, sources } = inst {
                    if let Value::Register(dst_reg) = dst {
                        phis.push((*dst_reg, sources.clone()));
                    }
                }
            }
            if !phis.is_empty() {
                phi_info.insert(bid.clone(), phis);
            }
        }
"@
$pattern = "(?s)        // Backward dataflow:.*        live_in\.insert\(entry\.to_string\(\), HashSet::new\(\)\);";
$newText = [regex]::Replace($text, $pattern, $newBlock)
if ($newText -eq $text) { "NO_CHANGE" } else { "CHANGED" }
[System.IO.File]::WriteAllText($path, $newText)

