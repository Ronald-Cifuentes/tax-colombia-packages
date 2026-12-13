use dian_wasm::parties::check_digit;

#[test]
fn check_digits_follow_the_dian_weights() {
    assert_eq!(check_digit("900123456"), Some(8));
    assert_eq!(check_digit("90012345a"), None);
}
