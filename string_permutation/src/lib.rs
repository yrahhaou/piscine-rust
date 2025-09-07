pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len() != s2.len() {
        return false;
    }
    let mut hash1: HashMap<char, bool> = HashMap::new()
    for c in &s1.chars() {
        hash1.insert(c, true);
    }
    for c in &s2.chars() {
        if !hash1.get(c) {
            return false;
        }
    }
}