pub fn rotate(input: &str, key: i8) -> String {
    let res: String = input.chars().map(|c| {
        if key < 0 {
            if c.is_ascii_alphabetic() {
                let base: u8 = if c.is_ascii_uppercase() { 'Z' } else { 'z' } as u8;
                let ch: u8 =  base - (c as u8);
                let cc: u8 = base - (((ch as i8 - key) % 26) as u8);
                cc as char
            } else {
                c
            }
        } else {
            if c.is_ascii_alphabetic() {
                let base: u8 = if c.is_ascii_uppercase() { 'A' } else { 'a' } as u8;
                let ch: u8 = (c as u8) - base;
                let cc: u8 = ((ch as i8  + key) % 26) as u8 + base;
                cc as char
            } else {
                c
            }
        }
        
    }).collect();
    println!("{}",res);
    res
}

