use wasm_encoder::MemArg;

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("looks_setpendown called in stage")
    };
    Ok(wasm![
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
        I32Mul,
        I32Const(0),
        I32Store8(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_DOWN).into(),
            align: 0,
            memory_index: 0,
        }),
    ])
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([]))
}

pub fn output_type(_inputs: Rc<[IrType]>) -> HQResult<ReturnType> {
    Ok(ReturnType::None)
}

pub const REQUESTS_SCREEN_REFRESH: bool = false;

pub const fn const_fold(
    _inputs: &[ConstFoldItem],
    _state: &mut ConstFoldState,
) -> HQResult<ConstFold> {
    Ok(NotFoldable)
}

crate::instructions_test! (
    mod tests for pen_penup {}
);
