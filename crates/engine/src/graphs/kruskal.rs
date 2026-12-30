use super::{Board, Graph, N};

// @code
fn root(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}
// @end

pub(super) fn run(graph: &Graph, ui: &mut Board<'_>) {
    // @code
    let mut edges = graph.edges.clone();
    edges.sort_unstable_by_key(|e| (e.weight, e.id)); // @start
    let mut parent: Vec<_> = (0..N).collect();
    let mut size = [1; N];
    let mut cost = 0;
    let mut count = 0;
    // @hide
    ui.marks.metric = "Đại diện";
    ui.marks.values = (0..N as i32).collect();
    ui.show(
        "start",
        "start",
        "Sắp các cạnh theo trọng số tăng dần. Mỗi đỉnh tạo thành một nhóm riêng.",
        vars!("nhóm" => N, "tổng" => cost),
    );
    // @show
    for edge in edges {
        let mut a = root(&mut parent, edge.from);
        let mut b = root(&mut parent, edge.to);
        // @hide
        ui.edge(edge);
        ui.show(
            "try",
            "compare",
            format!(
                "Cạnh {} – {} có hai đầu thuộc nhóm {a} và {b}.",
                edge.from, edge.to
            ),
            vars!("a" => a, "b" => b, "w" => edge.weight),
        );
        // @show
        if a == b {
            // @try
            // @hide
            ui.show(
                "skip",
                "check",
                "Hai đầu cùng nhóm. Cạnh này sẽ tạo chu trình nên phải bỏ qua.",
                vars!("a" => a, "b" => b, "w" => edge.weight),
            );
            // @show
            continue; // @skip
        }
        if size[a] < size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        parent[b] = a;
        size[a] += size[b];
        cost += edge.weight;
        count += 1; // @select
        // @hide
        ui.marks.edges.push(edge.id);
        for u in [edge.from, edge.to] {
            if !ui.marks.done.contains(&u) {
                ui.marks.done.push(u);
            }
        }
        for group in &mut ui.marks.values {
            if *group == b as i32 {
                *group = a as i32;
            }
        }
        ui.show(
            "select",
            "write",
            format!(
                "Gộp nhóm {b} vào nhóm {a}, chọn cạnh {} – {}.",
                edge.from, edge.to
            ),
            vars!("cạnh" => count, "nhóm" => N - count, "tổng" => cost),
        );
        // @show
        if count == N - 1 {
            break;
        }
    }
    let connected = count == N - 1; // @complete
    // @end
    ui.clear();
    if connected {
        ui.show(
            "complete",
            "finish",
            format!("Đã nối đủ {N} đỉnh. Tổng trọng số nhỏ nhất là {cost}."),
            vars!("tổng" => cost, "cạnh" => count),
        );
    } else {
        ui.show(
            "complete",
            "error",
            format!("Còn {} thành phần tách rời, không có cây khung.", N - count),
            vars!("nhóm" => N-count, "cạnh" => count),
        );
    }
}
