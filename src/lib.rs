use std::path::Path;
use serde_json::Value;
pub mod plan;
#[derive(Debug)]
pub struct EngineError { pub code: String, pub message: String, pub exit_code: i32 }
impl std::fmt::Display for EngineError { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {write!(f,"{}: {}",self.code,self.message)} }
impl std::error::Error for EngineError {}
impl EngineError {pub fn new(code:&str,message:impl Into<String>,exit_code:i32)->Self{Self{code:code.into(),message:message.into(),exit_code}}}
pub fn validate(path:&Path)->Result<Value,EngineError>{plan::validate(path)}
pub fn run(_path:&Path,_out:&Path)->Result<Value,EngineError>{Err(EngineError::new("NOT_IMPLEMENTED","Execution adapter is not implemented",3))}
pub fn improve(_path:&Path,_out:&Path)->Result<Value,EngineError>{Err(EngineError::new("NOT_IMPLEMENTED","Improvement adapter is not implemented",3))}
