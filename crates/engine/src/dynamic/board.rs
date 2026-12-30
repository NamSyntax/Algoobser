use crate::{Frame, Recorder};
use serde_json::{Value, json};

// Row-major indices are shared by the Rust recurrence and the Svelte grid.
// Keep a separate reveal mask so an unvisited zero never looks like an answer.
pub(super) struct Board<'a> {
    trace: &'a mut Recorder,
    labels: Value,
    visible: Vec<bool>,
}

pub(super) fn display(value: i32) -> String {
    if value == i32::MAX {
        "∞".into()
    } else {
        value.to_string()
    }
}

impl<'a> Board<'a> {
    pub fn new(
        trace: &'a mut Recorder,
        rows: impl IntoIterator<Item = impl ToString>,
        cols: impl IntoIterator<Item = impl ToString>,
        corner: &str,
        note: &str,
    ) -> Self {
        let rows: Vec<_> = rows.into_iter().map(|s| s.to_string()).collect();
        let cols: Vec<_> = cols.into_iter().map(|s| s.to_string()).collect();
        Self {
            trace,
            labels: json!({ "rows": rows, "cols": cols, "corner": corner, "note": note }),
            visible: vec![false; rows.len() * cols.len()],
        }
    }

    fn snapshot(&self, cells: &[i32]) -> Vec<i32> {
        debug_assert_eq!(cells.len(), self.visible.len());
        cells
            .iter()
            .zip(&self.visible)
            .map(|(&value, &known)| if known { value } else { i32::MIN })
            .collect()
    }

    pub fn start(
        &mut self,
        marker: &'static str,
        cells: &[i32],
        known: impl IntoIterator<Item = usize>,
        message: impl Into<String>,
    ) {
        for index in known {
            self.visible[index] = true;
        }
        self.trace.push(
            marker,
            Frame {
                kind: "start",
                message: message.into(),
                values: self.snapshot(cells),
                extra: self.labels.clone(),
                ..Frame::default()
            },
        );
    }

    pub fn write<const N: usize>(
        &mut self,
        marker: &'static str,
        cells: &[i32],
        index: usize,
        dependencies: &[usize],
        vars: [(&'static str, i32); N],
        message: impl Into<String>,
    ) {
        self.visible[index] = true;
        debug_assert!(dependencies.iter().all(|&d| self.visible[d]));
        self.trace.push(
            marker,
            Frame {
                kind: "write",
                message: message.into(),
                values: self.snapshot(cells),
                active: vec![index],
                marked: dependencies.to_vec(),
                vars: vars.map(|(key, value)| (key, display(value))).into(),
                extra: self.labels.clone(),
                ..Frame::default()
            },
        );
    }

    pub fn finish(
        &mut self,
        marker: &'static str,
        cells: &[i32],
        answer: usize,
        path: impl IntoIterator<Item = usize>,
        message: String,
    ) {
        debug_assert!(self.visible.iter().all(|&known| known));
        let mut done = vec![answer];
        done.extend(path.into_iter().filter(|&i| i != answer));
        self.trace.push(
            marker,
            Frame {
                kind: "finish",
                message,
                values: cells.to_vec(),
                done,
                vars: vec![("Kết quả", display(cells[answer]))],
                extra: self.labels.clone(),
                ..Frame::default()
            },
        );
    }
}

pub(super) fn paired<'a>(trace: &'a mut Recorder, a: &[i32], b: &[i32]) -> Board<'a> {
    let labels = |sequence: &[i32]| -> Vec<String> {
        std::iter::once("∅".to_string())
            .chain(sequence.iter().map(i32::to_string))
            .collect()
    };
    Board::new(
        trace,
        labels(a),
        labels(b),
        "A / B",
        "Hàng đọc dần dãy A, cột đọc dần dãy B. ∅ là dãy rỗng.",
    )
}

pub(super) fn borders(m: usize, n: usize) -> impl Iterator<Item = usize> {
    (0..=n).chain((1..=m).map(move |i| i * (n + 1)))
}
