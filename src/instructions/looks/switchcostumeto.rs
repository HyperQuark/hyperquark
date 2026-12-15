use wasm_encoder::{BlockType, MemArg};

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let ir_target_index: i32 = func
        .target_index()
        .try_into()
        .map_err(|_| make_hq_bug!("target index out of bounds"))?;
    let func_index = func.registries().external_functions().register(
        ("looks", "switchcostumeto".into()),
        (vec![ValType::I32, ValType::I32], vec![]),
    )?;
    let base_offset = mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::COSTUME;

    let local_index = func.local(ValType::I32)?;
    func.free_local(local_index)?;
    Ok(if IrType::QuasiInt.contains(inputs[0]) {
        wasm![
            I32Const(1),
            I32Sub,
            LocalTee(local_index),
            I32Const(0),
            I32GeS,
            LocalGet(local_index),
            I32Const(
                func.costume_names()
                    .len()
                    .try_into()
                    .map_err(|_| make_hq_bug!("costumes num out of bounds"))?
            ),
            I32LtS,
            I32And,
            If(BlockType::Empty),
        ]
        .into_iter()
        .chain(if func.target() == StepTarget::Stage {
            wasm![
                I32Const(0),
                LocalGet(local_index),
                I32Store(MemArg {
                    offset: mem_layout::stage::COSTUME.into(),
                    align: 2,
                    memory_index: 0,
                })
            ]
        } else {
            wasm![
                LocalGet(func.params().len() as u32 - 1),
                I32Const(1),
                I32Sub,
                I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
                I32Mul,
                LocalGet(local_index),
                I32Store(MemArg {
                    offset: base_offset.into(),
                    align: 2,
                    memory_index: 0,
                })
            ]
        })
        .chain(wasm![
            LocalGet(local_index),
            I32Const(ir_target_index),
            Call(func_index),
            // TODO: if out of range, try parsing as string
            End,
        ])
        .collect()
    } else {
        hq_todo!("non-integer input types for looks_switchcostumetos")
    })
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    // TODO: accept non-integer values (try to find costume name)
    Ok(Rc::from([IrType::Int]))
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
    mod tests for looks_switchcostumeto(t) {}
);
