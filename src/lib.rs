//! Compiler-target description.
//!
//! Describes an ISA in its role as a compiler target -- ABI, calling
//! convention, register classes, type widths -- as opposed to its role as
//! a hardware specification (which lives in `sw-isa-core`).
//!
//! Trait surface follows `gen-isa/docs/design.md` Sec 3.

#![no_std]

use sw_isa_core::Architecture;

/// A compiler target: an ISA plus the conventions for using it.
pub trait Target {
    type Arch: Architecture;
    type CallConv: CallingConvention<Self::Arch>;

    /// Width of `ty` in target bytes (or address-units, if word-addressed).
    fn type_width(ty: PrimType) -> usize;

    /// Alignment of `ty` in target bytes.
    fn type_alignment(ty: PrimType) -> usize;

    const STACK_GROWS: StackDirection;
    const POINTER_BITS: u32;
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PrimType {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    Ptr,
    Bool,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum StackDirection {
    Down,
    Up,
}

/// Per-target calling convention.
pub trait CallingConvention<A: Architecture> {
    /// Argument registers in order. Args beyond this go on the stack.
    fn arg_regs() -> &'static [A::Register];
    /// Register holding scalar return value.
    fn return_reg() -> A::Register;
    /// Caller-saved registers (volatile across calls).
    fn caller_saved() -> &'static [A::Register];
    /// Callee-saved registers (preserved across calls).
    fn callee_saved() -> &'static [A::Register];
    /// Frame pointer, if used.
    fn frame_pointer() -> Option<A::Register>;
    /// Stack pointer.
    fn stack_pointer() -> A::Register;
    /// Stack alignment at call boundary.
    const STACK_ALIGNMENT: usize;
}

/// Per-target register classes for the allocator.
pub trait RegisterClasses<A: Architecture> {
    /// Registers usable for general-purpose integer values.
    fn gpr() -> &'static [A::Register];
    /// Registers reserved (cannot be allocated).
    fn reserved() -> &'static [A::Register];
    /// Register pairs that must be allocated together (1130 ACC+EXT).
    fn fixed_pairs() -> &'static [(A::Register, A::Register)] {
        &[]
    }
}
