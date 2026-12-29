//! fettle-ui-harness — independent driver for the real `FettleApp` widgets.

pub mod adapter;
pub mod fix2;
pub mod fix3;
pub mod fix4;
pub mod fix5;
pub mod fix6;
pub mod fix7;
pub mod fix8;
pub mod fix9;
pub mod fix10;
pub mod fix11;
pub mod fix12;
pub mod fix13;
pub mod fix14;
pub mod fix15;
pub mod fix16;
pub mod fix17;
pub mod fix18;
pub mod scenarios;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessReport {
    pub schema: String,
    pub case: String,
    pub passed: bool,
    pub app_built: bool,
    pub checks: Vec<Check>,
    pub scene_digest_initial: Option<String>,
    pub scene_digest_final: Option<String>,
    pub exports: Vec<String>,
    pub elapsed_ms: f64,
    #[serde(default)]
    pub data: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl HarnessReport {
    pub fn new(case: &str) -> Self {
        Self {
            schema: "fettle.ui-harness/1".into(),
            case: case.into(),
            passed: false,
            app_built: true,
            checks: Vec::new(),
            scene_digest_initial: None,
            scene_digest_final: None,
            exports: Vec::new(),
            elapsed_ms: 0.0,
            data: serde_json::Value::Null,
            notes: None,
        }
    }
    pub fn check(&mut self, name: &str, ok: bool, detail: Option<serde_json::Value>) {
        self.checks.push(Check { name: name.into(), ok, detail });
    }
    pub fn finish(mut self) -> Self {
        self.passed = self.checks.iter().all(|c| c.ok);
        self
    }
}
