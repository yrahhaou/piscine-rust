pub fn first_subword(mut s: String) -> String {
    let mut res = String::new();
    res.push(s.chars().next().expect("REASON"));
    for c in s[1..].chars() {
        if c.is_ascii_uppercase() || c == '_' {
            break
        }
        res.push(c);
    }
    s = res;
    s
}