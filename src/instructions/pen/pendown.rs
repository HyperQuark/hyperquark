use wasm_encoder::MemArg;

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let func_index = func.registries().external_functions().register(
        ("pen", "point".into()),
        (
            vec![
                ValType::F64,
                ValType::F64,
                ValType::F64,
                ValType::F32,
                ValType::F32,
                ValType::F32,
                ValType::F32,
            ],
            vec![],
        ),
    )?;
    let target_offset_local = func.local(ValType::I32)?;
    func.free_local(target_offset_local)?;
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("looks_setpendown called in stage")
    };
    Ok(wasm![
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
        I32Mul,
        LocalTee(target_offset_local),
        I32Const(1),
        I32Store8(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_DOWN).into(),
            align: 0,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_SIZE).into(),
            align: 3,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::X).into(),
            align: 3,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::Y).into(),
            align: 3,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_R).into(),
            align: 2,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_G).into(),
            align: 2,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_B).into(),
            align: 2,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_A).into(),
            align: 2,
            memory_index: 0,
        }),
        Call(func_index),
    ])
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([]))
}

pub fn output_type(_inputs: Rc<[IrType]>) -> HQResult<ReturnType> {
    Ok(ReturnType::None)
}

pub const REQUESTS_SCREEN_REFRESH: bool = true;

pub const fn const_fold(
    _inputs: &[ConstFoldItem],
    _state: &mut ConstFoldState,
) -> HQResult<ConstFold> {
    Ok(NotFoldable)
}

crate::instructions_test! (
    mod tests for pen_pendown {}
);
