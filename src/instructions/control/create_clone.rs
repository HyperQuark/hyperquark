use core::num::NonZero;

use wasm_encoder::{BlockType, MemArg, RefType, ValType};

use super::super::prelude::*;
use crate::wasm::registries::functions::static_functions::{
    DynArrayCopy, DynArrayGet, DynArrayLen, DynArrayNew, DynArrayPop, DynArrayPush, DynArraySet,
};
use crate::wasm::registries::types::{TI32, TNullable, TStackArray, TTargetThreadsStruct};
use crate::wasm::{StepTarget, mem_layout};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CreateCloneTarget {
    Myself,
    Sprite(NonZero<u32>),
}

#[derive(Copy, Clone, Debug)]
pub struct Fields {
    pub clone_target: CreateCloneTarget,
}

impl fmt::Display for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            r#"{{
        "clone_target": {}
    }}"#,
            match self.clone_target {
                CreateCloneTarget::Myself => r#""myself""#.to_owned(),
                CreateCloneTarget::Sprite(idx) => idx.to_string(),
            }
        )
    }
}

pub fn wasm(
    func: &StepFunc,
    _inputs: Rc<[IrType]>,
    &Fields { clone_target }: &Fields,
) -> HQResult<Vec<InternalInstruction>> {
    if func.target() == StepTarget::Stage && clone_target == CreateCloneTarget::Myself {
        return Ok(vec![]);
    }

    let source_index_local = func.local(ValType::I32)?;
    let clone_slot_local = func.local(ValType::I32)?;
    let current_pos_local = func.local(ValType::I32)?;
    let target_pos_local = func.local(ValType::I32)?;
    let reorder_pos_local = func.local(ValType::I32)?;

    let target_threads_struct_type = func
        .registries()
        .types()
        .register_comp::<TTargetThreadsStruct, _>()?;
    let target_threads_struct_local = func.local(ValType::Ref(RefType {
        nullable: false,
        heap_type: wasm_encoder::HeapType::Concrete(target_threads_struct_type),
    }))?;

    let available_clone_slots_global = func
        .registries()
        .globals()
        .available_clone_slots(func.registries().types())?;
    let threadss_global = func
        .registries()
        .globals()
        .threadss(func.registries().types(), func.costume_names().len() as u32)?;

    let dyn_array_pop = func
        .registries()
        .static_functions()
        .register::<DynArrayPop<TI32>, _>()?;
    let dyn_array_new = func
        .registries()
        .static_functions()
        .register::<DynArrayNew<TNullable<TStackArray>>, _>()?;
    let dyn_array_push = func
        .registries()
        .static_functions()
        .register::<DynArrayPush<TNullable<TTargetThreadsStruct>>, _>()?;
    let dyn_array_len = func
        .registries()
        .static_functions()
        .register::<DynArrayLen<TNullable<TTargetThreadsStruct>>, _>()?;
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

    let source_index = match clone_target {
        CreateCloneTarget::Myself => {
            wasm![LocalGet((func.params().len() - 1).try_into().map_err(
                |_| make_hq_bug!("target parameter index out of bounds")
            )?)]
        }
        CreateCloneTarget::Sprite(index) => {
            wasm![I32Const(index.get().try_into().map_err(
                |_| make_hq_bug!("clone target index out of bounds")
            )?)]
        }
    };
    let layer_offset = mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::LAYER;
    let sprite_block_size = mem_layout::sprite::BLOCK_SIZE as i32;

    func.free_local(source_index_local)?;
    func.free_local(clone_slot_local)?;
    func.free_local(current_pos_local)?;
    func.free_local(target_pos_local)?;
    func.free_local(reorder_pos_local)?;
    func.free_local(target_threads_struct_local)?;

    let ir_clone_target = match clone_target {
        CreateCloneTarget::Sprite(idx) => idx,
        CreateCloneTarget::Myself => NonZero::new(func.target_index())
            .ok_or_else(|| make_hq_bug!("tried to clone target with index 0"))?,
    };

    Ok(source_index
        .into_iter()
        .chain(wasm![
            LocalTee(source_index_local),
            I32Const(1),
            I32Sub,
            I32Const(sprite_block_size),
            I32Mul,
            I32Load16U(MemArg {
                offset: u64::from(layer_offset),
                align: 1,
                memory_index: 0,
            }),
            LocalSet(target_pos_local),
            #LazyGlobalGet(available_clone_slots_global),
            #StaticFunctionCall(dyn_array_pop),
            LocalTee(clone_slot_local),
            I32Const(1),
            I32Sub,
            I32Const(sprite_block_size),
            I32Mul,
            I32Const(mem_layout::stage::BLOCK_SIZE as i32),
            I32Add,
            LocalGet(source_index_local),
            I32Const(1),
            I32Sub,
            I32Const(sprite_block_size),
            I32Mul,
            I32Const(mem_layout::stage::BLOCK_SIZE as i32),
            I32Add,
            I32Const(sprite_block_size),
            MemoryCopy {
                dst_mem: 0,
                src_mem: 0,
            },
            LocalGet(clone_slot_local),
            I32Const(8), // TODO tune this initial capacity to match the number of initial threads
            #StaticFunctionCall(dyn_array_new),
            StructNew(target_threads_struct_type),
            LocalSet(target_threads_struct_local),
            #LazyGlobalGet(threadss_global),
            #StaticFunctionCall(dyn_array_len),
            LocalSet(current_pos_local),
            #LazyGlobalGet(threadss_global),
            LocalGet(target_threads_struct_local),
            #StaticFunctionCall(dyn_array_push),
            #LazyGlobalGet(threadss_global),
            LocalGet(target_pos_local),
            I32Const(1),
            I32Add,
            LocalGet(target_pos_local),
            LocalGet(current_pos_local),
            LocalGet(target_pos_local),
            I32Sub,
            #StaticFunctionCall(dyn_array_copy),
            #LazyGlobalGet(threadss_global),
            LocalGet(target_pos_local),
            LocalGet(target_threads_struct_local),
            #StaticFunctionCall(dyn_array_set),
            LocalGet(clone_slot_local),
            I32Const(1),
            I32Sub,
            I32Const(sprite_block_size),
            I32Mul,
            LocalGet(target_pos_local),
            I32Store16(MemArg {
                offset: u64::from(layer_offset),
                align: 1,
                memory_index: 0,
            }),
            LocalGet(target_pos_local),
            I32Const(1),
            I32Add,
            LocalSet(reorder_pos_local),
            Loop(BlockType::Empty),
            #LazyGlobalGet(threadss_global),
            LocalGet(reorder_pos_local),
            #StaticFunctionCall(dyn_array_get),
            RefAsNonNull,
            StructGet {
                struct_type_index: target_threads_struct_type,
                field_index: 0,
            },
            I32Const(1),
            I32Sub,
            I32Const(sprite_block_size),
            I32Mul,
            LocalGet(reorder_pos_local),
            I32Store16(MemArg {
                offset: u64::from(layer_offset),
                align: 1,
                memory_index: 0,
            }),
            LocalGet(reorder_pos_local),
            I32Const(1),
            I32Add,
            LocalTee(reorder_pos_local),
            LocalGet(current_pos_local),
            I32LeS,
            BrIf(0),
            End,
            #LazyCloneStartSpawn(target_pos_local, ir_clone_target),
        ])
        .collect())
}

pub fn acceptable_inputs(_fields: &Fields) -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([]))
}

pub fn output_type(_inputs: Rc<[IrType]>, _fields: &Fields) -> HQResult<ReturnType> {
    Ok(ReturnType::None)
}

pub const REQUESTS_SCREEN_REFRESH: bool = true;

pub const fn const_fold(
    _inputs: &[ConstFoldItem],
    _state: &mut ConstFoldState,
    _fields: &Fields,
) -> HQResult<ConstFold> {
    Ok(NotFoldable)
}

/*
crate::instructions_test! (
    mod tests_myself for control_create_clone {
        fields = super::Fields { clone_target: super::CreateCloneTarget::Myself };
    }
);

crate::instructions_test! (
    mod tests_other for control_create_clone {
        fields = super::Fields { clone_target: super::CreateCloneTarget::Sprite(core::num::NonZero::new(1).unwrap()) };
    }
);
*/
// TODO: setup tests to run in a target with nonzero index
