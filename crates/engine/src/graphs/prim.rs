use super::{Board, Graph, N};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut heap = BinaryHeap::new();
    let mut taken = [false; N];
    let mut cost = 0;
    let mut u = 0; // @start
    // @hide
    ui.node(0);
    ui.marks.row_name = "Đỉnh trong cây";
    ui.show(
        "start",
        "start",
        "Bắt đầu cây khung ở đỉnh 0. Tổng trọng số ban đầu bằng 0.",
        vars!("u" => u, "tổng" => cost),
    );
    // @show
    loop {
        taken[u] = true; // @take
        // @hide
        ui.node(u);
        ui.marks.done.push(u);
        ui.marks.row.push(u);
        ui.show(
            "take",
            "visit",
            format!("Thêm đỉnh {u} vào cây. Xét các cạnh từ đây ra ngoài cây."),
            vars!("u" => u, "tổng" => cost),
        );
        // @show
        for edge in &graph.adj[u] {
            if !taken[edge.to] {
                heap.push(Reverse((edge.weight, edge.id, u, edge.to))); // @push
                // @hide
                ui.edge(*edge);
                ui.show(
                    "push",
                    "write",
                    format!("Đưa cạnh {u} – {} vào hàng đợi ưu tiên.", edge.to),
                    vars!("u" => u, "v" => edge.to, "w" => edge.weight),
                );
                // @show
            }
        }
        let mut next = None;
        while let Some(Reverse((w, id, from, v))) = heap.pop() {
            // @hide
            ui.marks.focus = Some(id);
            ui.marks.active = vec![from, v];
            // @show
            if taken[v] {
                // @skip
                // @hide
                ui.show(
                    "skip",
                    "check",
                    format!("Bỏ cạnh {from} – {v} vì cả hai đầu đã thuộc cây."),
                    vars!("u" => from, "v" => v, "w" => w),
                );
                // @show
                continue;
            }
            cost += w; // @select
            next = Some(v);
            // @hide
            ui.marks.edges.push(id);
            ui.show(
                "select",
                "write",
                format!("Chọn cạnh nhẹ nhất {from} – {v}, cộng thêm {w}."),
                vars!("u" => from, "v" => v, "w" => w, "tổng" => cost),
            );
            // @show
            break;
        }
        let Some(v) = next else { break };
        u = v;
    }
    let connected = taken.iter().all(|&x| x); // @complete
    // @end
    ui.clear();
    if connected {
        ui.show(
            "complete",
            "finish",
            format!(
                "Cây khung nhỏ nhất có {} cạnh với tổng trọng số {cost}.",
                N - 1
            ),
            vars!("tổng" => cost, "cạnh" => N-1),
        );
    } else {
        ui.show(
            "complete",
            "error",
            "Không có cây khung. Từ 0 không thể tới đủ các đỉnh.",
            vars!("đã nối" => ui.marks.done.len()),
        );
    }
}
