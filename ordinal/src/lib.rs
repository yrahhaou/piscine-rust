pub fn num_to_ordinal(x: u32) -> String {
    let num = x % 100;
    if num > 9 && num <= 20 {
        return format!("{}th", x);
    }
    match num % 10 {
        1 => format!("{}st",x),
        2 => format!("{}nd",x),
        3 => format!("{}rd",x),
        _ => format!("{}th",x),
    }
}
