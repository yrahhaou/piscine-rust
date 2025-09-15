pub fn is_pangram(s: &str) -> bool {
    let mut text = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            let ch = c.to_string().to_uppercase();
            if !text.contains(&ch) {
                text.push_str(&ch);
            }
        }
    }
    if text.len() == 26 {
        return true;
    }
    false
}

