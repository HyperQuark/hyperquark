use core::cell::{Ref, RefMut};

use super::IrProject;
use super::proc::Proc;
use crate::ir::variable::{TargetLists, TargetVars};
use crate::prelude::*;
use crate::sb3::CostumeDataFormat;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrCostume {
    pub name: Box<str>,
    pub data_format: CostumeDataFormat,
    pub md5ext: Box<str>,
}

#[derive(Debug, Clone)]
pub struct Target {
    is_stage: bool,
    variables: TargetVars,
    lists: TargetLists,
    project: Weak<IrProject>,
    procedures: RefCell<BTreeMap<Box<str>, Rc<Proc>>>,
    index: u32,
    costumes: Box<[IrCostume]>,
    initial_layer: u32,
}

impl Target {
    pub const fn is_stage(&self) -> bool {
        self.is_stage
    }

    pub const fn variables(&self) -> &TargetVars {
        &self.variables
    }

    pub const fn lists(&self) -> &TargetLists {
        &self.lists
    }

    pub const fn initial_layer(&self) -> u32 {
        self.initial_layer
    }

    pub fn project(&self) -> Weak<IrProject> {
        Weak::clone(&self.project)
    }

    pub fn procedures(&self) -> HQResult<Ref<'_, BTreeMap<Box<str>, Rc<Proc>>>> {
        Ok(self.procedures.try_borrow()?)
    }

    pub fn procedures_mut(&self) -> HQResult<RefMut<'_, BTreeMap<Box<str>, Rc<Proc>>>> {
        Ok(self.procedures.try_borrow_mut()?)
    }

    pub const fn index(&self) -> u32 {
        self.index
    }

    pub const fn costumes(&self) -> &[IrCostume] {
        &self.costumes
    }

    pub const fn new(
        is_stage: bool,
        variables: TargetVars,
        lists: TargetLists,
        project: Weak<IrProject>,
        procedures: RefCell<BTreeMap<Box<str>, Rc<Proc>>>,
        index: u32,
        costumes: Box<[IrCostume]>,
        initial_layer: u32,
    ) -> Self {
        Self {
            is_stage,
            variables,
            lists,
            project,
            procedures,
            index,
            costumes,
            initial_layer,
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let is_stage = self.is_stage;
        let index = self.index;
        let variables = self
            .variables
            .iter()
            .map(|(id, var)| format!(r#""{id}": {var}"#))
            .join(", ");
        let lists = self
            .lists
            .iter()
            .map(|(id, list)| format!(r#""{id}": {list}"#))
            .join(", ");
        let procedures = self
            .procedures
            .borrow()
            .iter()
            .map(|(id, proc)| format!(r#""{id}": {proc}"#))
            .join(", ");
        write!(
            f,
            r#"{{
        "is_stage": {is_stage},
        "index": {index},
        "variables": {{ {variables} }},
        "lists": {{ {lists} }},
        "procedures": {{ {procedures} }}
    }}"#
        )
    }
}

impl core::hash::Hash for Target {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.index().hash(state);
    }
}

impl core::cmp::PartialEq for Target {
    fn eq(&self, other: &Self) -> bool {
        self.index() == other.index()
    }
}

impl core::cmp::Eq for Target {}
