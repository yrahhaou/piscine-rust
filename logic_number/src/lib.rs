pub fn number_logic(num: u32) -> bool {
    let list: Vec<u32> = num.to_string()
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .collect();

    let ln = list.len();
    let res = list.iter().map(|n| n.pow(ln.try_into().unwrap())).sum();
    num == res
}