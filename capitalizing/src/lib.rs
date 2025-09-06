pub fn capitalize_first(input: &str) -> String {
    let mut res = String::new();
    let mut is_first: bool = true;
    for i in input.chars() {
        if is_first {
            res.push_str(&i.to_string().to_uppercase());
        } else {
            res.push_str(&i.to_string());
        }
        is_first = false;
    }
    res
}

pub fn title_case(input: &str) -> String {
    let mut res = String::new();
    let mut is_first = true;
    for ch in input.chars() {
        if is_first && ch != ' ' && ch != '\t' {
            res.push_str(&ch.to_string().to_uppercase());
            is_first = false;
            continue;
        }
        if ch == ' ' || ch == '\t' {
            is_first = true;
        }
        res.push(ch)
    }
    res
}

pub fn change_case(input: &str) -> String {
    let mut res = String::new();
    for ch in input.chars() {
        if ch.is_uppercase() {
            res.push_str(&ch.to_string().to_lowercase());
        } else {
            res.push_str(&ch.to_string().to_uppercase());
        }
    }
    res
}
