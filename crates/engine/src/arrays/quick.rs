use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Vec<i32> {
    // @code
    let mut a = req.input.clone(); // @start
    let mut stack = vec![(0, a.len())];
    while let Some((lo, hi)) = stack.pop() {
        if hi - lo < 2 {
            // @hide
            if lo < hi {
                t.done[lo] = true;
            }
            // @show
            continue;
        }
        let p = hi - 1;
        let pivot = a[p]; // @pick
        let mut i = lo;
        // @hide
        t.at("pick", &a)
            .marked([p])
            .var("lo", lo)
            .var("hi", hi)
            .var("p", p)
            .var("pivot", pivot)
            .emit(
                "pivot",
                format!("Chọn chốt {pivot} ở cuối đoạn [{lo}, {hi})."),
            );
        // @show
        let end = if req.bug { p - 1 } else { p }; // @bound
        for j in lo..end {
            // @hide
            t.at("cmp", &a)
                .active([j])
                .marked([p])
                .var("i", i)
                .var("j", j)
                .var("pivot", pivot)
                .emit(
                    "compare",
                    if a[j] < pivot {
                        format!("{} < {pivot}. Đưa phần tử này sang vùng bên trái.", a[j])
                    } else {
                        format!("{} ≥ {pivot}. Giữ phần tử này trong vùng bên phải.", a[j])
                    },
                );
            // @show
            if a[j] < pivot {
                // @cmp
                a.swap(i, j); // @swap
                // @hide
                if i != j {
                    t.swapped("swap", &a, i, j)
                        .marked([p])
                        .var("i", i)
                        .var("j", j)
                        .var("pivot", pivot)
                        .emit(
                            "swap",
                            format!(
                                "Đã đổi chỗ {} và {}. Giá trị {} thuộc vùng nhỏ hơn chốt.",
                                a[j], a[i], a[i]
                            ),
                        );
                }
                // @show
                i += 1; // @advance
                // @hide
                t.at("advance", &a)
                    .active([i - 1])
                    .marked([p])
                    .var("i", i)
                    .var("j", j)
                    .var("pivot", pivot)
                    .emit(
                        "visit",
                        format!(
                            "Đã có {} phần tử nhỏ hơn chốt. Ranh giới dịch đến chỉ số {i}.",
                            i - lo
                        ),
                    );
                // @show
            }
        }
        // @hide
        t.at("bound", &a)
            .active(end..p)
            .marked([p])
            .var("end", end)
            .var("i", i)
            .var("p", p)
            .emit(
                "visit",
                if req.bug {
                    format!(
                        "Cận trên {end} bị loại khỏi vòng lặp. Chưa xét a[{end}] = {}.",
                        a[end]
                    )
                } else {
                    format!(
                        "Đã xét đủ {} phần tử trước chốt. Vị trí đặt chốt là {i}.",
                        p - lo
                    )
                },
            );
        // @show
        a.swap(i, p); // @place
        // @hide
        t.ids.swap(i, p);
        t.at("place", &a)
            .active((i != p).then_some(p))
            .marked([i])
            .var("i", i)
            .var("p", p)
            .var("pivot", pivot)
            .emit(
                "pivot",
                format!("Đặt chốt {pivot} tại chỉ số {i}. Kiểm tra các giá trị ở hai bên."),
            );
        // @show
        if let Some(k) = (i + 1..hi).find(|&k| a[k] < pivot) {
            // @check
            // @hide
            t.failed = true;
            t.at("check", &a).active([k]).marked([i])
                .var("k", k).var("a[k]", a[k]).var("pivot", pivot)
                .emit("error", format!("a[{k}] = {} nhỏ hơn chốt {pivot} nhưng lại ở bên phải. Cận {end} đã bỏ sót a[{end}] trước khi đổi chỗ.", a[k]));
            // @show
            return a;
        }
        // @hide
        t.done[i] = true;
        t.at("check", &a).marked([i])
            .var("i", i).var("pivot", pivot)
            .emit("check", format!("Phân hoạch đúng. {} phần tử trái nhỏ hơn {pivot}, {} phần tử phải lớn hơn hoặc bằng {pivot}.", i - lo, hi - i - 1));
        // @show
        let left = (lo, i);
        let right = (i + 1, hi);
        if i - lo < hi - i - 1 {
            stack.extend([right, left]);
        } else {
            stack.extend([left, right]);
        }
    }
    a // @finish
    // @end
}
