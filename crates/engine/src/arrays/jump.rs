use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Option<usize> {
    // @code
    let a = &req.input; // @start
    let target = req.target;
    let step = a.len().isqrt();
    let mut found = None;
    for lo in (0..a.len()).step_by(step) {
        let hi = (lo + step).min(a.len());
        // @hide
        t.at("edge", a)
            .active([hi - 1])
            .marked(lo..hi - 1)
            .var("lo", lo)
            .var("hi", hi)
            .var("step", step)
            .var("target", target)
            .emit(
                "compare",
                if a[hi - 1] < target {
                    format!(
                        "Cuối khối là {} < {target}. Bỏ toàn bộ khối [{lo}, {hi}).",
                        a[hi - 1]
                    )
                } else {
                    format!(
                        "Cuối khối là {} ≥ {target}. Quét lần lượt trong [{lo}, {hi}).",
                        a[hi - 1]
                    )
                },
            );
        // @show
        if a[hi - 1] < target {
            // @edge
            continue;
        }
        for (offset, &value) in a[lo..hi].iter().enumerate() {
            // @hide
            let i = lo + offset;
            t.at("cmp", a)
                .active([i])
                .marked(i + 1..hi)
                .var("i", i)
                .var("value", value)
                .var("target", target)
                .emit("compare", format!("So sánh a[{i}] = {value} với {target}."));
            // @show
            if value == target {
                // @cmp
                found = Some(lo + offset);
                break;
            }
            if value > target {
                break;
            }
        }
        break;
    }
    found // @finish
    // @end
}
