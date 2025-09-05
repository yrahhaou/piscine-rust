pub fn arrange_phrase(phrase: &str) -> String {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    let mut arr = vec![String::new(); words.len()];
    let mut index: usize = 0;
    for w in words {
        let mut word = String::new();
        for c in w.chars() {
            if c.is_ascii_digit() {
                index = c.to_digit(10).unwrap() as usize;
                continue;
            }
            word.push(c);
        }
        arr[index - 1] = word.clone(); 
    }
    arr.join(" ")
}