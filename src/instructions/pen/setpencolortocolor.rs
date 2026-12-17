use registries::functions::static_functions::UpdatePenColorFromRGB;
use wasm_encoder::{BlockType, MemArg};

use super::super::prelude::*;
use crate::wasm::{StepTarget, mem_layout, registries};

pub fn wasm(func: &StepFunc, inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let t1 = inputs[0];
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("looks_setsizeto called in stage")
    };
    let local_index = func.local(ValType::I32)?;
    let rgb2hsv_func = func
        .registries()
        .static_functions()
        .register::<UpdatePenColorFromRGB, _>()?;
    let target_offset_local = func.local(ValType::I32)?;
    func.free_local(target_offset_local)?;
    let instrs = wasm![
        LocalSet(local_index),
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
        I32Mul,
        LocalTee(target_offset_local),
    ]
    .into_iter()
    .chain(match t1 {
        IrType::ColorARGB => {
            let temp_local = func.local(ValType::I32)?;
            func.free_local(temp_local)?;
            wasm![
                LocalGet(local_index),
                I32Const(24),
                I32ShrS,
                I32Const(0xFF),
                I32And,
                LocalTee(temp_local),
                If(BlockType::Result(ValType::F32)),
                LocalGet(temp_local),
                F32ConvertI32S,
                F32Const(255.0.into()),
                F32Div,
                Else,
                // scratch doesn't allow totally transparent alpha values for rgb colours - see
                // https://github.com/scratchfoundation/scratch-vm/blob/b3266a0cfe5122f20b72ccd738a3dd4dff4fc5a5/src/util/color.js#L50
                F32Const(1.0.into()),
                End,
            ]
        }
        IrType::ColorRGB => wasm![F32Const(1.0.into())],
        _ => hq_bug!("bad input type to pen_setPenColorToColor"),
    })
    .chain(wasm![

        F32Store(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_A).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        LocalGet(local_index),
        I32Const(16),
        I32ShrS,
        I32Const(0xFF),
        I32And,
        F32ConvertI32S,
        F32Const(255.0.into()),
        F32Div,
        F32Store(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_R).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        LocalGet(local_index),
        I32Const(8),
        I32ShrS,
        I32Const(0xFF),
        I32And,
        F32ConvertI32S,
        F32Const(255.0.into()),
        F32Div,
        F32Store(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_G).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(target_offset_local),
        LocalGet(local_index),
        I32Const(0xFF),
        I32And,
        F32ConvertI32S,
        F32Const(255.0.into()),
        F32Div,
        F32Store(MemArg {
            offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR_B).into(),
            align: 2,
            memory_index: 0
        }),
        LocalGet(func.params().len() as u32 - 1),
        I32Const(1),
        I32Sub,
        #StaticFunctionCall(rgb2hsv_func),
    ])
    .collect();

    func.free_local(local_index)?;

    Ok(instrs)
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([IrType::Color]))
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
    mod tests for pen_setpencolortocolor(t) {}
);
