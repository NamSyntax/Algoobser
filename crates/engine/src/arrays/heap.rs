use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let mut root = a.len() / 2;
    let mut end = a.len();
    while end > 1 {
        if root > 0 {
            root -= 1; // @build
            // @hide
            t.at("build", &a)
                .marked([root])
                .var("root", root)
                .var("end", end)
                .emit(
                    "visit",
                    format!("Xây đống cực đại từ nút {root} có giá trị {}.", a[root]),
                );
            // @show
        } else {
            end -= 1;
            a.swap(0, end); // @extract
            // @hide
            t.done[end] = true;
            t.ids.swap(0, end);
            t.at("extract", &a)
                .active([0])
                .var("root", root)
                .var("end", end)
                .emit(
                    "swap",
                    format!(
                        "Đưa số lớn nhất {} về vị trí {end}. Đống còn {end} phần tử.",
                        a[end]
                    ),
                );
            // @show
        }
        let mut i = root;
        while 2 * i + 1 < end {
            let mut child = 2 * i + 1;
            // @hide
            if child + 1 < end {
                t.at("choose", &a)
                    .active([child, child + 1])
                    .marked([i])
                    .var("i", i)
                    .var("left", child)
                    .var("right", child + 1)
                    .emit(
                        "compare",
                        format!(
                            "Chọn nút con lớn hơn giữa {} và {}.",
                            a[child],
                            a[child + 1]
                        ),
                    );
            }
            // @show
            if child + 1 < end && a[child + 1] > a[child] {
                // @choose
                child += 1;
            }
            // @hide
            t.at("test", &a)
                .active([child])
                .marked([i])
                .var("i", i)
                .var("child", child)
                .var("end", end)
                .emit(
                    "compare",
                    format!("So sánh nút cha {} với nút con {}.", a[i], a[child]),
                );
            // @show
            if a[i] >= a[child] {
                // @test
                break;
            }
            a.swap(i, child); // @swap
            // @hide
            t.swapped("swap", &a, i, child)
                .var("i", i)
                .var("child", child)
                .emit(
                    "swap",
                    format!("Nút con {} lớn hơn nên được đưa lên làm cha.", a[i]),
                );
            // @show
            i = child;
        }
    }
    a // @finish
    // @end
}
