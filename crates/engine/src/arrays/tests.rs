use super::*;

// Enumerate small arrays with negative values, equal keys and every ordering.
fn ternary_cases() -> impl Iterator<Item = Vec<i32>> {
    (1..=7).flat_map(|len| {
        (0..3usize.pow(len)).map(move |mut id| {
            (0..len)
                .map(|_| {
                    let value = (id % 3) as i32 - 1;
                    id /= 3;
                    value
                })
                .collect()
        })
    })
}

fn exercise(lesson: &Lesson, input: Vec<i32>, target: i32, bug: bool) -> Vec<Frame> {
    let mut recorder = Recorder::new(lesson.source).unwrap();
    let req = Request {
        id: lesson.id.to_owned(),
        input,
        target,
        bug,
    };
    run(&req, &mut recorder).unwrap();
    let recording = recorder.finish().unwrap();
    assert_eq!(recording.frames[0].values, req.input);
    assert_eq!(recording.frames[0].kind, "start");
    for f in &recording.frames {
        assert!(
            !recording.code[f.line - 1].trim().is_empty(),
            "{} line {}",
            lesson.id,
            f.line
        );
        assert!(
            f.active
                .iter()
                .chain(&f.done)
                .chain(&f.marked)
                .all(|&i| i < req.input.len())
        );
        if lesson.category == "sort" {
            let ids = f.extra["ids"].as_array().unwrap();
            let mut seen = [false; 32];
            assert_eq!(ids.len(), req.input.len());
            for (i, id) in ids.iter().enumerate() {
                let id = id.as_u64().unwrap() as usize;
                assert!(!seen[id]);
                seen[id] = true;
                assert_eq!(f.values[i], req.input[id]);
            }
        } else {
            assert_eq!(f.values, req.input);
        }
    }
    recording.frames
}

#[test]
fn sorts_preserve_keys_and_identity() {
    for lesson in catalog().into_iter().filter(|l| l.category == "sort") {
        let descending: Vec<i32> = (0..32).rev().collect();
        let extremes: Vec<i32> = (0..32)
            .map(|i| if i % 2 == 0 { lesson.min } else { lesson.max })
            .collect();
        for mut values in ternary_cases().chain([descending, extremes]) {
            if lesson.min == 0 && values.contains(&-1) {
                values.iter_mut().for_each(|v| *v += 1);
            }
            let frames = exercise(&lesson, values.clone(), 0, false);
            let output = frames.last().unwrap();
            values.sort_unstable();
            assert_eq!(output.values, values, "{}", lesson.id);
            assert_eq!(output.kind, "finish");
        }
    }
}

#[test]
fn search_reports_index_or_absence() {
    for lesson in catalog().into_iter().filter(|l| l.category == "search") {
        let cases = [
            vec![-99, -2, 0, 4, 5, 99],
            vec![42; 32],
            vec![2, 2, 5, 5, 5, 5, 5, 5, 9],
            vec![-42, 84],
            (0..32).collect(),
            lesson.input.clone(),
        ];
        for a in cases {
            for target in -99..=99 {
                let frames = exercise(&lesson, a.clone(), target, false);
                let last = frames.last().unwrap();
                assert_eq!(last.kind, "finish");
                assert_eq!(last.done.len(), usize::from(a.contains(&target)));
                for &i in &last.done {
                    assert_eq!(a[i], target);
                }
                if lesson.id == "linear-search" {
                    assert_eq!(
                        last.done.first().copied(),
                        a.iter().position(|&k| k == target)
                    );
                }
            }
        }
    }
}

#[test]
fn quick_sort_catches_the_skipped_index() {
    let lesson = catalog()
        .into_iter()
        .find(|l| l.id == "quick-sort")
        .unwrap();
    let mut violations = 0;
    for values in ternary_cases().filter(|v| v.len() > 1) {
        let frames = exercise(&lesson, values.clone(), 0, true);
        let first_check = frames
            .iter()
            .find(|frame| matches!(frame.kind, "check" | "error"))
            .unwrap();
        let n = values.len();
        assert_eq!(first_check.kind == "error", values[n - 2] < values[n - 1]);
        violations += usize::from(first_check.kind == "error");
    }
    assert_eq!(violations, 1092);
    let broken = exercise(&lesson, vec![7, 2, 5, 3, 4], 0, true);
    let failure = broken.last().unwrap();
    assert_eq!(failure.values, [2, 4, 5, 3, 7]);
    assert_eq!(failure.active, [3]);
    assert_eq!(failure.marked, [1]);
}

#[test]
fn binary_guard_stops_a_stalled_loop() {
    let lesson = catalog()
        .into_iter()
        .find(|l| l.id == "binary-search")
        .unwrap();
    let fail = exercise(&lesson, vec![1, 2], 3, true);
    assert_eq!(fail.last().unwrap().kind, "error");
    assert!(fail.len() < 12);
    let success = exercise(&lesson, vec![1, 2], 1, true);
    assert_eq!(success.last().unwrap().done, [0]);
}

#[test]
fn equal_keys_can_switch_places_in_quick_sort() {
    for (id, expected) in [("quick-sort", [1, 2, 0]), ("bubble-sort", [1, 0, 2])] {
        let lesson = catalog().into_iter().find(|l| l.id == id).unwrap();
        let frames = exercise(&lesson, vec![2, 1, 2], 0, false);
        assert_eq!(frames.last().unwrap().extra["ids"], json!(expected));
    }
}

#[test]
fn reject_unsorted_search_except_linear() {
    for lesson in catalog().into_iter().filter(|l| l.category == "search") {
        let req = Request {
            id: lesson.id.to_string(),
            input: vec![32, 1],
            target: 32,
            bug: false,
        };
        assert_eq!(crate::record(&req).is_ok(), lesson.id == "linear-search");
    }
}
