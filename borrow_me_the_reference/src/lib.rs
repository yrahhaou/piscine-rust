pub fn delete_and_backspace(s: &mut String) {
    let mut res = String::new();
    let mut next = 0;
    for c in s.chars() {
        if c == '+' {
            next += 1;
            continue;
        }
        if next > 0 {
            next -= 1;
            continue;
        }
        if c == '-' {
            let _ = res.pop();
            continue;
        } 
        res.push(c);
    }
    *s = res;
}

pub fn do_operations(v: &mut [String]) {
    for item in v.iter_mut() {
        if let Some(idx) =  item.find('+') {
            let num1: i32 = item[..idx].parse().unwrap();
            let num2: i32 = item[idx+1..].parse().unwrap();
            *item = (num1 + num2).to_string();
        } else if let Some(idx) =  item.find('-') {
            let num1: i32 = item[..idx].parse().unwrap();
            let num2: i32 = item[idx+1..].parse().unwrap();
            *item = (num1 - num2).to_string();
        }
    }
}