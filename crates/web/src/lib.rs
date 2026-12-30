//! A single batched message per run. No calls across the Wasm boundary during playback.
use algo_engine::{Request, execute};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn lessons() -> String {
    serde_json::to_string(&algo_engine::catalog()).expect("static lesson data is serializable")
}

#[wasm_bindgen]
pub fn run(payload: &str) -> Result<String, String> {
    if payload.len() > 2048 {
        return Err("Dữ liệu đầu vào quá dài.".into());
    }
    let req: Request =
        serde_json::from_str(payload).map_err(|_| "Định dạng đầu vào không hợp lệ.")?;
    let trace = execute(&req)?;
    serde_json::to_string(&trace).map_err(|_| "Không thể đọc bản ghi.".to_string())
}
