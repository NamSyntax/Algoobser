//! Deterministic lesson recordings. Frame 0 is the initial state.
mod source;

use serde::{Deserialize, Serialize};
use source::Source;

pub const FRAME_LIMIT: usize = 5000;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Lesson {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub idea: &'static str,
    pub time: &'static str,
    pub space: &'static str,
    pub input: Vec<i32>,
    pub min_len: usize,
    pub max_len: usize,
    pub min: i32,
    pub max: i32,
    pub edges: Vec<(usize, usize)>,
    pub hint: &'static str,
    pub target: Option<i32>,
    pub target_min: i32,
    pub target_max: i32,
    pub target_label: &'static str,
    pub bug: &'static str,
    #[serde(skip)]
    pub source: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub id: String,
    pub input: Vec<i32>,
    pub target: i32,
    pub bug: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Frame {
    pub values: Vec<i32>,
    pub active: Vec<usize>,
    pub marked: Vec<usize>,
    pub done: Vec<usize>,
    pub vars: Vec<(&'static str, String)>,
    pub extra: serde_json::Value,
    pub kind: &'static str,
    pub message: String,
    pub line: usize,
    pub site: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Recording {
    pub code: Vec<String>,
    pub frames: Vec<Frame>,
}

impl Lesson {
    pub fn validate(&self, req: &Request) -> Result<(), String> {
        if req.id != self.id {
            return Err("Sai mã thuật toán.".into());
        }
        if !(self.min_len..=self.max_len).contains(&req.input.len()) {
            return Err(if self.min_len == self.max_len {
                format!("Cần đúng {} số.", self.min_len)
            } else {
                format!("Nhập từ {} đến {} số.", self.min_len, self.max_len)
            });
        }
        if req.input.iter().any(|v| !(self.min..=self.max).contains(v)) {
            return Err(format!("Giá trị phải từ {} đến {}.", self.min, self.max));
        }
        if self.target.is_some() && !(self.target_min..=self.target_max).contains(&req.target) {
            return Err(format!(
                "{} phải từ {} đến {}.",
                self.target_label, self.target_min, self.target_max
            ));
        }
        if req.bug && self.bug.is_empty() {
            return Err("Bài này chưa có biến thể lỗi.".into());
        }
        Ok(())
    }
}

/// Complete snapshots allow constant-time seeking. Each lesson bounds both the
/// number of elements and the number of transitions before a run can start.
pub struct Recorder {
    source: Source,
    frames: Vec<Frame>,
    error: Option<String>,
}

impl Recorder {
    pub fn new(code: &'static str) -> Result<Self, String> {
        Ok(Self {
            source: Source::parse(code)?,
            frames: Vec::new(),
            error: None,
        })
    }

    pub fn push(&mut self, site: &str, mut frame: Frame) {
        if self.error.is_some() {
            return;
        }
        if self.frames.len() >= FRAME_LIMIT {
            self.error = Some("Quá nhiều bước. Thử bộ dữ liệu nhỏ hơn.".into());
            return;
        }
        let Some((&site, &line)) = self.source.lines.get_key_value(site) else {
            self.error = Some(format!("Không tìm thấy mốc mã nguồn {site}."));
            return;
        };
        frame.site = site;
        frame.line = line;
        self.frames.push(frame);
    }

    pub fn finish(self) -> Result<Recording, String> {
        if let Some(e) = self.error {
            return Err(e);
        }
        if !matches!(self.frames.last().map(|f| f.kind), Some("finish" | "error")) {
            return Err("Bản ghi chưa kết thúc.".into());
        }
        Ok(Recording {
            code: self.source.code,
            frames: self.frames,
        })
    }
}

mod arrays;
mod dynamic;
mod graphs;

pub fn catalog() -> Vec<Lesson> {
    let mut lessons = arrays::catalog();
    lessons.extend(graphs::catalog());
    lessons.extend(dynamic::catalog());
    lessons
}

pub fn execute(req: &Request) -> Result<Recording, String> {
    let lesson = catalog()
        .into_iter()
        .find(|lesson| lesson.id == req.id)
        .ok_or("Không có thuật toán này.")?;
    lesson.validate(req)?;
    let mut recorder = Recorder::new(lesson.source)?;
    match lesson.category {
        "sort" | "search" => arrays::run(req, &mut recorder)?,
        "graph" => graphs::run(req, &mut recorder)?,
        "dp" => dynamic::run(req, &mut recorder)?,
        _ => return Err("Chưa hỗ trợ nhóm thuật toán này.".into()),
    }
    recorder.finish()
}

pub fn record(req: &Request) -> Result<Vec<Frame>, String> {
    Ok(execute(req)?.frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_recordings_never_escape() {
        let mut r = Recorder::new("step(); // @ok").unwrap();
        r.push("missing", Frame::default());
        assert!(r.finish().is_err());
        let mut r = Recorder::new("step(); // @ok").unwrap();
        for _ in 0..=FRAME_LIMIT {
            r.push("ok", Frame::default());
        }
        assert_eq!(r.frames.len(), FRAME_LIMIT);
        assert!(r.error.is_some());
        assert!(r.finish().is_err());
    }
}
