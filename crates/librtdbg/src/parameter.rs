use std::{
    collections::HashMap,
    ffi::{CStr, CString},
};

use rhai::{CustomType, Dynamic, EvalAltResult, TypeBuilder, export_module};

use crate::{
    arch::NativeRegisterStruct,
    error::Error,
    memory::MemoryBlock,
    register::{Register, RegisterSnapshot},
    utils::{FromU128, ToU128},
};

#[derive(Debug, Clone, PartialEq, CustomType)]
#[rhai_type(extra = Self::build_extra)]
pub struct Parameter {
    #[rhai_type(skip)]
    pub location: ParameterLocation,
    #[rhai_type(skip)]
    pub value: ParameterValue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParameterValue {
    U8(Option<u8>),
    U16(Option<u16>),
    U32(Option<u32>),
    U64(Option<u64>),
    I8(Option<i8>),
    I16(Option<i16>),
    I32(Option<i32>),
    I64(Option<i64>),
    F32(Option<f32>),
    F64(Option<f64>),
    CStr(Option<String>),
    Bundle(Vec<Parameter>),
    NamedBundle(HashMap<String, Parameter>),
    Ptr(Option<u64>, Box<Parameter>),
    NullPtr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParameterLocation {
    Absolute(u64),
    // This is used for stack and pointer-relative addressing
    Relative(i64),
    Reg(Register),
}

impl Parameter {
    fn build_extra(builder: &mut TypeBuilder<Self>) {
        builder
            .with_indexer_get_set(
                Self::rhai_integer_indexer_get,
                Self::rhai_integer_indexer_set,
            )
            .with_indexer_get_set(Self::rhai_string_indexer_get, Self::rhai_string_indexer_set)
            .with_fn(
                "resolve",
                |p: &mut Parameter| -> Result<(), Box<EvalAltResult>> {
                    p.try_resolve::<NativeRegisterStruct>(None, None)
                        .map_err(|e| e.to_string().into())
                },
            )
            .with_fn(
                "commit",
                |p: &mut Parameter| -> Result<(), Box<EvalAltResult>> {
                    p.try_commit::<NativeRegisterStruct>(None, None)
                        .map_err(|e| e.to_string().into())
                },
            )
            .on_print(|v| format!("{v:?}"))
            .on_debug(|v| format!("{v:?}"));
    }

    fn rhai_integer_indexer_get(&mut self, index: i64) -> Result<Dynamic, Box<EvalAltResult>> {
        if let ParameterValue::Bundle(ref p) = self.value {
            return match p.get(index as usize) {
                Some(v) => Ok(Dynamic::from(v.clone())),
                None => Err("index out of bounds".into()),
            };
        }

        Err("cannot index non-Bundle Parameter".into())
    }

    fn rhai_integer_indexer_set(
        &mut self,
        index: i64,
        value: Dynamic,
    ) -> Result<(), Box<EvalAltResult>> {
        if let ParameterValue::Bundle(ref mut p) = self.value {
            let index = index as usize;

            if index >= p.len() {
                return Err("index out of bounds".into());
            }

            p[index] = value.try_cast().ok_or("expected Parameter")?;

            return Ok(());
        }

        Err("cannot index non-Bundle Parameter".into())
    }

    fn rhai_string_indexer_get(&mut self, index: &str) -> Result<Dynamic, Box<EvalAltResult>> {
        if index == "parameter_location" {
            return Ok(Dynamic::from(self.location));
        }

        if index == "parameter_value" {
            return Ok(Dynamic::from(self.value.clone()));
        }

        Ok(match &mut self.value {
            ParameterValue::Ptr(_, p) => p.rhai_string_indexer_get(index)?,
            ParameterValue::NamedBundle(h) => match h.get(index) {
                Some(p) => Dynamic::from(p.clone()),
                None => return Err(format!("no such field `{}`", index).into()),
            },
            ParameterValue::Bundle(v) => match v.as_mut_slice() {
                [only] => {
                    return only.rhai_string_indexer_get(index);
                }
                _ => {
                    return Err(format!(
                        "Bundle passthrough need a single child, found {} children",
                        v.len()
                    )
                    .into());
                }
            },
            ParameterValue::U8(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::U16(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::U32(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::U64(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::I8(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::I16(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::I32(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::I64(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::F32(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::F64(Some(v)) if index == "val" => Dynamic::from_int(*v as i64),
            ParameterValue::CStr(Some(v)) if index == "val" => v.to_string().into(),
            _ if index == "val" => return Err("value not resolved".into()),
            _ => return Err("cannot string index non-NamedPtr Parameter".into()),
        })
    }

    fn rhai_string_indexer_set(
        &mut self,
        index: &str,
        value: Dynamic,
    ) -> Result<(), Box<EvalAltResult>> {
        if index == "parameter_location" {
            self.location = value.try_cast().ok_or("expected ParameterLocation")?;

            return Ok(());
        }

        if index == "parameter_value" {
            self.value = value.try_cast().ok_or("expected ParameterValue")?;

            return Ok(());
        }

        match &mut self.value {
            ParameterValue::Ptr(_, p) => p.rhai_string_indexer_set(index, value)?,
            ParameterValue::NamedBundle(h) => {
                let parameter = value.try_cast().ok_or("expected Parameter")?;

                h.insert(index.to_string(), parameter);
            }
            ParameterValue::Bundle(v) => match v.as_mut_slice() {
                [only] => return only.rhai_string_indexer_set(index, value),
                _ => {
                    return Err(format!(
                        "Bundle passthrough need a single pointee, found {} children",
                        v.len()
                    )
                    .into());
                }
            },
            a if index == "val" => *a = value.try_cast().ok_or("expected ParameterValue")?,
            _ => return Err("cannot string index non-NamedPtr Parameter".into()),
        }

        Ok(())
    }

    // Make it easier to construct a pointer to a specific ParameterValue
    pub fn deref(what: ParameterLocation, to: ParameterValue) -> Parameter {
        Parameter {
            location: what,
            value: ParameterValue::Ptr(
                None,
                Box::new(Parameter {
                    location: ParameterLocation::Relative(0),
                    value: to,
                }),
            ),
        }
    }

    pub fn try_resolve<R: RegisterSnapshot>(
        &mut self,
        register_snapshot: Option<&R>,
        base: Option<u64>,
    ) -> Result<(), Error> {
        match &mut self.value {
            ParameterValue::U8(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::U16(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::U32(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::U64(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::I8(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::I16(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::I32(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::I64(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::F32(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::F64(v) => {
                *v = Some(Self::acquire_value(
                    &self.location,
                    register_snapshot,
                    base,
                )?)
            }
            ParameterValue::CStr(v) => {
                *v = Some(
                    Self::acquire_cstr(&self.location, base)?
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            ParameterValue::Bundle(vec) => {
                let new_base = match self.location {
                    ParameterLocation::Absolute(addy) => Some(addy),
                    ParameterLocation::Relative(rel) => base.map(|b| b.saturating_add_signed(rel)),
                    ParameterLocation::Reg(_) => {
                        return Err(Error::RegisterLocationBundleNotPermitted);
                    }
                };

                for parameter in vec {
                    parameter.try_resolve(register_snapshot, new_base)?;
                }
            }
            ParameterValue::NamedBundle(hashmap) => {
                let new_base = match self.location {
                    ParameterLocation::Absolute(addy) => Some(addy),
                    ParameterLocation::Relative(rel) => base.map(|b| b.saturating_add_signed(rel)),
                    ParameterLocation::Reg(_) => {
                        return Err(Error::RegisterLocationBundleNotPermitted);
                    }
                };

                for parameter in hashmap.values_mut() {
                    parameter.try_resolve(register_snapshot, new_base)?;
                }
            }
            ParameterValue::Ptr(v, parameter) => {
                let new_base = Self::acquire_value(&self.location, register_snapshot, base)?;

                if new_base == 0 {
                    self.value = ParameterValue::NullPtr;
                    return Ok(());
                }

                *v = Some(new_base);

                parameter.try_resolve(register_snapshot, Some(new_base))?;
            }
            ParameterValue::NullPtr => (),
        }

        Ok(())
    }

    pub fn try_commit<R: RegisterSnapshot>(
        &self,
        mut register_snapshot: Option<&mut R>,
        base: Option<u64>,
    ) -> Result<(), Error> {
        match &self.value {
            ParameterValue::U8(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::U16(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::U32(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::U64(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::I8(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::I16(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::I32(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::I64(Some(v)) => {
                Self::commit_value(*v, &self.location, register_snapshot, base)?;
            }
            ParameterValue::F32(Some(v)) => {
                Self::commit_value(v.to_bits(), &self.location, register_snapshot, base)?;
            }
            ParameterValue::F64(Some(v)) => {
                Self::commit_value(v.to_bits(), &self.location, register_snapshot, base)?;
            }
            ParameterValue::CStr(Some(string)) => {
                let cstring = CString::new(string.clone()).map_err(|_| Error::InvalidCString)?;

                Self::commit_cstr(&cstring, &self.location, base)?;
            }
            ParameterValue::Bundle(vec) => {
                let new_base = match self.location {
                    ParameterLocation::Absolute(addy) => Some(addy),
                    ParameterLocation::Relative(rel) => base.map(|b| b.saturating_add_signed(rel)),
                    ParameterLocation::Reg(_) => {
                        return Err(Error::RegisterLocationBundleNotPermitted);
                    }
                };

                for parameter in vec {
                    parameter.try_commit(register_snapshot.as_deref_mut(), new_base)?;
                }
            }
            ParameterValue::NamedBundle(hashmap) => {
                let new_base = match self.location {
                    ParameterLocation::Absolute(addy) => Some(addy),
                    ParameterLocation::Relative(rel) => base.map(|b| b.saturating_add_signed(rel)),
                    ParameterLocation::Reg(_) => {
                        return Err(Error::RegisterLocationBundleNotPermitted);
                    }
                };

                for parameter in hashmap.values() {
                    parameter.try_commit(register_snapshot.as_deref_mut(), new_base)?;
                }
            }
            ParameterValue::Ptr(Some(addy), parameter) => {
                // We first construct, and only after do we write the pointer
                let register_snapshot_local =
                    register_snapshot.ok_or(Error::RegisterButNoRegisterFile)?;

                parameter.try_commit(Some(register_snapshot_local), Some(*addy))?;

                Self::commit_value(*addy, &self.location, Some(register_snapshot_local), base)?;
            }
            ParameterValue::NullPtr => (),
            _ => (),
        }

        Ok(())
    }

    pub fn acquire_value<T: Copy + FromU128, R: RegisterSnapshot>(
        location: &ParameterLocation,
        register_snapshot: Option<&R>,
        base: Option<u64>,
    ) -> Result<T, Error> {
        Ok(match location {
            ParameterLocation::Absolute(addy) => {
                let memory = MemoryBlock::at(*addy);

                memory.load(0)?
            }
            ParameterLocation::Relative(o) => {
                let memory = MemoryBlock::at(base.ok_or(Error::RelativeButNoBase)?);

                memory.load(*o)?
            }
            ParameterLocation::Reg(reg) => T::from_u128(
                register_snapshot
                    .as_ref()
                    .ok_or(Error::RegisterButNoRegisterFile)?
                    .acquire_value(reg),
            ),
        })
    }

    pub fn commit_value<T: Copy + FromU128 + ToU128 + PartialEq, R: RegisterSnapshot>(
        value: T,
        location: &ParameterLocation,
        register_snapshot: Option<&mut R>,
        base: Option<u64>,
    ) -> Result<(), Error> {
        if Self::acquire_value::<T, R>(location, register_snapshot.as_deref(), base)? == value {
            return Ok(());
        }

        match location {
            ParameterLocation::Absolute(addy) => {
                let memory = MemoryBlock::at(*addy);

                memory.store(0, value)?;
            }
            ParameterLocation::Relative(o) => {
                let memory = MemoryBlock::at(base.ok_or(Error::RelativeButNoBase)?);

                memory.store(*o, value)?;
            }
            ParameterLocation::Reg(reg) => {
                register_snapshot
                    .ok_or(Error::RegisterButNoRegisterFile)?
                    .set_value(reg, value.to_u128());
            }
        }

        Ok(())
    }

    pub fn acquire_cstr(
        location: &ParameterLocation,
        base: Option<u64>,
    ) -> Result<&'static CStr, Error> {
        match location {
            ParameterLocation::Absolute(addy) => {
                let memory = MemoryBlock::at(*addy);

                Ok(memory.load_cstr(0)?)
            }
            ParameterLocation::Relative(o) => {
                let memory = MemoryBlock::at(base.ok_or(Error::RelativeButNoBase)?);

                Ok(memory.load_cstr(*o)?)
            }
            ParameterLocation::Reg(_) => Err(Error::CannotLoadCStrFromRegister),
        }
    }

    pub fn commit_cstr(
        value: &CStr,
        location: &ParameterLocation,
        base: Option<u64>,
    ) -> Result<(), Error> {
        if Self::acquire_cstr(location, base)? == value {
            return Ok(());
        }

        match location {
            ParameterLocation::Absolute(addy) => {
                let memory = MemoryBlock::at(*addy);

                memory.store_cstr(0, value)?;
            }
            ParameterLocation::Relative(o) => {
                let memory = MemoryBlock::at(base.ok_or(Error::RelativeButNoBase)?);

                memory.store_cstr(*o, value)?;
            }
            ParameterLocation::Reg(_) => return Err(Error::CannotStoreCStrToRegister),
        }

        Ok(())
    }
}

// Expose Parameter::create() and Parameter::deref() to rhai
#[export_module]
pub mod parameter_module {
    use crate::parameter::{Parameter, ParameterLocation, ParameterValue};

    pub fn create(location: ParameterLocation, value: ParameterValue) -> Parameter {
        Parameter { location, value }
    }

    pub fn deref(what: ParameterLocation, to: ParameterValue) -> Parameter {
        Parameter::deref(what, to)
    }
}

// To make the `ParameterValue` enum work properly
#[export_module]
pub mod parametervalue_module {
    use rhai::{Array, Dynamic, EvalAltResult, Map};

    use crate::rhai_utils::{parse_array, parse_map};

    // Convenience
    #[rhai_fn(global, get = "enum_type", pure)]
    pub fn get_type(paramv: &mut ParameterValue) -> String {
        match paramv {
            ParameterValue::U8(_) => "U8".to_string(),
            ParameterValue::U16(_) => "U16".to_string(),
            ParameterValue::U32(_) => "U32".to_string(),
            ParameterValue::U64(_) => "U64".to_string(),
            ParameterValue::I8(_) => "I8".to_string(),
            ParameterValue::I16(_) => "I16".to_string(),
            ParameterValue::I32(_) => "I32".to_string(),
            ParameterValue::I64(_) => "I64".to_string(),
            ParameterValue::F32(_) => "F32".to_string(),
            ParameterValue::F64(_) => "F64".to_string(),
            ParameterValue::CStr(_) => "CStr".to_string(),
            ParameterValue::Bundle(_) => "Bundle".to_string(),
            ParameterValue::NamedBundle(_) => "NamedBundle".to_string(),
            ParameterValue::Ptr(_, _) => "Ptr".to_string(),
            ParameterValue::NullPtr => "NullPtr".to_string(),
        }
    }

    #[rhai_fn(global, get = "field_0", pure)]
    pub fn get_field_0(paramv: &mut ParameterValue) -> Dynamic {
        match paramv {
            ParameterValue::U8(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::U16(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::U32(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::U64(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::I8(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::I16(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::I32(Some(v)) => Dynamic::from_int(*v as i64),
            ParameterValue::I64(Some(v)) => Dynamic::from_int(*v),
            ParameterValue::F32(Some(v)) => Dynamic::from_float(*v as f64),
            ParameterValue::F64(Some(v)) => Dynamic::from_float(*v),
            ParameterValue::CStr(Some(v)) => v.clone().into(),
            ParameterValue::Bundle(vec) => vec.clone().into(),
            ParameterValue::NamedBundle(map) => map.clone().into(),
            ParameterValue::Ptr(Some(v), _) => Dynamic::from_int(*v as i64),
            _ => Dynamic::UNIT,
        }
    }

    #[rhai_fn(global, get = "field_1", pure)]
    pub fn get_field_1(paramv: &mut ParameterValue) -> Dynamic {
        match paramv {
            ParameterValue::Ptr(_, parameter) => Dynamic::from(parameter.as_ref().clone()),
            _ => Dynamic::UNIT,
        }
    }

    // Constructors
    #[allow(nonstandard_style)]
    pub const NullPtr: ParameterValue = ParameterValue::NullPtr;

    pub const U8: ParameterValue = ParameterValue::U8(None);

    #[rhai_fn(name = "U8")]
    pub fn u8_val(value: i64) -> ParameterValue {
        ParameterValue::U8(Some(value as u8))
    }

    pub const U16: ParameterValue = ParameterValue::U16(None);

    #[rhai_fn(name = "U16")]
    pub fn u16_val(value: i64) -> ParameterValue {
        ParameterValue::U16(Some(value as u16))
    }

    pub const U32: ParameterValue = ParameterValue::U32(None);

    #[rhai_fn(name = "U32")]
    pub fn u32_val(value: i64) -> ParameterValue {
        ParameterValue::U32(Some(value as u32))
    }

    pub const U64: ParameterValue = ParameterValue::U64(None);

    #[rhai_fn(name = "U64")]
    pub fn u64_val(value: i64) -> ParameterValue {
        ParameterValue::U64(Some(value as u64))
    }

    pub const I8: ParameterValue = ParameterValue::I8(None);

    #[rhai_fn(name = "I8")]
    pub fn i8_val(value: i64) -> ParameterValue {
        ParameterValue::I8(Some(value as i8))
    }

    pub const I16: ParameterValue = ParameterValue::I16(None);

    #[rhai_fn(name = "I16")]
    pub fn i16_val(value: i64) -> ParameterValue {
        ParameterValue::I16(Some(value as i16))
    }

    pub const I32: ParameterValue = ParameterValue::I32(None);

    #[rhai_fn(name = "I32")]
    pub fn i32_val(value: i64) -> ParameterValue {
        ParameterValue::I32(Some(value as i32))
    }

    pub const I64: ParameterValue = ParameterValue::I64(None);

    #[rhai_fn(name = "I64")]
    pub fn i64_val(value: i64) -> ParameterValue {
        ParameterValue::I64(Some(value))
    }

    pub const F32: ParameterValue = ParameterValue::F32(None);

    #[rhai_fn(name = "F32")]
    pub fn f32_val(value: f64) -> ParameterValue {
        ParameterValue::F32(Some(value as f32))
    }

    pub const F64: ParameterValue = ParameterValue::F64(None);

    #[rhai_fn(name = "F64")]
    pub fn f64_val(value: f64) -> ParameterValue {
        ParameterValue::F64(Some(value))
    }

    #[allow(nonstandard_style)]
    pub const CStr: ParameterValue = ParameterValue::CStr(None);

    #[rhai_fn(name = "CStr", return_raw)]
    pub fn cstr_val(value: String) -> Result<ParameterValue, Box<EvalAltResult>> {
        Ok(ParameterValue::CStr(Some(value)))
    }

    #[rhai_fn(name = "Bundle", return_raw)]
    pub fn bundle_val(parameters: Array) -> Result<ParameterValue, Box<EvalAltResult>> {
        Ok(ParameterValue::Bundle(
            parse_array(parameters).ok_or("Array was not of type Parameter")?,
        ))
    }

    #[rhai_fn(name = "NamedBundle", return_raw)]
    pub fn named_bundle(parameters: Map) -> Result<ParameterValue, Box<EvalAltResult>> {
        Ok(ParameterValue::NamedBundle(
            parse_map(parameters).ok_or("Map was not of type Parameter")?,
        ))
    }

    #[rhai_fn(name = "Ptr", return_raw)]
    pub fn ptr_no_addy(child: Parameter) -> Result<ParameterValue, Box<EvalAltResult>> {
        Ok(ParameterValue::Ptr(None, Box::new(child)))
    }

    #[rhai_fn(name = "Ptr", return_raw)]
    pub fn ptr_with_addy(
        addy: i64,
        child: Parameter,
    ) -> Result<ParameterValue, Box<EvalAltResult>> {
        Ok(ParameterValue::Ptr(Some(addy as u64), Box::new(child)))
    }
}

#[export_module]
pub mod parameterlocation_module {
    use rhai::Dynamic;

    // Convenience
    #[rhai_fn(global, get = "enum_type", pure)]
    pub fn get_type(paraml: &mut ParameterLocation) -> String {
        match paraml {
            ParameterLocation::Absolute(_) => "Absolute".to_string(),
            ParameterLocation::Relative(_) => "Relative".to_string(),
            ParameterLocation::Reg(_) => "Reg".to_string(),
        }
    }

    #[rhai_fn(global, get = "value", pure)]
    pub fn get_value(paraml: &mut ParameterLocation) -> Dynamic {
        match paraml {
            ParameterLocation::Absolute(v) => Dynamic::from_int(*v as i64),
            ParameterLocation::Relative(v) => Dynamic::from_int(*v),
            ParameterLocation::Reg(register) => Dynamic::from(*register),
        }
    }

    // Constructors
    #[allow(nonstandard_style)]
    pub fn Absolute(value: i64) -> ParameterLocation {
        ParameterLocation::Absolute(value as u64)
    }

    #[allow(nonstandard_style)]
    pub fn Relative(value: i64) -> ParameterLocation {
        ParameterLocation::Relative(value)
    }

    #[allow(nonstandard_style)]
    pub fn Reg(value: Register) -> ParameterLocation {
        ParameterLocation::Reg(value)
    }
}
