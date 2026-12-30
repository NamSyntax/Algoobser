use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Option<usize> {
    // @code
    let a = &req.input; // @start
    let target = req.target;
    let (mut lo, mut hi) = (0, a.len());
    let mut found = None;
    while lo < hi {
        let last = hi - 1;
        // @hide
        t.at("range", a)
            .marked(lo..hi)
            .var("lo", lo)
            .var("last", last)
            .var("target", target)
            .emit(
                "visit",
                format!(
                    "Kiểm tra {target} có nằm trong khoảng từ {} đến {} hay không.",
                    a[lo], a[last]
                ),
            );
        // @show
        if target < a[lo] || target > a[last] {
            // @range
            break;
        }
        let span = (a[last] - a[lo]) as usize;
        let delta = (target - a[lo]) as usize;
        let pos = lo + (delta * (last - lo)) / span.max(1);
        // @hide
        t.at("cmp", a)
            .active([pos])
            .marked((lo..hi).filter(|&i| i != pos))
            .var("lo", lo)
            .var("pos", pos)
            .var("last", last)
            .var("target", target)
            .emit(
                "compare",
                if span == 0 {
                    format!("Cả đoạn cùng bằng {target}. Chọn chỉ số đầu tiên {pos}.")
                } else {
                    format!(
                        "Nội suy theo tỉ lệ {delta}/{span}, thử a[{pos}] = {}.",
                        a[pos]
                    )
                },
            );
        // @show
        if a[pos] == target {
            // @cmp
            found = Some(pos);
            break;
        }
        if a[pos] < target {
            lo = pos + 1;
        } else {
            hi = pos;
        }
    }
    found // @finish
    // @end
}
