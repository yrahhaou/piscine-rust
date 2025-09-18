use std::boxed::Box;

pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut res: Vec<Box<u32>> = Vec::new();
    for item in s.split_whitespace() {
        if item.ends_with('k') {
            let num: f32 = item[0..item.len()-1].parse().unwrap();
            res.push(Box::new((num * 1000.0) as u32));
            continue;
        }
        let num: u32 = item[0..item.len()].parse().unwrap();
        res.push(Box::new(num));
    }
    res
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut res: Vec<u32> = Vec::new();
    for num in a {
        res.push(*num)
    }
    res
}

