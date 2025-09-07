use std::collections::HashMap;


pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut res: i32 = 0;
    for (_key, value) in &h {
        if value > &res {
            res = *value;
        }
    }
    res
}