use serde::Serialize;
use serde_json::{
    Result as JsonResult,
    value::{RawValue, to_raw_value},
};

/// One call of a batch, its parameters serialized once.
pub struct RpcCall {
    pub method: &'static str,
    pub params: Box<RawValue>,
}

impl RpcCall {
    pub fn new(method: &'static str, params: &(impl Serialize + ?Sized)) -> JsonResult<Self> {
        Ok(Self {
            method,
            params: to_raw_value(params)?,
        })
    }
}
