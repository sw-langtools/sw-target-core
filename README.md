# sw-target-core

Compiler-target description traits for the sw-langtools toolchain.

## Role

Describes an ISA in its role as a **compiler target** -- ABI, calling
convention, register classes, type widths -- as opposed to its role as a
hardware specification (which lives in [`sw-isa-core`](https://github.com/sw-langtools/sw-isa-core)).

Defines:

- `Target` -- the per-target description trait.
- `PrimType` and type-width / alignment hooks.
- `CallingConvention<A>` -- arg regs, return reg, caller/callee-saved.
- `RegisterClasses<A>` -- allocator-visible register sets, including
  fixed pairs (e.g. IBM 1130 ACC+EXT).
- `StackDirection`.

Per-target crates (`sw-ibm1130-target`, `sw-cor24-target`, etc.) implement
`Target` for their concrete target type. The same ISA can have multiple
`Target` impls (different ABIs).

## Status

`0.1.0` skeleton. Trait surface from
[`gen-isa/docs/design.md`](https://github.com/sw-vibe-coding/gen-isa/blob/main/docs/design.md)
Sec 3. The surface evolves during IBM 1130 bring-up.

## Sibling layout

Cross-crate deps assume sibling clones at `~/github/sw-langtools/`. See
[`sw-isa-core`](https://github.com/sw-langtools/sw-isa-core) for the full
layout.

## License

MIT.
