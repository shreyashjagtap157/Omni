# Experimental: Capability-Oriented Programming (COP) Paradigm

> **Lifecycle State (§3.3):** **Research candidate / Experimental** — Not part of the current Stage A/B baseline. Do not treat as implemented or verified.

**Status:** Draft v17 (for future experimental evaluation)  
**Scope:** Surface paradigm, core calculus, effect/capability/region rules, and domain profiles for Omni.

---

## 1. Summary

COP makes behavior, failure, authority, and resource use explicit in the type of each function. Data is defined by record and sum types. Behavior attaches through `impl` blocks and `trait`s, never inheritance. Effects, capabilities, budgets, and contracts appear in signatures. Values are immutable by default. Concurrency is structured. Replay, audit, and sandboxing follow from the effect system rather than from separate tooling.

---

## 2. Principles

1. **Composition over inheritance.** (Design)
2. **Effects are visible.** Failure, I/O, mutation of external state, nondeterminism, and resource use appear in signatures. (Design)
3. **Immutable by default.** Mutation requires `mut` and stays local unless moved into a tracked cell. (Design)
4. **No ambient authority.** Every resource is reached through a capability value. (Design)
5. **Bounded lifetimes.** Tasks, regions, sessions, and linear resources have static scopes. (Design)
6. **Contracts are interface.** Pre/postconditions and invariants are checked statically where possible, at runtime at boundaries otherwise. (Proposed)
7. **Nondeterminism is an effect.** Code without a nondeterminism effect is deterministic given its inputs, enabling sound replay. (Design)

---

## 3. Core Calculus & Typing

- **Usage (`π ∈ {0, 1, ω}`):** Erased (`0`), linear (`1`), unrestricted (`ω`).
- **Effect rows (`ε`):** `∅ | {E1, ..., En} | ε ∪ ε' | ρ`.
- **Regions (`Reg<r, τ>`):** Bulk deallocation at scope exit; escape check covers closure environments; multi-shot continuations (`k ≥ 2`) may not capture region values (U1).
- **Capabilities (`Cap<R>`):** Attenuation (`narrow`) is monotone; no ambient authority.

---

## 4. Domain Profiles

| Profile | Restrictions | Required guarantees |
|---|---|---|
| `dev` | None | Standard checks |
| `service` | Public budgets; no `Panic` in public APIs | Structured concurrency; audit hooks |
| `safety` | No `dyn`; no unbounded loops/recursion; no `Panic` in public APIs | Budgets on every path; range checks; replay |
| `flight` | `safety` + `sync` regions only for control code; static memory layout | Worst-case time/memory per tick; requirement traceability |
| `secure` | No ambient authority; capability-only I/O; `Unsafe` requires review tag | Attenuated capabilities; audit of capability use |

---

## 5. Validation & Next Steps

- **Current evidence:** Toy Python consistency checkers (linear usage, effects/regions, multi-shot S3, region-under-multi-shot U1) pass on hand-written cases.
- **Required before stabilization (§18):**
  1. Mechanize core calculus (progress, preservation, linearity, effect discipline, region safety, capability safety, replay determinism) in Rocq + Iris.
  2. Build a reference interpreter for the core calculus.
  3. Validate evidence-passing and replay overhead against C/Rust/Ada baselines.
