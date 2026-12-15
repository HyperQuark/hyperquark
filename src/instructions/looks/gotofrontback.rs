use wasm_encoder::{BlockType, MemArg};

use super::super::prelude::*;
use crate::wasm::registries::functions::static_functions::{
    DynArrayCopy, DynArrayGet, DynArraySet,
};
use crate::wasm::registries::types::{TNullable, TTargetThreadsStruct};
use crate::wasm::{StepTarget, mem_layout};

#[derive(Copy, Clone, Debug)]
pub enum Layer {
    Front,
    Back,
}

#[derive(Copy, Clone, Debug)]
pub struct Fields {
    pub layer: Layer,
}

impl fmt::Display for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            r#"{{
        "layer": "{:?}"
    }}"#,
            self.layer
        )
    }
}

pub fn wasm(
    func: &StepFunc,
    _inputs: Rc<[IrType]>,
    &Fields { layer }: &Fields,
) -> HQResult<Vec<InternalInstruction>> {
    Ok(match func.target() {
        StepTarget::Sprite(_) => {
            let ir_target_index: i32 = func
                .target_index()
                .try_into()
                .map_err(|_| make_hq_bug!("target index out of bounds"))?;
            let func_index = func.registries().external_functions().register(
                ("looks", "gotofrontback".into()),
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

            // let change_local = func.local(ValType::I32)?;
            let target_pos_local = func.local(ValType::I32)?;
            let current_pos_local = func.local(ValType::I32)?;
            let temp_threads_struct_local = func.local(ValType::Ref(RefType {
                nullable: false,
                heap_type: wasm_encoder::HeapType::Concrete(target_threads_struct_type),
            }))?;

            func.free_local(target_pos_local)?;
            func.free_local(current_pos_local)?;
            // func.free_local(change_local)?;
            func.free_local(temp_threads_struct_local)?;

            // TODO: handle negative input. I.e. make all input sign-sensitive
            // rather than relying on forward/backward field.

            wasm![
                I32Const(match layer {
                    Layer::Front => func.costume_names().len() as i32 - 1,
                    Layer::Back => 0,
                }),
                LocalSet(target_pos_local),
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
                LocalSet(current_pos_local),
            ]
            .into_iter()
            .chain(wasm![
                #LazyGlobalGet(threadss_global),
                LocalGet(current_pos_local),
                #StaticFunctionCall(dyn_array_get),
                RefAsNonNull,
                LocalSet(temp_threads_struct_local),
                LocalGet(current_pos_local),
                LocalGet(target_pos_local),
                I32Ne,
                If(BlockType::Empty),
                #LazyGlobalGet(threadss_global),
            ])
            .chain(match layer {
                Layer::Front => wasm![
                    LocalGet(current_pos_local),
                    LocalGet(current_pos_local),
                    I32Const(1),
                    I32Add,
                    LocalGet(target_pos_local),
                    LocalGet(current_pos_local),
                    I32Sub,
                ],
                Layer::Back => wasm![
                    LocalGet(target_pos_local),
                    I32Const(1),
                    I32Add,
                    LocalGet(target_pos_local),
                    LocalGet(current_pos_local),
                    I32Const(1),
                    I32Sub,
                ],
            })
            .chain(wasm![
                #StaticFunctionCall(dyn_array_copy),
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
                LocalGet(current_pos_local),
                I32Const(1),
            ])
            .chain(match layer {
                Layer::Front => wasm![
                    I32Add,
                    LocalTee(current_pos_local),
                    LocalGet(target_pos_local),
                    I32LtS,
                ],
                Layer::Back => wasm![
                    I32Sub,
                    LocalTee(current_pos_local),
                    LocalGet(target_pos_local),
                    I32GtS,
                ],
            })
            .chain(wasm![
                BrIf(0),
                End,
                I32Const(ir_target_index),
                I32Const(match layer {
                    Layer::Back => -1,
                    Layer::Front => 1,
                }),
                Call(func_index),
            ])
            .collect()
        }
        StepTarget::Stage => wasm![],
    })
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

crate::instructions_test! (
    mod tests_front for looks_gotofrontback {
        fields = super::Fields { layer: super::Layer::Front };
    }
);

crate::instructions_test! (
    mod tests_back for looks_gotofrontback {
        fields = super::Fields { layer: super::Layer::Back };
    }
);
