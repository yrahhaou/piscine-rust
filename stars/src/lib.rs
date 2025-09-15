pub fn stars(n: u32) -> String {
    let mut res: usize = 1;
    for i in 0..n {
        res = res * 2;
    }
    "*".repeat(res)
}
