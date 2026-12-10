use wasm_encoder::{BlockType, MemArg};

use super::super::prelude::*;
use crate::wasm::registries::types::{TTargetThreadArray, TTargetThreadsStruct};
use crate::wasm::{StepTarget, mem_layout};

#[derive(Copy, Clone, Debug)]
pub enum LayerChangeDirection {
    Forward,
    Backward,
}

#[derive(Copy, Clone, Debug)]
pub struct Fields {
    pub direction: LayerChangeDirection,
}

impl fmt::Display for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            r#"{{
        "direction": "{:?}"
    }}"#,
            self.direction
        )
    }
}

pub fn wasm(
    func: &StepFunc,
    _inputs: Rc<[IrType]>,
    &Fields { direction }: &Fields,
) -> HQResult<Vec<InternalInstruction>> {
    Ok(match func.target() {
        StepTarget::Sprite(index) => {
            let ir_target_index: i32 = func
                .target_index()
                .try_into()
                .map_err(|_| make_hq_bug!("target index out of bounds"))?;
            let func_index = func.registries().external_functions().register(
                ("looks", "changelayer".into()),
                (vec![ValType::I32, ValType::I32], vec![]),
            )?;
            let generic_offset = mem_layout::stage::BLOCK_SIZE + mem_layout::sprite::LAYER;
            let offset = generic_offset + index * mem_layout::sprite::BLOCK_SIZE;
            let threadss_global = func.registries().globals().threadss(
                func.registries().types(),
                func.costume_names().len() as u32,
                func.initial_layers(),
            )?;

            let threadss_array_type = func
                .registries()
                .types()
                .register_comp::<TTargetThreadArray, _>()?;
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

            // TODO: handle negative input. I.e. make all input sign-sensitive
            // rather than relying on forward/backward field.

            wasm![LocalTee(change_local)]
                .into_iter()
                .chain(match direction {
                    LayerChangeDirection::Forward => wasm![],
                    LayerChangeDirection::Backward => wasm![I32Const(-1), I32Mul],
                })
                .chain(wasm![
                    I32Const(0),
                    I32Load16U(MemArg {
                        offset: u64::from(offset),
                        align: 1,
                        memory_index: 0,
                    }),
                    LocalTee(current_pos_local),
                    I32Add,
                    LocalTee(target_pos_local),
                ])
                .chain(match direction {
                    LayerChangeDirection::Forward => wasm![
                        I32Const(func.costume_names().len() as i32),
                        I32GeS,
                        If(BlockType::Empty),
                        I32Const(func.costume_names().len() as i32 - 1),
                        LocalTee(target_pos_local),
                        LocalGet(current_pos_local),
                        I32Sub,
                        LocalSet(change_local),
                        End,
                    ],
                    LayerChangeDirection::Backward => wasm![
                        I32Const(1),
                        I32LtS,
                        If(BlockType::Empty),
                        I32Const(1),
                        LocalSet(target_pos_local),
                        LocalGet(current_pos_local),
                        I32Const(1),
                        I32Sub,
                        LocalSet(change_local),
                        End,
                    ],
                })
                .chain(wasm![
                    #LazyGlobalGet(threadss_global),
                    LocalGet(current_pos_local),
                    ArrayGet(threadss_array_type),
                    LocalSet(temp_threads_struct_local),
                    LocalGet(current_pos_local),
                    LocalGet(target_pos_local),
                    I32Ne,
                    If(BlockType::Empty),
                    #LazyGlobalGet(threadss_global),
                ])
                .chain(match direction {
                    LayerChangeDirection::Forward => wasm![
                        LocalGet(current_pos_local),
                        #LazyGlobalGet(threadss_global),
                        LocalGet(current_pos_local),
                        I32Const(1),
                        I32Add,
                    ],
                    LayerChangeDirection::Backward => wasm![
                        LocalGet(target_pos_local),
                        I32Const(1),
                        I32Add,
                        #LazyGlobalGet(threadss_global),
                        LocalGet(target_pos_local),
                    ],
                })
                .chain(wasm![
                    LocalGet(change_local),
                    ArrayCopy {
                        array_type_index_dst: threadss_array_type,
                        array_type_index_src: threadss_array_type
                    },
                    End,
                    #LazyGlobalGet(threadss_global),
                    LocalGet(target_pos_local),
                    LocalGet(temp_threads_struct_local),
                    ArraySet(threadss_array_type),
                    I32Const(0),
                    LocalGet(target_pos_local),
                    I32Store16(MemArg {
                        offset: u64::from(offset),
                        align: 1,
                        memory_index: 0,
                    }),
                    Loop(BlockType::Empty),
                    #LazyGlobalGet(threadss_global),
                    LocalGet(current_pos_local),
                    ArrayGet(threadss_array_type),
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
                        offset: u64::from(generic_offset),
                        align: 1,
                        memory_index: 0,
                    }),
                    LocalGet(current_pos_local),
                    I32Const(1),
                ])
                .chain(match direction {
                    LayerChangeDirection::Forward => wasm![
                        I32Add,
                        LocalTee(current_pos_local),
                        LocalGet(target_pos_local),
                        I32LtS,
                    ],
                    LayerChangeDirection::Backward => wasm![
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
                    LocalGet(change_local),
                ])
                .chain(match direction {
                    LayerChangeDirection::Backward => wasm![I32Const(-1), I32Mul],
                    LayerChangeDirection::Forward => wasm![],
                })
                .chain(wasm![Call(func_index),])
                .collect()
        }
        StepTarget::Stage => wasm![Drop],
    })
}

pub fn acceptable_inputs(_fields: &Fields) -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([IrType::Int]))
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
    mod tests_forward for looks_goforwardbackwardlayers(t) {
        fields = super::Fields { direction: super::LayerChangeDirection::Forward };
    }
);

crate::instructions_test! (
    mod tests_backward for looks_goforwardbackwardlayers(t) {
        fields = super::Fields { direction: super::LayerChangeDirection::Backward };
    }
);
