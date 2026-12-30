use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    for end in (1..a.len()).rev() {
        let mut changed = false;
        for i in 0..end {
            // @hide
            t.at("cmp", &a)
                .active([i, i + 1])
                .var("i", i)
                .var("end", end)
                .emit(
                    "compare",
                    if a[i] > a[i + 1] {
                        format!(
                            "{} > {}. Hai giá trị liền kề đang ngược thứ tự.",
                            a[i],
                            a[i + 1]
                        )
                    } else {
                        format!("{} ≤ {}. Giữ nguyên thứ tự.", a[i], a[i + 1])
                    },
                );
            // @show
            if a[i] > a[i + 1] {
                // @cmp
                a.swap(i, i + 1); // @swap
                changed = true;
                // @hide
                t.swapped("swap", &a, i, i + 1)
                    .var("i", i)
                    .var("end", end)
                    .emit(
                        "swap",
                        format!("Đổi chỗ hai phần tử. Số {} dịch sang phải.", a[i + 1]),
                    );
                // @show
            }
        }
        // @hide
        t.done[end] = true;
        t.at("test", &a)
            .var("end", end)
            .var("changed", changed)
            .emit(
                "check",
                if changed {
                    format!("Số {} đã ở đúng vị trí {end}.", a[end])
                } else {
                    "Không có lần đổi chỗ nào trong lượt vừa rồi. Có thể dừng sớm.".into()
                },
            );
        // @show
        if !changed {
            // @test
            break;
        }
    }
    a // @finish
    // @end
}
