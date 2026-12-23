//! Profiling support for the Omni compiler.
//!
//! When the `--profile` flag is passed, the MIR instrumentation pass inserts
//! a call to `__omni_profile_block(block_id)` at the entry of every basic
//! block. The function is declared as an imported symbol by codegen and is
//! expected to be provided by the profiling runtime, which increments a
//! per-block counter and can dump results on demand.

use crate::mir::{Inst, MirModule, Value};

/// Name of the profiling counter function called at each block entry.
const PROFILE_FUNC: &str = "__omni_profile_block";

/// Instrument a MIR module by inserting a profiling call at the start of
/// every basic block. Returns the module with instrumentation added.
pub fn instrument(module: &mut MirModule) {
    for block in module.blocks.values_mut() {
        let block_id = block.id.clone();

        // Build the argument: immediate integer hash of the block id so the
        // runtime can distinguish blocks. Use a simple FNV-1a hash.
        let block_hash = fnv1a_64(block_id.as_bytes()) as i64;
        let arg = Value::Immediate(crate::mir::Immediate::I64(block_hash));

        // Insert the profiling call as the first instruction of the block.
        let dst = Value::Register(0); // scratch; result unused
        block.insts.insert(
            0,
            Inst::Call {
                dst,
                func: PROFILE_FUNC.to_string(),
                args: vec![arg],
            },
        );

        // If the block previously ended with a terminator that references
        // registers, the inserted call uses register 0 which is clobbered.
        // Register 0 is a scratch register by convention in the builder.
    }
}

/// FNV-1a 64-bit hash of a byte slice.
fn fnv1a_64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instrument_adds_call_per_block() {
        use crate::mir::{Block, MirModule, Terminator};
        use std::collections::HashMap;

        let block = Block {
            id: "entry".to_string(),
            insts: vec![],
            terminator: Some(Terminator::Return { value: None }),
        };
        let mut module = MirModule {
            blocks: HashMap::from([("entry".to_string(), block)]),
            entry: "entry".to_string(),
            globals: Vec::new(),
            functions: Vec::new(),
        };

        instrument(&mut module);

        let block = &module.blocks["entry"];
        assert_eq!(block.insts.len(), 1);
        match &block.insts[0] {
            Inst::Call { func, args, .. } if func == PROFILE_FUNC && args.len() == 1 => {}
            other => panic!("expected profiling call, got {other:?}"),
        }
    }

    #[test]
    fn test_fnv1a_is_deterministic() {
        assert_eq!(fnv1a_64(b"entry"), fnv1a_64(b"entry"));
        assert_ne!(fnv1a_64(b"entry"), fnv1a_64(b"else"));
    }
}
