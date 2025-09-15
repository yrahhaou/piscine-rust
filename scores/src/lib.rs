pub fn score(s: &str) -> u64 {
    let mut res: u64 = 0;
    for c in s.chars() {
        let ch = c.to_string().to_uppercase();
        if "AEIOULNRST".contains(&ch){
            res += 1;
        } else if "DG".contains(&ch) {
            res += 2;
        } else if "BCMP".contains(&ch) {
            res += 3;
        } else if "FHVWY".contains(&ch) {
            res += 4;
        } else if "K".contains(&ch) {
            res += 5;
        } else if "JX".contains(&ch) {
            res += 8;
        } else if "QZ".contains(&ch) {
            res += 10;
        }
    }
    res
}
