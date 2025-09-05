pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    for item in names {
        let mut s = String::new();
        for name in item.split_whitespace() {
            s.push(name.chars().next().expect("REASON"));
            s.push_str(". ")
        }
        res.push(s.trim().to_string());
    }
    res
}