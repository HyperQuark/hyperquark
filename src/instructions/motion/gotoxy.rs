use mem_layout::{sprite as sprite_layout, stage as stage_layout};
use wasm_encoder::MemArg;

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let ir_target_index: i32 = func
        .target_index()
        .try_into()
        .map_err(|_| make_hq_bug!("target index out of bounds"))?;
    let move_func_index = func.registries().external_functions().register(
        ("motion", "gotoxy".into()),
        (vec![ValType::F64, ValType::F64, ValType::I32], vec![]),
    )?;
    let pen_func_index = func.registries().external_functions().register(
        ("pen", "line".into()),
        (
            vec![
                ValType::F64,
                ValType::F64,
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
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("motion_gotoxy called in stage")
    };
    let x_local = func.local(ValType::F64)?;
    let y_local = func.local(ValType::F64)?;
    let target_offset_local = func.local(ValType::I32)?;
    func.free_local(x_local)?;
    func.free_local(y_local)?;
    func.free_local(target_offset_local)?;
    Ok(wasm![
        LocalSet(y_local),
        LocalSet(x_local),
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
        I32Mul,
        LocalTee(target_offset_local),
        I32Load8U(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_DOWN).into(),
            align: 0,
            memory_index: 0
        }),
        If(wasm_encoder::BlockType::Empty),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_SIZE).into(),
            align: 3,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::X).into(),
            align: 3,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        F64Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::Y).into(),
            align: 3,
            memory_index: 0
        }),
        LocalGet(x_local),
        LocalGet(y_local),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_COLOR_R).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_COLOR_G).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_COLOR_B).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        F32Load(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::PEN_COLOR_A).into(),
            align: 2,
            memory_index: 0
        }),
        Call(pen_func_index),
        End,
        LocalGet(target_offset_local),
        LocalGet(x_local),
        F64Store(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::X).into(),
            align: 3,
            memory_index: 0,
        }),
        LocalGet(target_offset_local),
        LocalGet(y_local),
        F64Store(MemArg {
            offset: (stage_layout::BLOCK_SIZE + sprite_layout::Y).into(),
            align: 3,
            memory_index: 0,
        }),
        LocalGet(x_local),
        LocalGet(y_local),
        I32Const(ir_target_index),
        Call(move_func_index),
    ])
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([IrType::Float, IrType::Float]))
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
    mod tests for motion_gotoxy(t1,t2) {}
);
