pub fn factorial(num: u64) -> u64 {
    let mut res: u64 = 1;
    if num == 0 || num == 1 {
        return res;
    }
    for i in 1..=num {
        res = res * i;
    }
    res
}