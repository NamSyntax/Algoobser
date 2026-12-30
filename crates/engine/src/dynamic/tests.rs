use super::*;
use crate::record;

fn request(id: &str, input: &[i32], target: i32) -> Request {
    Request {
        id: id.into(),
        input: input.to_vec(),
        target,
        bug: false,
    }
}

fn solve(id: &str, input: &[i32], target: i32) -> i32 {
    let frames = record(&request(id, input, target)).unwrap();
    let last = frames.last().unwrap();
    assert_eq!(last.kind, "finish");
    last.values[last.done[0]]
}

#[test]
fn samples_reveal_valid_cells_in_order() {
    let expected = [21, 4, 11, 2, 3, 2, 6];
    let lessons = catalog();
    assert_eq!(lessons.len(), expected.len());
    for (lesson, answer) in lessons.iter().zip(expected) {
        let req = request(lesson.id, &lesson.input, lesson.target.unwrap_or_default());
        let frames = record(&req).unwrap();
        assert_eq!(frames[0].kind, "start");
        let mut prev: Option<&[i32]> = None;
        for frame in &frames {
            let rows = frame.extra["rows"].as_array().unwrap().len();
            let cols = frame.extra["cols"].as_array().unwrap().len();
            assert_eq!(frame.values.len(), rows * cols);
            for &idx in frame.active.iter().chain(&frame.done) {
                assert_ne!(frame.values[idx], i32::MIN);
            }
            for &idx in &frame.marked {
                assert_ne!(prev.as_ref().unwrap()[idx], i32::MIN);
            }
            prev = Some(frame.values.as_slice());
        }
        let last = frames.last().unwrap();
        assert_eq!(last.values[last.done[0]], answer, "{}", lesson.id);
        assert!(!last.values.contains(&i32::MIN));
    }
}

#[test]
fn boundary_cases() {
    assert_eq!(solve("fibonacci", &[0], 0), 0);
    assert_eq!(solve("fibonacci", &[24], 0), 46368);
    assert_eq!(solve("coin-change", &[2, 5], 0), 0);
    assert_eq!(solve("coin-change", &[4, 6], 7), i32::MAX);
    assert_eq!(solve("coin-change", &[2, 2, 4], 6), 2);
    assert_eq!(solve("knapsack", &[3, 4], 0), 0);
    assert_eq!(solve("knapsack", &[3, 4], 10), 4);
    assert_eq!(solve("knapsack", &[3, 4, 3, 4], 6), 8);
    assert_eq!(solve("lcs", &[4, 4, 4, 4], 2), 2);
    assert_eq!(solve("lcs", &[1, 2, 3, 4], 2), 0);
    assert_eq!(solve("edit-distance", &[1, 2, 1, 2], 2), 0);
    assert_eq!(solve("edit-distance", &[1, 2, 3, 3], 3), 2);
    assert_eq!(solve("edit-distance", &[1, 2, 3, 3], 1), 3);
}

#[test]
fn reject_malformed_inputs() {
    for req in [
        request("knapsack", &[1, 2, 3], 1),
        request("coin-change", &[0], 3),
        request("fibonacci", &[-1], 0),
        request("lcs", &[1, 2, 3], 3),
        request("edit-distance", &[1, 2, 3], 0),
        request("lis", &[], 0),
        request("kadane", &[], 0),
    ] {
        assert!(record(&req).is_err(), "{req:?}");
    }
}

#[test]
fn lis_and_kadane_agree_with_brute_force() {
    for n in 1..=5 {
        for mut code in 0..3usize.pow(n) {
            let a: Vec<i32> = (0..n)
                .map(|_| {
                    let value = (code % 3) as i32 - 1;
                    code /= 3;
                    value
                })
                .collect();
            let best_sum = (1..=a.len())
                .flat_map(|size| a.windows(size))
                .map(|block| block.iter().sum::<i32>())
                .max()
                .unwrap();
            assert_eq!(solve("kadane", &a, 0), best_sum, "{a:?}");
            let mut longest = 0;
            for mask in 1..1 << n {
                let seq: Vec<_> = a
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &x)| (mask & (1 << k) != 0).then_some(x))
                    .collect();
                if seq.windows(2).all(|w| w[0] < w[1]) {
                    longest = longest.max(seq.len() as i32);
                }
            }
            assert_eq!(solve("lis", &a, 0), longest, "{a:?}");
        }
    }
}
