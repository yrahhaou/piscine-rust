pub fn get_diamond(c: char) -> Vec<String> {
    let j = c as u8 - 65;
    if j == 0 {
        return vec![String::from("A")];
    }
    let mut a: Vec<String> = vec![String::new(); (2*j+1) as usize];
    for i in 0..2*j+1 {
        let mut s = String::new();
        for ii in 0..2*j+1 {
            let mut dd = 0 ;
            if i <= j {
                dd =  i ;
            } else {
                dd = 2*j - i ;
            }
            // println!("{ii}  +++++ {j} +++ {dd}");
            if ii == j + dd || ii == j - dd {
                s.push((65 + dd) as char);
            } else {
                s.push(' ');
            }
        }
        a[i as usize] = s;
    }
    a
}

pub fn abs(a: i8) -> i8 {
    if a >= 0 {
        return a;
    }
    -1 * a
}
#[test]
fn test_a() {
    assert_eq!(get_diamond('A'), vec!["A"]);
}

#[test]
fn test_b() {
    assert_eq!(get_diamond('B'), vec![" A ", "B B", " A "]);
}

#[test]
fn test_c() {
    assert_eq!(
        get_diamond('C'),
        vec!["  A  ", " B B ", "C   C", " B B ", "  A  "]
    );
}

#[test]
fn test_d() {
    assert_eq!(
        get_diamond('D'),
        vec!["   A   ", "  B B  ", " C   C ", "D     D", " C   C ", "  B B  ", "   A   ",]
    );
}

#[test]
fn test_z() {
    assert_eq!(
        get_diamond('Z'),
        vec![
            "                         A                         ",
            "                        B B                        ",
            "                       C   C                       ",
            "                      D     D                      ",
            "                     E       E                     ",
            "                    F         F                    ",
            "                   G           G                   ",
            "                  H             H                  ",
            "                 I               I                 ",
            "                J                 J                ",
            "               K                   K               ",
            "              L                     L              ",
            "             M                       M             ",
            "            N                         N            ",
            "           O                           O           ",
            "          P                             P          ",
            "         Q                               Q         ",
            "        R                                 R        ",
            "       S                                   S       ",
            "      T                                     T      ",
            "     U                                       U     ",
            "    V                                         V    ",
            "   W                                           W   ",
            "  X                                             X  ",
            " Y                                               Y ",
            "Z                                                 Z",
            " Y                                               Y ",
            "  X                                             X  ",
            "   W                                           W   ",
            "    V                                         V    ",
            "     U                                       U     ",
            "      T                                     T      ",
            "       S                                   S       ",
            "        R                                 R        ",
            "         Q                               Q         ",
            "          P                             P          ",
            "           O                           O           ",
            "            N                         N            ",
            "             M                       M             ",
            "              L                     L              ",
            "               K                   K               ",
            "                J                 J                ",
            "                 I               I                 ",
            "                  H             H                  ",
            "                   G           G                   ",
            "                    F         F                    ",
            "                     E       E                     ",
            "                      D     D                      ",
            "                       C   C                       ",
            "                        B B                        ",
            "                         A                         ",
        ]
    );
}