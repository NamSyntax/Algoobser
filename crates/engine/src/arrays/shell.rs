use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let mut gap = a.len() / 2;
    while gap > 0 {
        // @gap
        // @hide
        t.at("gap", &a)
            .var("gap", gap)
            .emit("visit", format!("Bắt đầu lượt chèn với khoảng cách {gap}."));
        // @show
        for i in gap..a.len() {
            let mut j = i;
            while j >= gap {
                // @hide
                t.at("cmp", &a)
                    .active([j - gap, j])
                    .var("gap", gap)
                    .var("i", i)
                    .var("j", j)
                    .emit(
                        "compare",
                        format!("So sánh {} và {} cách nhau {gap} vị trí.", a[j - gap], a[j]),
                    );
                // @show
                if a[j - gap] <= a[j] {
                    // @cmp
                    break;
                }
                a.swap(j - gap, j); // @swap
                // @hide
                t.swapped("swap", &a, j - gap, j)
                    .var("gap", gap)
                    .var("i", i)
                    .var("j", j)
                    .emit("swap", format!("Đưa {} về chỉ số {}.", a[j - gap], j - gap));
                // @show
                j -= gap;
            }
        }
        gap /= 2;
    }
    a // @finish
    // @end
}
