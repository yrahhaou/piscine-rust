pub fn search(array: &[i32], key: i32) -> Option<usize> {
    let mut res: Option<usize> = None;
    for (i,v) in array.iter().enumerate() {
        if *v == key {
            res = Some(i);
        }
    }
    res
}

