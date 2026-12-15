use registries::functions::static_functions::UpdatePenColorFromHSV;
use wasm_encoder::{BlockType as WasmBlockType, MemArg};

use super::super::prelude::*;
use crate::instructions::{HqTextFields, IrOpcode};
use crate::wasm::{StepTarget, mem_layout, registries};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    let StepTarget::Sprite(_) = func.target() else {
        hq_bad_proj!("looks_changecolorparamby called in stage")
    };
    let hsv2rgb_func = func
        .registries()
        .static_functions()
        .register::<UpdatePenColorFromHSV, _>()?;
    let param_local = func.local(ValType::EXTERNREF)?;
    let value_local = func.local(ValType::F32)?;
    let target_offset_local = func.local(ValType::I32)?;
    func.free_local(param_local)?;
    func.free_local(value_local)?;

    // TODO rewrite this if/else chain in the IR (à la broadcasts or list ops)
    // to allow for better const folding

    Ok(
        wasm![F32DemoteF64, LocalSet(value_local), LocalTee(param_local)]
            .into_iter()
            .chain(IrOpcode::hq_text(HqTextFields("color".into())).wasm(func, Rc::from([]))?)
            .chain(
                IrOpcode::operator_equals
                    .wasm(func, Rc::from([IrType::String, IrType::StringNan]))?,
            )
            .chain(wasm![
                LocalGet(func.params().len() as u32 - 1),
                I32Const(1),
                I32Sub,
                I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
                I32Mul,
                LocalSet(target_offset_local),
                If(WasmBlockType::Empty),
                LocalGet(target_offset_local),
                LocalGet(value_local),
                LocalGet(target_offset_local),
                F32Load(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR).into(),
                    align: 2,
                    memory_index: 0
                }),
                F32Add,
                F32Store(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_COLOR).into(),
                    align: 2,
                    memory_index: 0
                }),
                Else,
                LocalGet(param_local),
            ])
            .chain(IrOpcode::hq_text(HqTextFields("saturation".into())).wasm(func, Rc::from([]))?)
            .chain(
                IrOpcode::operator_equals
                    .wasm(func, Rc::from([IrType::String, IrType::StringNan]))?,
            )
            .chain(wasm![
                If(WasmBlockType::Empty),
                LocalGet(target_offset_local),
                LocalGet(value_local),
                LocalGet(target_offset_local),
                F32Load(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_SATURATION).into(),
                    align: 2,
                    memory_index: 0
                }),
                F32Add,
                F32Store(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_SATURATION).into(),
                    align: 2,
                    memory_index: 0
                }),
                Else,
                LocalGet(param_local),
            ])
            .chain(IrOpcode::hq_text(HqTextFields("brightness".into())).wasm(func, Rc::from([]))?)
            .chain(
                IrOpcode::operator_equals
                    .wasm(func, Rc::from([IrType::String, IrType::StringNan]))?,
            )
            .chain(wasm![
                If(WasmBlockType::Empty),
                LocalGet(target_offset_local),
                LocalGet(value_local),
                LocalGet(target_offset_local),
                F32Load(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_BRIGHTNESS).into(),
                    align: 2,
                    memory_index: 0
                }),
                F32Add,
                F32Store(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_BRIGHTNESS).into(),
                    align: 2,
                    memory_index: 0
                }),
                Else,
                LocalGet(param_local),
            ])
            .chain(IrOpcode::hq_text(HqTextFields("transparency".into())).wasm(func, Rc::from([]))?)
            .chain(
                IrOpcode::operator_equals
                    .wasm(func, Rc::from([IrType::String, IrType::StringNan]))?,
            )
            .chain(wasm![
                If(WasmBlockType::Empty),
                LocalGet(target_offset_local),
                LocalGet(value_local),
                LocalGet(target_offset_local),
                F32Load(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_TRANSPARENCY).into(),
                    align: 2,
                    memory_index: 0
                }),
                F32Add,
                F32Store(MemArg {
                    offset: (mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::PEN_TRANSPARENCY).into(),
                    align: 2,
                    memory_index: 0
                }),
                End,
                End,
                End,
                End,
                LocalGet(func.params().len() as u32 - 1),
                I32Const(1),
                I32Sub,
                #StaticFunctionCall(hsv2rgb_func),
            ])
            .collect(),
    )
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([IrType::String, IrType::Float]))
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
    mod tests_colour for pen_changecolorparamby(t1,t2) {}
);
