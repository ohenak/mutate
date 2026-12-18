use serde_json::Value;
use std::path::Path;
pub mod plan;
pub use plan::validate_rule_json;
#[derive(Debug)]
pub struct EngineError {
    pub code: String,
    pub message: String,
    pub exit_code: i32,
}
impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for EngineError {}
impl EngineError {
    pub fn new(code: &str, message: impl Into<String>, exit_code: i32) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            exit_code,
        }
    }
}
pub fn validate(path: &Path) -> Result<Value, EngineError> {
    plan::validate(path)
}
pub fn run(path: &Path, out: &Path) -> Result<Value, EngineError> {
    engine::run(path, out)
}
pub fn improve(path: &Path, out: &Path) -> Result<Value, EngineError> {
    engine::improve(path, out)
}

pub mod workspace;

pub mod adapters;

pub mod engine;

pub mod policy;

pub mod evidence;
