use releaseflag::judgecorrect::judge_correct_sim;

#[test]
fn deterministic() {
    let a = judge_correct_sim(50, 7, 300, 0.06, 0.9, 0.1, 1.645, 500, &[100]);
    let b = judge_correct_sim(50, 7, 300, 0.06, 0.9, 0.1, 1.645, 500, &[100]);
    assert_eq!(a, b);
}

#[test]
fn perfect_judge_raw_gate_is_near_nominal() {
    let r = judge_correct_sim(1000, 7, 300, 0.06, 1.0, 0.0, 1.645, 500, &[]);
    assert!(r.raw_gate_type1_error < 0.12);
}

#[test]
fn imperfect_judge_inflates_raw_gate() {
    let r = judge_correct_sim(300, 7, 300, 0.06, 0.9, 0.1, 1.645, 500, &[]);
    assert!(r.raw_gate_type1_error > 0.5);
}
