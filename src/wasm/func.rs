use alloc::collections::btree_map;
use core::num::NonZero;
use core::ops::Deref;

use wasm_encoder::{
    self, AbstractHeapType, CodeSection, Function, FunctionSection, HeapType,
    Instruction as WInstruction, RefType, ValType,
};
use wasm_gen::wasm;

use super::{Registries, WasmFlags, WasmProject};
use crate::instructions::{IrOpcode, TPollStruct, TWaitingThreadArray, wrap_instructions};
use crate::ir::{Event, PartialStep, Proc, RcVar, Step, StepIndex};
use crate::prelude::*;
use crate::wasm::registries::TypeRegistry;
use crate::wasm::registries::types::{TNonNullable, TStackArray, TType};

#[derive(Clone, Debug)]
pub enum Instruction {
    Immediate(wasm_encoder::Instruction<'static>),
    LazyStepRef(StepIndex),
    LazyWarpedProcCall(Rc<Proc>),
    LazyNonWarpedProcRef(Rc<Proc>),
    LazyGlobalGet(u32),
    LazyGlobalSet(u32),
    LazyBroadcastSpawn(Box<str>),
    LazyBroadcastSpawnAndWait((Box<str>, StepIndex, StepIndex, u32)),
    LazyCloneStartSpawn(u32, NonZero<u32>),
    StaticFunctionCall(u32),
}

impl Instruction {
    pub fn eval(
        &self,
        events: &BTreeMap<Event, Vec<u32>>,
        types: &Rc<TypeRegistry>,
        threads_count_global: u32,
        spawn_new_thread_func: u32,
        spawn_thread_in_stack_func: u32,
        imported_func_count: u32,
        static_func_count: u32,
        imported_global_count: u32,
        steps: &Rc<RefCell<Vec<StepFunc>>>,
    ) -> HQResult<Box<[WInstruction<'static>]>> {
        Ok(match self {
            Self::Immediate(instr) => Box::from([instr.clone()]),
            Self::LazyStepRef(step_index) => Box::from([WInstruction::RefFunc(
                imported_func_count
                    + static_func_count
                    + u32::try_from(step_index.0)
                        .map_err(|_| make_hq_bug!("step index out of bounds"))?,
            )]),
            Self::LazyBroadcastSpawn(broadcast) => {
                let broadcast_indices = events
                    .get(&Event::Broadcast(broadcast.clone()))
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|i| {
                        HQResult::Ok((
                            i,
                            // TODO need to broadcast to all clones as well as just the base target
                            steps
                                .try_borrow()?
                                .get(i as usize)
                                .ok_or_else(|| make_hq_bug!("step index out of bounds"))?
                                .target_index() as i32,
                        ))
                    })
                    .collect::<HQResult<Vec<_>>>()?;

                // todo: these should begin execution in the same step, I think, possibly immediately?

                broadcast_indices
                    .iter()
                    .flat_map(|&(i, target)| {
                        [
                            WInstruction::I32Const(target),
                            WInstruction::RefFunc(i + imported_func_count + static_func_count),
                            WInstruction::RefNull(HeapType::Abstract {
                                shared: false,
                                ty: AbstractHeapType::Struct,
                            }),
                            WInstruction::Call(spawn_new_thread_func + imported_func_count),
                            WInstruction::Drop,
                        ]
                    })
                    .chain([
                        WInstruction::GlobalGet(threads_count_global + imported_global_count),
                        WInstruction::I32Const(
                            i32::try_from(broadcast_indices.len())
                                .map_err(|_| make_hq_bug!("indices len out of bounds"))?,
                        ),
                        WInstruction::I32Add,
                        WInstruction::GlobalSet(threads_count_global + imported_global_count),
                    ])
                    .collect()
            }
            Self::LazyBroadcastSpawnAndWait((broadcast, poll_step, next_step, arr_local)) => {
                let broadcast_and_target_indices = events
                    .get(&Event::Broadcast(broadcast.clone()))
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|i| {
                        HQResult::Ok((
                            i,
                            steps
                                .try_borrow()?
                                .get(i as usize)
                                .ok_or_else(|| make_hq_bug!("step index out of bounds"))?
                                .target_index(),
                        ))
                    })
                    .collect::<HQResult<Vec<_>>>()?;
                let waiting_thread_array_type = TWaitingThreadArray::ty(types)?;
                let poll_struct_type = TPollStruct::ty(types)?;
                // let step_func_type = TStepFunc::ty(types)?;

                let poll_step_index: u32 = poll_step
                    .0
                    .try_into()
                    .map_err(|_| make_hq_bug!("poll_step index out of bounds"))?;

                let next_step_index: u32 = next_step
                    .0
                    .try_into()
                    .map_err(|_| make_hq_bug!("next_step index out of bounds"))?;

                let broadcast_num = i32::try_from(broadcast_and_target_indices.len())
                    .map_err(|_| make_hq_bug!("indices len out of bounds"))?;

                [
                    WInstruction::I32Const(broadcast_num),
                    WInstruction::ArrayNewDefault(waiting_thread_array_type),
                    WInstruction::LocalSet(*arr_local),
                ]
                .into_iter()
                .chain(
                    broadcast_and_target_indices
                        .iter()
                        .enumerate()
                        .map(|(i, &(step, target))| {
                            // todo: should these should begin execution in the same step?
                            Ok([
                                WInstruction::LocalGet(*arr_local),
                                WInstruction::I32Const(i as i32),
                                WInstruction::I32Const(target as i32),
                                WInstruction::RefFunc(
                                    step + imported_func_count + static_func_count,
                                ),
                                // WInstruction::RefCastNonNull(step_func_type),
                                WInstruction::RefNull(HeapType::Abstract {
                                    shared: false,
                                    ty: AbstractHeapType::Struct,
                                }),
                                WInstruction::Call(spawn_new_thread_func + imported_func_count),
                                WInstruction::ArraySet(waiting_thread_array_type),
                            ])
                        })
                        .collect::<HQResult<Box<[_]>>>()?
                        .into_iter()
                        .flatten(),
                )
                .chain([
                    WInstruction::GlobalGet(threads_count_global + imported_global_count),
                    WInstruction::I32Const(broadcast_num),
                    WInstruction::I32Add,
                    WInstruction::GlobalSet(threads_count_global + imported_global_count),
                    WInstruction::RefFunc(
                        poll_step_index + imported_func_count + static_func_count,
                    ),
                    // WInstruction::RefCastNonNull(step_func_type),
                    WInstruction::LocalGet(*arr_local),
                    WInstruction::StructNew(poll_struct_type),
                    WInstruction::RefFunc(
                        next_step_index + imported_func_count + static_func_count,
                    ),
                    // WInstruction::RefCastNonNull(step_func_type),
                    WInstruction::Call(spawn_thread_in_stack_func + imported_func_count),
                ])
                .collect()
            }
            Self::LazyCloneStartSpawn(real_target_index_local, clone_target) => {
                let steps = steps.try_borrow()?;
                events
                    .get(&Event::StartAsClone)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|&i| {
                        steps
                            .get(i as usize)
                            .is_some_and(|step| step.target_index() == clone_target.get())
                    })
                    .flat_map(|i| {
                        [
                            WInstruction::LocalGet(*real_target_index_local),
                            WInstruction::RefFunc(i + imported_func_count + static_func_count),
                            WInstruction::RefNull(HeapType::Abstract {
                                shared: false,
                                ty: AbstractHeapType::Struct,
                            }),
                            WInstruction::Call(spawn_new_thread_func + imported_func_count),
                            WInstruction::Drop,
                        ]
                    })
                    .collect()
            }
            Self::LazyWarpedProcCall(proc) => {
                let Some(ref warped_specific_proc) = *proc.warped_specific_proc() else {
                    hq_bug!("tried to use LazyWarpedProcCall on a non-warped step")
                };
                let PartialStep::Finished(step_index) = *warped_specific_proc.first_step()? else {
                    hq_bug!("tried to use uncompiled procedure step")
                };
                Box::from([WInstruction::Call(
                    imported_func_count
                        + static_func_count
                        + u32::try_from(step_index.0)
                            .map_err(|_| make_hq_bug!("step index out of bounds"))?,
                )])
            }
            Self::LazyNonWarpedProcRef(proc) => {
                let Some(ref nonwarped_specific_proc) = *proc.nonwarped_specific_proc() else {
                    hq_bug!("tried to use LazyNonWarpedProcRef on a non-non-warped step")
                };
                let PartialStep::Finished(step_index) = *nonwarped_specific_proc.first_step()?
                else {
                    hq_bug!("tried to use uncompiled procedure step")
                };
                Box::from([WInstruction::RefFunc(
                    imported_func_count
                        + static_func_count
                        + u32::try_from(step_index.0)
                            .map_err(|_| make_hq_bug!("step index out of bounds"))?,
                )])
            }
            Self::LazyGlobalGet(idx) => {
                Box::from([WInstruction::GlobalGet(idx + imported_global_count)])
            }
            Self::LazyGlobalSet(idx) => {
                Box::from([WInstruction::GlobalSet(idx + imported_global_count)])
            }
            Self::StaticFunctionCall(idx) => {
                Box::from([WInstruction::Call(imported_func_count + idx)])
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepTarget {
    Stage,
    /// Holds the WASM index of the sprite.
    ///
    /// This is not necessarily the same as the IR index, as it
    /// is obtained from the `SpriteRegistry`, as the stage is not a sprite but holds a target index
    /// in the IR.
    Sprite(u32),
}

impl StepTarget {
    #[must_use]
    pub fn suffix_id(&self) -> Cow<'_, str> {
        match self {
            Self::Stage => "_stage".into(),
            Self::Sprite(id) => format!("_{id}").into(),
        }
    }
}

/// representation of a step's function
#[derive(Clone)]
pub struct StepFunc {
    locals: RefCell<Vec<ValType>>,
    available_locals: RefCell<BTreeMap<ValType, BTreeSet<u32>>>,
    instructions: RefCell<Vec<Instruction>>,
    params: Box<[ValType]>,
    output: Box<[ValType]>,
    registries: Rc<Registries>,
    flags: WasmFlags,
    local_variables: RefCell<BTreeMap<RcVar, u32>>,
    target: StepTarget,
    // the actual target index, for interfacing with js
    target_index: u32,
    costume_names: Rc<Vec<Vec<Box<str>>>>,
    initial_layers: Box<[u32]>,
}

impl StepFunc {
    pub fn registries(&self) -> Rc<Registries> {
        Rc::clone(&self.registries)
    }

    pub const fn flags(&self) -> &WasmFlags {
        &self.flags
    }

    pub const fn instructions(&self) -> &RefCell<Vec<Instruction>> {
        &self.instructions
    }

    pub fn params(&self) -> &[ValType] {
        &self.params
    }

    pub fn output(&self) -> &[ValType] {
        &self.output
    }

    pub const fn target(&self) -> StepTarget {
        self.target
    }

    pub const fn target_index(&self) -> u32 {
        self.target_index
    }

    pub const fn costume_names(&self) -> &Rc<Vec<Vec<Box<str>>>> {
        &self.costume_names
    }

    pub const fn initial_layers(&self) -> &[u32] {
        &self.initial_layers
    }

    /// creates a new step function, with one paramter
    pub fn new(
        registries: Rc<Registries>,
        flags: WasmFlags,
        target: StepTarget,
        target_index: u32,
        costume_names: Rc<Vec<Vec<Box<str>>>>,
        initial_layers: Box<[u32]>,
    ) -> HQResult<Self> {
        Ok(Self {
            locals: RefCell::new(vec![]),
            available_locals: RefCell::new(BTreeMap::new()),
            instructions: RefCell::new(vec![]),
            params: Box::new([
                <TNonNullable<TStackArray>>::ty(registries.types())?,
                TypeRegistry::STRUCT_REF,
                ValType::I32,
            ]),
            output: Box::new([]),
            registries,
            flags,
            local_variables: RefCell::new(BTreeMap::default()),
            target,
            target_index,
            costume_names,
            initial_layers,
        })
    }

    /// creates a new step function with the specified amount of paramters.
    /// currently only used in testing to validate types
    #[must_use]
    pub fn new_with_types(
        params: Box<[ValType]>,
        output: Box<[ValType]>,
        registries: Rc<Registries>,
        flags: WasmFlags,
        target: StepTarget,
        target_index: u32,
        costume_names: Rc<Vec<Vec<Box<str>>>>,
        initial_layers: Box<[u32]>,
    ) -> Self {
        Self {
            locals: RefCell::new(vec![]),
            available_locals: RefCell::new(BTreeMap::new()),
            instructions: RefCell::new(vec![]),
            params,
            output,
            registries,
            flags,
            local_variables: RefCell::new(BTreeMap::default()),
            target,
            target_index,
            costume_names,
            initial_layers,
        }
    }

    pub fn local_variable(&self, var: &RcVar) -> HQResult<u32> {
        Ok(
            match self.local_variables.try_borrow_mut()?.entry(var.clone()) {
                btree_map::Entry::Occupied(entry) => *entry.get(),
                btree_map::Entry::Vacant(entry) => {
                    let index = self.local(WasmProject::ir_type_to_wasm(*var.possible_types()))?;
                    // self.locals
                    //     .try_borrow_mut()
                    //     .map_err(|_| make_hq_bug!("couldn't mutably borrow cell"))?
                    //     .push(WasmProject::ir_type_to_wasm(*var.possible_types()));
                    // let index = u32::try_from(self.locals.try_borrow()?.len() + self.params.len() - 1)
                    //     .map_err(|_| make_hq_bug!("local index was out of bounds"))?;
                    entry.insert(index);
                    index
                }
            },
        )
    }

    /// Registers a new local in this function, and returns its index
    pub fn local(&self, val_type: ValType) -> HQResult<u32> {
        if let Some(available_locals) = self.available_locals.try_borrow_mut()?.get_mut(&val_type)
            && let Some(popped) = available_locals.pop_first()
        {
            Ok(popped)
        } else {
            self.locals
                .try_borrow_mut()
                .map_err(|_| make_hq_bug!("couldn't mutably borrow cell"))?
                .push(val_type);
            u32::try_from(self.locals.try_borrow()?.len() + self.params.len() - 1)
                .map_err(|_| make_hq_bug!("local index was out of bounds"))
        }
    }

    pub fn free_local(&self, index: u32) -> HQResult<()> {
        hq_assert!(
            (index as usize) < self.locals.try_borrow()?.len() + self.params.len(),
            "Tried to free up out-of-bounds local"
        );
        hq_assert!(
            (index as usize) >= self.params.len(),
            "Tried to free a param"
        );
        let locals = self.locals.try_borrow()?;
        #[expect(
            clippy::unwrap_used,
            reason = "already checked that index is in bounds"
        )]
        let val_type = locals.get(index as usize - self.params.len()).unwrap();

        self.available_locals
            .try_borrow_mut()?
            .entry(*val_type)
            .or_default()
            .insert(index);

        Ok(())
    }

    pub fn add_instructions(
        &self,
        instructions: impl IntoIterator<Item = Instruction>,
    ) -> HQResult<()> {
        self.instructions()
            .try_borrow_mut()
            .map_err(|_| make_hq_bug!("couldn't mutably borrow cell"))?
            .extend(instructions);
        Ok(())
    }

    /// Takes ownership of the function and returns the backing `wasm_encoder` `Function`
    pub fn finish(
        self,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        events: &BTreeMap<Event, Vec<u32>>,
        types: &Rc<TypeRegistry>,
        threads_count_global: u32,
        spawn_new_thread_func: u32,
        spawn_thread_in_stack_func: u32,
        imported_func_count: u32,
        static_func_count: u32,
        imported_global_count: u32,
        steps: &Rc<RefCell<Vec<Self>>>,
    ) -> HQResult<()> {
        let mut func = Function::new_with_locals_types(self.locals.take());
        for instruction in self.instructions().take() {
            for real_instruction in instruction.eval(
                events,
                types,
                threads_count_global,
                spawn_new_thread_func,
                spawn_thread_in_stack_func,
                imported_func_count,
                static_func_count,
                imported_global_count,
                steps,
            )? {
                func.instruction(&real_instruction);
            }
        }
        func.instruction(&wasm_encoder::Instruction::End);
        let type_index = self
            .registries()
            .types()
            .function(self.params.into(), self.output.into())?;
        funcs.function(type_index);
        code.function(&func);
        Ok(())
    }

    fn compile_instructions(&self, opcodes: &[IrOpcode]) -> HQResult<Vec<Instruction>> {
        let instrs = wrap_instructions(self, Rc::from(&[] as &[_]), opcodes)?;
        Ok(instrs)
    }

    pub fn compile_step(
        step: &RefCell<Step>,
        step_index: StepIndex,
        steps: &Rc<RefCell<Vec<Self>>>,
        registries: Rc<Registries>,
        flags: WasmFlags,
        costume_names: Rc<Vec<Vec<Box<str>>>>,
        initial_layers: Box<[u32]>,
    ) -> HQResult<Self> {
        hq_assert!(
            step.try_borrow()?.used_non_inline(),
            "step should be marked as used non-inline to compile normally"
        );
        hq_assert_eq!(
            step_index.0,
            steps.try_borrow()?.len(),
            "tried to compile step that wasn't the next one scheduled"
        );
        if let Some(step_func) = steps.try_borrow()?.get(step_index.0) {
            return Ok(step_func.clone());
        }
        let target = if step.try_borrow()?.context().target().is_stage() {
            StepTarget::Stage
        } else {
            StepTarget::Sprite(
                registries
                    .sprites()
                    .register_default(Rc::clone(step.try_borrow()?.context().target()))?,
            )
        };
        let target_index = step.try_borrow()?.context().target().index();
        let step_func = if let Some(ref proc_context) = step.try_borrow()?.context().proc_context {
            let params = if step.try_borrow()?.context().warp {
                (*proc_context.arg_vars)
                    .borrow()
                    .iter()
                    .map(|var| WasmProject::ir_type_to_wasm(*var.possible_types()))
                    .chain([
                        <TNonNullable<TStackArray>>::ty(registries.types())?,
                        TypeRegistry::STRUCT_REF,
                        ValType::I32,
                    ])
                    .collect()
            } else {
                Box::from([
                    <TNonNullable<TStackArray>>::ty(registries.types())?,
                    TypeRegistry::STRUCT_REF,
                    ValType::I32,
                ])
            };
            let outputs = if step.try_borrow()?.context().warp {
                (*proc_context.ret_vars)
                    .borrow()
                    .iter()
                    .map(|var| WasmProject::ir_type_to_wasm(*var.possible_types()))
                    .collect::<Box<[_]>>()
            } else {
                Box::from([])
            };
            Self::new_with_types(
                params,
                outputs,
                registries,
                flags,
                target,
                target_index,
                costume_names,
                initial_layers,
            )
        } else {
            Self::new(
                registries,
                flags,
                target,
                target_index,
                costume_names,
                initial_layers,
            )?
        };
        if let Some(ref proc_context) = step.try_borrow()?.context().proc_context
            && !step.try_borrow()?.context().warp
        {
            let arg_struct_type = step_func
                .registries()
                .types()
                .proc_arg_struct_type(&(*proc_context.arg_vars).borrow())?;
            let struct_local = step_func.local(ValType::Ref(RefType {
                nullable: false,
                heap_type: HeapType::Concrete(arg_struct_type),
            }))?;
            hq_assert_eq!(struct_local, 3);
            step_func.add_instructions(wasm![
                LocalGet(1),
                RefCastNonNull(HeapType::Concrete(arg_struct_type)),
                LocalSet(3),
            ])?;
        }
        let instrs = Self::compile_instructions(&step_func, step.try_borrow()?.opcodes())?;
        step_func.add_instructions(instrs)?;
        steps
            .try_borrow_mut()
            .map_err(|_| make_hq_bug!("couldn't mutably borrow cell"))?
            .push(step_func.clone());
        Ok(step_func)
    }

    pub fn compile_inner_step<S>(&self, step: S) -> HQResult<Vec<Instruction>>
    where
        S: Deref<Target = RefCell<Step>>,
    {
        hq_assert!(
            !step.try_borrow()?.used_non_inline(),
            "inner step should NOT be marked as used non-inline"
        );
        Self::compile_instructions(self, step.try_borrow()?.opcodes())
    }
}
