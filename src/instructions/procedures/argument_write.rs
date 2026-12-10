use super::super::prelude::*;
use crate::ir::RcVar;
use crate::wasm::{StepFunc, WasmProject};

#[derive(Clone, Debug)]
pub struct Fields {
    pub index: usize,
    pub arg_var: RcVar,
    pub in_warped: bool,
}

impl fmt::Display for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            r#"{{
        "arg_index": {},
        "arg_var": {},
        "in_warped": {}
    }}"#,
            self.index, self.arg_var, self.in_warped
        )
    }
}

pub fn wasm(
    func: &StepFunc,
    inputs: Rc<[IrType]>,
    Fields {
        index,
        arg_var,
        in_warped,
    }: &Fields,
) -> HQResult<Vec<InternalInstruction>> {
    hq_assert!(
        *in_warped,
        "tried to have an `argument_write` in a non-warped procedure"
    );
    hq_assert!(
        WasmProject::ir_type_to_wasm(*arg_var.possible_types())
            == *func.params().get(*index).ok_or_else(|| make_hq_bug!(
                "proc argument index was out of bounds for func params"
            ))?,
        "proc argument type didn't match that of the corresponding function param"
    );
    let t1 = inputs[0];
    let local = (*index)
        .try_into()
        .map_err(|_| make_hq_bug!("argument index out of bounds"))?;
    Ok(if arg_var.possible_types().is_base_type() {
        wasm![LocalSet(local)]
    } else {
        wasm![
            @boxed(t1),
            LocalSet(local)
        ]
    })
}

pub fn acceptable_inputs(Fields { arg_var, .. }: &Fields) -> HQResult<Rc<[IrType]>> {
    Ok(Rc::from([if arg_var.possible_types().is_none() {
        IrType::Any
    } else {
        *arg_var.possible_types()
    }]))
}

pub fn output_type(_inputs: Rc<[IrType]>, _fields: &Fields) -> HQResult<ReturnType> {
    Ok(ReturnType::None)
}

pub const REQUESTS_SCREEN_REFRESH: bool = false;

pub const fn const_fold(
    _inputs: &[ConstFoldItem],
    _state: &mut ConstFoldState,
    _fields: &Fields,
) -> HQResult<ConstFold> {
    Ok(NotFoldable)
}

#[cfg(test)]
mod test {
    use super::super::super::tests::*;
    use super::*;
    use crate::wasm::WasmFlags;
    use crate::wasm::flags::unit_test_wasm_features;

    #[test]
    fn fields_display_is_valid_json() {
        let fields = make_fields(true, WasmFlags::new(unit_test_wasm_features()));
        assert_valid_json(format!("{fields}"));
    }

    pub fn make_fields(in_warped: bool, flags: WasmFlags) -> Fields {
        let arg_var = RcVar::new(IrType::Any, &VarVal::Float(0.0), None, &flags).unwrap();
        Fields {
            index: 0,
            arg_var,
            in_warped,
        }
    }
}
