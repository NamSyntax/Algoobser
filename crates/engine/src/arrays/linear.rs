use super::{Request, Steps};

pub(super) fn run(req: &Request, t: &mut Steps<'_>) -> Option<usize> {
    // @code
    let a = &req.input; // @start
    let target = req.target;
    let mut found = None;
    for (i, &value) in a.iter().enumerate() {
        // @hide
        t.at("cmp", a)
            .active([i])
            .var("i", i)
            .var("value", value)
            .var("target", target)
            .emit("compare", format!("So sánh a[{i}] = {value} với {target}."));
        // @show
        if value == target {
            // @cmp
            found = Some(i);
            break;
        }
    }
    found // @finish
    // @end
}
