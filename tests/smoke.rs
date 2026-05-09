use sw_target_core::{PrimType, StackDirection};

#[test]
fn prim_type_variants_compile() {
    let _ = [
        PrimType::I8,
        PrimType::I16,
        PrimType::I32,
        PrimType::I64,
        PrimType::U8,
        PrimType::U16,
        PrimType::U32,
        PrimType::U64,
        PrimType::Ptr,
        PrimType::Bool,
    ];
}

#[test]
fn stack_direction_variants() {
    let _ = StackDirection::Down;
    let _ = StackDirection::Up;
}
