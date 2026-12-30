use super::{Board, Graph, N};

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut stack = vec![(0, None)]; // @start
    let mut seen = [false; N];
    let mut order = Vec::new();
    // @hide
    ui.marks.row_name = "Ngăn xếp";
    ui.marks.row.push(0);
    ui.marks.marked.push(0);
    ui.show(
        "start",
        "start",
        "Đưa đỉnh 0 lên ngăn xếp. Đỉnh trên cùng nằm bên phải.",
        vars!("số phần tử" => 1),
    );
    // @show
    while let Some((u, via)) = stack.pop() {
        // @hide
        ui.node(u);
        ui.marks.row.pop();
        ui.marks.marked.clone_from(&ui.marks.row);
        // @show
        if seen[u] {
            // @skip
            // @hide
            ui.show(
                "skip",
                "check",
                format!("Đỉnh {u} đã được thăm. Bỏ qua bản ghi này."),
                vars!("u" => u),
            );
            // @show
            continue;
        }
        seen[u] = true;
        order.push(u); // @visit
        // @hide
        if let Some(id) = via {
            ui.marks.edges.push(id);
            ui.marks.focus = Some(id);
        }
        ui.marks.done.push(u);
        ui.show(
            "visit",
            "visit",
            format!("Lấy đỉnh {u} từ đỉnh ngăn xếp và đánh dấu đã thăm."),
            vars!("u" => u, "đã thăm" => order.len()),
        );
        // @show
        for e in graph.adj[u].iter().rev() {
            if !seen[e.to] {
                stack.push((e.to, Some(e.id))); // @push
                // @hide
                ui.edge(*e);
                ui.marks.row.push(e.to);
                ui.marks.marked.push(e.to);
                ui.show(
                    "push",
                    "write",
                    format!("Thêm đỉnh {} vào ngăn xếp qua cạnh từ {u}.", e.to),
                    vars!("u" => u, "v" => e.to, "số phần tử" => stack.len()),
                );
                // @show
            }
        }
    } // @complete
    // @end
    let count = order.len();
    ui.order(order);
    ui.show(
        "complete",
        "finish",
        format!("Đã duyệt sâu từ 0 và thăm {count} trong {N} đỉnh."),
        vars!("đã thăm" => count),
    );
}
