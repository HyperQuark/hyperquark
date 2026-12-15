use wasm_encoder::{BlockType, MemArg};

use super::super::prelude::*;
use crate::wasm::registries::functions::static_functions::{
    DynArrayCopy, DynArrayGet, DynArraySet,
};
use crate::wasm::registries::types::{TNullable, TTargetThreadsStruct};
use crate::wasm::{StepTarget, mem_layout};

pub fn wasm(func: &StepFunc, _inputs: Rc<[IrType]>) -> HQResult<Vec<InternalInstruction>> {
    Ok(match func.target() {
        StepTarget::Sprite(_) => {
            let ir_target_index: i32 = func
                .target_index()
                .try_into()
                .map_err(|_| make_hq_bug!("target index out of bounds"))?;
            let func_index = func.registries().external_functions().register(
                ("looks", "changelayer".into()),
                (vec![ValType::I32, ValType::I32], vec![]),
            )?;
            let base_offset = mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::LAYER;
            let threadss_global = func
                .registries()
                .globals()
                .threadss(func.registries().types(), func.costume_names().len() as u32)?;

            let dyn_array_copy = func
                .registries()
                .static_functions()
                .register::<DynArrayCopy<TNullable<TTargetThreadsStruct>>, _>()?;
            let dyn_array_get = func
                .registries()
                .static_functions()
                .register::<DynArrayGet<TNullable<TTargetThreadsStruct>>, _>()?;
            let dyn_array_set = func
                .registries()
                .static_functions()
                .register::<DynArraySet<TNullable<TTargetThreadsStruct>>, _>()?;
            let target_threads_struct_type = func
                .registries()
                .types()
                .register_comp::<TTargetThreadsStruct, _>()?;

            let change_local = func.local(ValType::I32)?;
            let target_pos_local = func.local(ValType::I32)?;
            let current_pos_local = func.local(ValType::I32)?;
            let temp_threads_struct_local = func.local(ValType::Ref(RefType {
                nullable: false,
                heap_type: wasm_encoder::HeapType::Concrete(target_threads_struct_type),
            }))?;

            func.free_local(target_pos_local)?;
            func.free_local(current_pos_local)?;
            func.free_local(change_local)?;
            func.free_local(temp_threads_struct_local)?;

            wasm![
                LocalTee(change_local),
                LocalGet(func.params().len() as u32 - 1),
                I32Const(1),
                I32Sub,
                I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
                I32Mul,
                I32Load16U(MemArg {
                    offset: u64::from(base_offset),
                    align: 1,
                    memory_index: 0,
                }),
                LocalTee(current_pos_local),
                I32Add,
                LocalSet(target_pos_local),
                LocalGet(change_local),
                I32Const(0),
                I32GeS,
                If(BlockType::Empty),
                LocalGet(target_pos_local),
                I32Const(func.costume_names().len() as i32),
                I32GeS,
                If(BlockType::Empty),
                I32Const(func.costume_names().len() as i32 - 1),
                LocalTee(target_pos_local),
                LocalGet(current_pos_local),
                I32Sub,
                LocalSet(change_local),
                End,
                Else,
                LocalGet(target_pos_local),
                I32Const(1),
                I32LtS,
                If(BlockType::Empty),
                I32Const(1),
                LocalSet(target_pos_local),
                I32Const(1),
                LocalGet(current_pos_local),
                I32Sub,
                LocalSet(change_local),
                End,
                End,
                #LazyGlobalGet(threadss_global),
                LocalGet(current_pos_local),
                #StaticFunctionCall(dyn_array_get),
                RefAsNonNull,
                LocalSet(temp_threads_struct_local),
                LocalGet(change_local),
                I32Const(0),
                I32Ne,
                If(BlockType::Empty),
                LocalGet(change_local),
                I32Const(0),
                I32GtS,
                If(BlockType::Empty),
                #LazyGlobalGet(threadss_global),
                LocalGet(current_pos_local),
                LocalGet(current_pos_local),
                I32Const(1),
                I32Add,
                LocalGet(change_local),
                #StaticFunctionCall(dyn_array_copy),
                Else,
                #LazyGlobalGet(threadss_global),
                LocalGet(target_pos_local),
                I32Const(1),
                I32Add,
                LocalGet(target_pos_local),
                I32Const(0),
                LocalGet(change_local),
                I32Sub,
                #StaticFunctionCall(dyn_array_copy),
                End,
                End,
                #LazyGlobalGet(threadss_global),
                LocalGet(target_pos_local),
                LocalGet(temp_threads_struct_local),
                #StaticFunctionCall(dyn_array_set),
                LocalGet(func.params().len() as u32 - 1),
                I32Const(1),
                I32Sub,
                I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
                I32Mul,
                LocalGet(target_pos_local),
                I32Store16(MemArg {
                    offset: u64::from(base_offset),
                    align: 1,
                    memory_index: 0,
                }),
                Loop(BlockType::Empty),
                #LazyGlobalGet(threadss_global),
                LocalGet(current_pos_local),
                #StaticFunctionCall(dyn_array_get),
                RefAsNonNull,
                StructGet {
                    struct_type_index: target_threads_struct_type,
                    field_index: 0,
                },
                I32Const(1),
                I32Sub,
                I32Const(mem_layout::sprite::BLOCK_SIZE as i32),
                I32Mul,
                LocalGet(current_pos_local),
                I32Store16(MemArg {
                    offset: u64::from(base_offset),
                    align: 1,
                    memory_index: 0,
                }),
                LocalGet(change_local),
                I32Const(0),
                I32GeS,
                If(BlockType::Empty),
                LocalGet(current_pos_local),
                I32Const(1),
                I32Add,
                LocalTee(current_pos_local),
                LocalGet(target_pos_local),
                I32LtS,
                BrIf(1),
                Else,
                LocalGet(current_pos_local),
                I32Const(1),
                I32Sub,
                LocalTee(current_pos_local),
                LocalGet(target_pos_local),
                I32GtS,
                BrIf(1),
                End,
                End,
                I32Const(ir_target_index),
                LocalGet(change_local),Call(func_index),
            ]
        }
        StepTarget::Stage => wasm![Drop],
    })
}

pub fn acceptable_inputs() -> HQResult<Rc<[IrType]>> {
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
    mod tests for looks_goforwardbackwardlayers(t) {}
);
