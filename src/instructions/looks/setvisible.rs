use wasm_encoder::MemArg;

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let ir_target_index: i32 = func
        .target_index()
        .try_into()
        .map_err(|_| make_hq_bug!("target index out of bounds"))?;
    let func_index = func.registries().external_functions().register(
        ("looks", "setvisible".into()),
        (vec![ValType::I32, ValType::I32], vec![]),
    )?;
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("looks_setvisible called in stage")
    };
    let local_visible = func.local(ValType::I32)?;
    func.free_local(local_visible)?;
    Ok(wasm![
        LocalSet(local_visible),
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
        I32Mul,
        LocalGet(local_visible),
        I32Store8(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::VISIBLE).into(),
            align: 0,
            memory_index: 0,
        }),
        LocalGet(local_visible),
        I32Const(ir_target_index),
        Call(func_index),
    ])
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([IrType::Boolean]))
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
    mod tests for looks_setvisible(t) {}
);
