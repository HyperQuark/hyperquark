use core::ops::Deref;

use wasm_encoder::{
    ConstExpr, ExportKind, ExportSection, GlobalSection, GlobalType, Instruction, ValType,
};

use crate::prelude::*;
use crate::registry::MapRegistry;
use crate::wasm::registries::TypeRegistry;
use crate::wasm::registries::types::{
    ListItem, StructSubTypes, TNonNullable, TRefType, TTargetThreadArray, TTargetThreadsStruct,
    TThreadArray, TType,
};

#[derive(Copy, Clone, Debug)]
pub struct GlobalMutable(pub bool);

impl Deref for GlobalMutable {
    type Target = bool;
    fn deref(&self) -> &bool {
        &self.0
    }
}

#[derive(Copy, Clone, Debug)]
pub struct GlobalExportable(pub bool);

impl Deref for GlobalExportable {
    type Target = bool;
    fn deref(&self) -> &bool {
        &self.0
    }
}

pub type GlobalRegistry =
    MapRegistry<Box<str>, (ValType, ConstExpr, GlobalMutable, GlobalExportable)>;

impl GlobalRegistry {
    pub fn threads_count<N>(&self) -> HQResult<N>
    where
        N: TryFrom<usize>,
        <N as TryFrom<usize>>::Error: fmt::Debug,
    {
        self.register(
            "threads_count".into(),
            (
                ValType::I32,
                ConstExpr::i32_const(0),
                GlobalMutable(true),
                GlobalExportable(true),
            ),
        )
    }

    // threadss isn't a typo here - using the Haskell convention of adding extra s's to
    // the end of identifiers for nested lists
    pub fn threadss<N>(
        &self,
        types: &Rc<TypeRegistry>,
        num_targets: u32,
        initial_layers: &[u32],
    ) -> HQResult<N>
    where
        N: TryFrom<usize>,
        <N as TryFrom<usize>>::Error: fmt::Debug,
    {
        let array_array_type = TTargetThreadArray::ty(types)?;
        let target_threads_struct_type = TTargetThreadsStruct::ty(types)?;
        let dyn_array_type = types.register_comp::<TThreadArray, _>()?;
        let array_type = <<<TThreadArray as StructSubTypes>::Fields as ListItem<0>>::Get as TRefType>::HeapType::ty(types)?;

        self.register(
            "threadss".into(),
            (
                <TNonNullable<TTargetThreadArray> as TType<ValType>>::ty(types)?,
                ConstExpr::extended(
                    (0..num_targets) // stage + sprites
                        .map(|i| {
                            Ok([
                                Instruction::I32Const(
                                    // TODO: have some assertions somewhere to guarantee that this behaves ok
                                    initial_layers
                                        .iter()
                                        .position(|layer| *layer == i)
                                        .ok_or_else(|| {
                                            make_hq_bug!(
                                                "couldn't find any sprite with layer {i}. Layers \
                                                 are {initial_layers:?}"
                                            )
                                        })? as i32,
                                ),
                                Instruction::I32Const(8),
                                Instruction::ArrayNewDefault(array_type),
                                Instruction::I32Const(0),
                                Instruction::StructNew(dyn_array_type),
                                Instruction::StructNew(target_threads_struct_type),
                            ])
                        })
                        .collect::<HQResult<Box<[[_; _]]>>>()?
                        .into_iter()
                        .flatten()
                        .chain([Instruction::ArrayNewFixed {
                            array_type_index: array_array_type,
                            array_size: num_targets,
                        }]),
                ), // TODO: initialise properly
                GlobalMutable(true),
                GlobalExportable(false),
            ),
        )
    }

    pub fn finish(
        self,
        globals: &mut GlobalSection,
        exports: &mut ExportSection,
        imported_global_count: u32,
        _imported_function_count: u32,
        _static_function_count: u32,
    ) {
        for (key, (ty, suggested_initial, mutable, export)) in self.registry().take() {
            if *export {
                exports.export(
                    &key,
                    ExportKind::Global,
                    imported_global_count + globals.len(),
                );
            }
            globals.global(
                GlobalType {
                    val_type: ty,
                    mutable: *mutable,
                    shared: false,
                },
                &suggested_initial,
            );
        }
    }
}
