use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let (mut lo, mut hi) = (0, a.len() - 1);
    while lo < hi {
        let mut changed = false;
        for i in lo..hi {
            // @hide
            t.at("forward", &a)
                .active([i, i + 1])
                .var("lo", lo)
                .var("hi", hi)
                .var("i", i)
                .emit(
                    "compare",
                    format!("Quét sang phải. So sánh {} với {}.", a[i], a[i + 1]),
                );
            // @show
            if a[i] > a[i + 1] {
                // @forward
                a.swap(i, i + 1); // @right
                changed = true;
                // @hide
                t.swapped("right", &a, i, i + 1)
                    .var("i", i)
                    .var("hi", hi)
                    .emit("swap", format!("Đẩy số lớn hơn là {} sang phải.", a[i + 1]));
                // @show
            }
        }
        // @hide
        t.done[hi] = true;
        t.at("high", &a)
            .var("hi", hi)
            .var("changed", changed)
            .emit("check", format!("Số {} đã ở đúng đầu phải.", a[hi]));
        // @show
        if !changed {
            // @high
            break;
        }
        hi -= 1;
        changed = false;
        for i in (lo..hi).rev() {
            // @hide
            t.at("reverse", &a)
                .active([i, i + 1])
                .var("lo", lo)
                .var("hi", hi)
                .var("i", i)
                .emit(
                    "compare",
                    format!("Quét sang trái. So sánh {} với {}.", a[i], a[i + 1]),
                );
            // @show
            if a[i] > a[i + 1] {
                // @reverse
                a.swap(i, i + 1); // @left
                changed = true;
                // @hide
                t.swapped("left", &a, i, i + 1)
                    .var("i", i)
                    .var("lo", lo)
                    .emit("swap", format!("Kéo số nhỏ hơn là {} sang trái.", a[i]));
                // @show
            }
        }
        // @hide
        t.done[lo] = true;
        t.at("low", &a)
            .var("lo", lo)
            .var("changed", changed)
            .emit("check", format!("Số {} đã ở đúng đầu trái.", a[lo]));
        // @show
        if !changed {
            // @low
            break;
        }
        lo += 1;
    }
    a // @finish
    // @end
}
