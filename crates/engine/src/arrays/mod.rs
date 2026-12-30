use crate::{Frame, Lesson, Recorder, Request};
use serde_json::json;

mod binary;
mod bubble;
mod catalog;
mod cocktail;
mod counting;
mod exponential;
mod heap;
mod insertion;
mod interpolation;
mod jump;
mod linear;
mod merge;
mod quick;
mod radix;
mod selection;
mod shell;

#[cfg(test)]
mod tests;

pub use catalog::catalog;

pub fn run(req: &Request, recorder: &mut Recorder) -> Result<(), String> {
    let sort = req.id.ends_with("-sort");
    if !sort && req.id != "linear-search" && !req.input.is_sorted() {
        return Err("Hãy sắp xếp mảng tăng dần trước khi tìm kiếm.".into());
    }
    let mut t = Steps {
        recorder,
        ids: if sort {
            (0..req.input.len()).collect()
        } else {
            Vec::new()
        },
        done: vec![false; req.input.len()],
        failed: false,
    };
    if sort {
        t.at("start", &req.input).var("n", req.input.len()).emit(
            "start",
            format!("Sắp xếp {} phần tử theo thứ tự tăng dần.", req.input.len()),
        );
        let a = match req.id.as_str() {
            "bubble-sort" => bubble::run(req, &mut t),
            "selection-sort" => selection::run(req, &mut t),
            "insertion-sort" => insertion::run(req, &mut t),
            "merge-sort" => merge::run(req, &mut t),
            "quick-sort" => quick::run(req, &mut t),
            "heap-sort" => heap::run(req, &mut t),
            "shell-sort" => shell::run(req, &mut t),
            "counting-sort" => counting::run(req, &mut t),
            "radix-sort" => radix::run(req, &mut t),
            "cocktail-sort" => cocktail::run(req, &mut t),
            _ => return Err("Thuật toán sắp xếp chưa được hỗ trợ.".into()),
        };
        if !t.failed {
            t.done.fill(true);
            t.at("finish", &a).var("n", a.len()).emit(
                "finish",
                "Mảng đã có thứ tự tăng dần. Mỗi phần tử đều nhỏ hơn hoặc bằng phần tử kế tiếp.",
            );
        }
    } else {
        t.at("start", &req.input)
            .var("n", req.input.len())
            .var("target", req.target)
            .emit(
                "start",
                format!(
                    "Tìm số {} trong mảng {} phần tử.",
                    req.target,
                    req.input.len()
                ),
            );
        let pos = match req.id.as_str() {
            "linear-search" => linear::run(req, &mut t),
            "binary-search" => binary::run(req, &mut t),
            "jump-search" => jump::run(req, &mut t),
            "interpolation-search" => interpolation::run(req, &mut t),
            "exponential-search" => exponential::run(req, &mut t),
            _ => return Err("Thuật toán tìm kiếm chưa được hỗ trợ.".into()),
        };
        if !t.failed {
            let message = if let Some(i) = pos {
                t.done[i] = true;
                format!("Tìm thấy {} ở chỉ số {i}.", req.target)
            } else {
                format!("Mảng không chứa {}.", req.target)
            };
            t.at("finish", &req.input)
                .var("target", req.target)
                .var("index", pos.map_or_else(|| "∅".into(), |i| i.to_string()))
                .emit("finish", message);
        }
    }
    Ok(())
}

// Keep identity separate from values. Equal keys still have different origins.
struct Steps<'a> {
    recorder: &'a mut Recorder,
    ids: Vec<usize>,
    done: Vec<bool>,
    failed: bool,
}

impl Steps<'_> {
    fn at(&mut self, site: &'static str, a: &[i32]) -> Event<'_> {
        Event {
            recorder: self.recorder,
            site,
            frame: Frame {
                values: a.to_vec(),
                done: self
                    .done
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &yes)| yes.then_some(i))
                    .collect(),
                extra: if self.ids.is_empty() {
                    serde_json::Value::Null
                } else {
                    json!({"ids": self.ids})
                },
                ..Frame::default()
            },
        }
    }

    fn swapped(&mut self, site: &'static str, a: &[i32], i: usize, j: usize) -> Event<'_> {
        self.ids.swap(i, j);
        self.at(site, a).active([i, j])
    }
}

struct Event<'a> {
    recorder: &'a mut Recorder,
    site: &'static str,
    frame: Frame,
}

impl Event<'_> {
    fn active(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.frame.active = indices.into_iter().collect();
        self
    }

    fn marked(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.frame.marked = indices.into_iter().collect();
        self
    }

    fn var(mut self, name: &'static str, value: impl ToString) -> Self {
        self.frame.vars.push((name, value.to_string()));
        self
    }

    fn emit(mut self, kind: &'static str, message: impl Into<String>) {
        self.frame.kind = kind;
        self.frame.message = message.into();
        self.recorder.push(self.site, self.frame);
    }
}
