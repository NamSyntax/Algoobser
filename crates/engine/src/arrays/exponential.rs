use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Option<usize> {
    // @code
    let a = &req.input; // @start
    let target = req.target;
    let (mut lo, mut hi) = (0, 1);
    let mut found = None;
    while hi < a.len() {
        // @hide
        t.at("edge", a)
            .active([hi - 1])
            .marked(lo..hi - 1)
            .var("lo", lo)
            .var("hi", hi)
            .var("target", target)
            .emit(
                "compare",
                format!(
                    "So sánh phần tử cuối đoạn [{lo}, {hi}) là {} với {target}.",
                    a[hi - 1]
                ),
            );
        // @show
        if a[hi - 1] >= target {
            // @edge
            break;
        }
        lo = hi;
        hi = (hi * 2).min(a.len()); // @grow
        // @hide
        t.at("grow", a)
            .marked(lo..hi)
            .var("lo", lo)
            .var("hi", hi)
            .emit(
                "visit",
                format!("Mở rộng phạm vi về bên phải, xét đoạn [{lo}, {hi})."),
            );
        // @show
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        // @hide
        t.at("cmp", a)
            .active([mid])
            .marked((lo..hi).filter(|&i| i != mid))
            .var("lo", lo)
            .var("mid", mid)
            .var("hi", hi)
            .var("target", target)
            .emit(
                "compare",
                format!(
                    "Tìm nhị phân trong [{lo}, {hi}). So sánh {} với {target}.",
                    a[mid]
                ),
            );
        // @show
        if a[mid] == target {
            // @cmp
            found = Some(mid);
            break;
        }
        if a[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    found // @finish
    // @end
}
