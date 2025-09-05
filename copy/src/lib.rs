pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let num: f64 = c as f64;
    (c, num.exp(),  num.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let res: String = a.split_whitespace()
        .map(|x| {
            let num = x.parse::<f64>().expect("Failed to parse float");
            format!("{} ", num.exp())
        })
        .collect();
    (a, res.trim().to_string())
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let res: Vec<f64> = b
        .iter()
        .map(|&x| (x.abs() as f64).ln())
        .collect();
    (b, res)
}