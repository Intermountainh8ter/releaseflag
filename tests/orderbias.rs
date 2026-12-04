use releaseflag::orderbias::{bias_key, order_bias_sim};

#[test]
fn deterministic() {
    let a = order_bias_sim(50, 7, &[0.0, 0.1], 200, 0.55);
    let b = order_bias_sim(50, 7, &[0.0, 0.1], 200, 0.55);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(bias_key(0.1), "0.10");
}

#[test]
fn bias_inflates_one_order_not_both() {
    let r = order_bias_sim(300, 7, &[0.0, 0.1], 1000, 0.55);
    assert!(r.false_ship_rate_one_order_by_bias["0.10"] > 0.3);
    assert!(r.false_ship_rate_both_orders_by_bias["0.10"] < 0.05);
    assert!(r.false_ship_rate_one_order_by_bias["0.00"] < 0.05);
}
