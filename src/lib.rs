#![feature(stmt_expr_attributes)] // used in error.rs for panic mode
#![feature(associated_type_defaults)] // used in registry.rs for default key type for NamedRegistry
#![feature(deref_patterns)] // used in ir/blocks/special.rs to match Box<[_]> as array
#![feature(iterator_try_reduce)] // used in instructions/input_switcher.rs for building return type
#![feature(try_find)] // used in ir/proc.rs for finding prototype/def blocks
#![feature(arbitrary_self_types)] // used in ir/types.rs to take `&mut Rc<Self>` as self type for `TypeStack`
#![feature(macro_metavar_expr)]
#![allow(
    incomplete_features,
    reason = "gca & specialisation needed for tylist filtering etc"
)]
#![feature(specialization)] // used in wasm/registries/types/{tyfp,subtypes}.rs
#![feature(
    generic_const_items,
    gca_min_const_items,
    gca_const_items,
    inherent_associated_types,
    generic_const_parameter_types
)]
#![doc(html_logo_url = "https://hyperquark.edgecompute.app/logo.png")]
#![doc(html_favicon_url = "https://hyperquark.edgecompute.app/favicon.ico")]
#![warn(clippy::cargo, clippy::nursery, clippy::pedantic)]
#![allow(
    clippy::non_std_lazy_statics,
    reason = "bug in clippy (https://github.com/rust-lang/rust-clippy/issues/14729)"
)]
#![allow(
    clippy::missing_errors_doc,
    reason = "Too many Results everywhere to document every possible error case. Errors should be \
              self-descriptive and user readable anyway."
)]
#![allow(clippy::too_many_arguments, reason = "unavoidable at this stage")]
#![allow(clippy::too_many_lines, reason = "unavoidable at this stage")]
#![allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "too many false positives on WasmFlags, which will grow in future"
)]
#![allow(clippy::missing_panics_doc, reason = "too many false positives")]
#![allow(
    clippy::multiple_crate_versions,
    reason = "difficult to fix w.r.t. dependencies"
)]
#![allow(
    clippy::option_if_let_else,
    reason = "no clear reason why this is better"
)]
#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "too many instances where it really shouldn't matter"
)]
#![deny(clippy::allow_attributes, clippy::allow_attributes_without_reason)]
#![warn(
    clippy::alloc_instead_of_core,
    clippy::clone_on_ref_ptr,
    clippy::dbg_macro,
    clippy::expect_used,
    clippy::get_unwrap,
    clippy::missing_asserts_for_indexing,
    clippy::panic,
    clippy::rc_buffer,
    clippy::redundant_type_annotations,
    clippy::shadow_unrelated,
    clippy::std_instead_of_alloc,
    clippy::std_instead_of_core,
    clippy::unwrap_used,
    clippy::wildcard_enum_match_arm
)]

#[macro_use]
extern crate alloc;
extern crate enum_field_getter;

use wasm_bindgen::prelude::*;

#[macro_use]
pub mod error;
pub mod ir;
pub mod optimisation;
pub mod sb3;
pub mod wasm;
#[macro_use]
pub mod instructions;

#[doc(inline)]
pub use error::{HQError, HQErrorType, HQResult};

pub mod registry;

pub mod rc;

/// commonly used _things_ which would be nice not to have to type out every time
pub mod prelude {
    pub use alloc::borrow::Cow;
    pub use alloc::boxed::Box;
    pub use alloc::collections::{BTreeMap, BTreeSet};
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use core::borrow::Borrow;
    pub use core::cell::RefCell;
    pub use core::fmt;
    use core::hash::BuildHasherDefault;
    pub use core::marker::PhantomPinned;
    pub use core::pin::Pin;

    use hashers::fnv::FNV1aHasher64;
    use indexmap;

    pub use crate::rc::{Rc, Weak};
    pub use crate::registry::{
        NamedRegistrar, NamedRegistry, NamedRegistryItem, NamedRegistryItemOverride, Registry,
        RegistryDefault, RegistryType, TryNamedRegistryItemOverride,
    };
    pub use crate::{HQError, HQResult};
    pub type IndexMap<K, V> = indexmap::IndexMap<K, V, BuildHasherDefault<FNV1aHasher64>>;
    pub type IndexSet<T> = indexmap::IndexSet<T, BuildHasherDefault<FNV1aHasher64>>;

    pub use itertools::Itertools;
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen(js_namespace=console)]
extern "C" {
    pub fn log(s: &str);
    pub fn warn(s: &str);
}

#[cfg(not(target_family = "wasm"))]
pub fn log(s: &str) {
    println!("{s}");
}

#[macro_export]
macro_rules! log {
    ($($args:tt)+) => {{
        $crate::log(format!($($args)+).as_str());
    }}
}

#[cfg(not(target_family = "wasm"))]
pub fn warn(s: &str) {
    println!("{s}");
}

#[macro_export]
macro_rules! warn {
    ($($args:tt)+) => {{
        $crate::warn(format!($($args)+).as_str());
    }}
}

#[cfg(feature = "compiler")]
#[wasm_bindgen]
pub fn sb3_to_wasm(proj: &str, flags: wasm::WasmFlags) -> HQResult<wasm::FinishedWasm> {
    use core::str::FromStr;

    use ir::IrProject;
    use wasm::flags::Switch;

    let sb3_proj = sb3::Sb3Project::from_str(proj)?;
    let ir_proj = IrProject::try_from_sb3(&sb3_proj, &flags)?;
    if flags.print_ir == Switch::On {
        crate::log("ir (before optimisation):");
        crate::log(format!("{ir_proj}").as_str());
    }
    let ssa_token = optimisation::ir_optimise(&ir_proj, &flags)?;
    if flags.print_ir == Switch::On {
        crate::log("ir (after optimisation):");
        crate::log(format!("{ir_proj}").as_str());
    }
    crate::log("optimisation done");
    wasm::WasmProject::from_ir(&ir_proj, ssa_token, flags)?.finish()
}
