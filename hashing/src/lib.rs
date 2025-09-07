use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let mut sum: i32= 0;
    for item in list {
        sum += item;
    }
    let res: f64 = sum as f64;
    res / list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut lst = list.to_owned();
    lst.sort();
    if lst.len() % 2 == 0 {
        return (lst[lst.len()/2] + lst[lst.len()/2-1]) / 2;
    }
    lst[lst.len()/2]
}

pub fn mode(list: &[i32]) -> i32 {
    let mut m: HashMap<i32,i32> = HashMap::new();
    for i in list {
        *m.entry(*i).or_insert(0) += 1;
    }
    let mut res: i32 = 0;
    let mut max: i32 = 0;
    for (key, val) in &m {
        if *val > max {
            res = *key;
            max = *val;
        }
    }
    res
}