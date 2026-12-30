use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    for i in 0..a.len() - 1 {
        let mut best = i;
        for j in i + 1..a.len() {
            // @hide
            t.at("cmp", &a)
                .active([j])
                .marked([best])
                .var("i", i)
                .var("j", j)
                .var("best", best)
                .emit(
                    "compare",
                    format!("So sánh {} với số nhỏ nhất tạm thời {}.", a[j], a[best]),
                );
            // @show
            if a[j] < a[best] {
                // @cmp
                best = j; // @best
                // @hide
                t.at("best", &a)
                    .marked([best])
                    .var("i", i)
                    .var("best", best)
                    .emit(
                        "visit",
                        format!("Số nhỏ nhất mới là {} tại chỉ số {best}.", a[best]),
                    );
                // @show
            }
        }
        a.swap(i, best); // @swap
        // @hide
        t.done[i] = true;
        t.ids.swap(i, best);
        t.at("swap", &a)
            .active((i != best).then_some(best))
            .var("i", i)
            .var("best", best)
            .emit(
                if i == best { "check" } else { "swap" },
                format!("Số {} đã nằm đúng vị trí {i}.", a[i]),
            );
        // @show
    }
    a // @finish
    // @end
}
