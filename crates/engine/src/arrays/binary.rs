use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Option<usize> {
    // @code
    let a = &req.input; // @start
    let target = req.target;
    let (mut lo, mut hi) = (0, a.len());
    let mut found = None;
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
                    "Đoạn [{lo}, {hi}) có điểm giữa tại {mid}. So sánh {} với {target}.",
                    a[mid]
                ),
            );
        // @show
        if a[mid] == target {
            // @cmp
            found = Some(mid);
            break;
        }
        let width = hi - lo;
        if a[mid] < target {
            lo = if req.bug { mid } else { mid + 1 }; // @right
            // @hide
            t.at("right", a)
                .marked(lo..hi)
                .var("lo", lo)
                .var("hi", hi)
                .var("target", target)
                .emit(
                    "visit",
                    format!("{} < {target}. Cập nhật cận trái thành {lo}.", a[mid]),
                );
            // @show
        } else {
            hi = mid; // @left
            // @hide
            t.at("left", a)
                .marked(lo..hi)
                .var("lo", lo)
                .var("hi", hi)
                .var("target", target)
                .emit(
                    "visit",
                    format!("{} > {target}. Loại các chỉ số từ {hi} trở đi.", a[mid]),
                );
            // @show
        }
        if hi - lo == width {
            // @check
            // @hide
            t.failed = true;
            t.at("check",a).active([mid])
                .var("lo",lo).var("mid",mid).var("hi",hi).var("width",width)
                .emit("error",format!("Khoảng [{lo}, {hi}) không thu hẹp. Đặt lo = mid + 1 để bỏ vị trí {mid} đã xét."));
            // @show
            break;
        }
    }
    found // @finish
    // @end
}
