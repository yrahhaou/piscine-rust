pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }

    let ones = [
        "",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];

    let tens = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];

    fn spell_hundreds(n: u64, ones: &[&str], tens: &[&str]) -> String {
        let mut result = String::new();

        if n >= 100 {
            let hundreds = n / 100;
            result.push_str(ones[hundreds as usize]);
            result.push_str(" hundred");

            let remainder = n % 100;
            if remainder > 0 {
                result.push(' ');
                result.push_str(&spell_under_hundred(remainder, ones, tens));
            }
        } else {
            result.push_str(&spell_under_hundred(n, ones, tens));
        }

        result
    }

    fn spell_under_hundred(n: u64, ones: &[&str], tens: &[&str]) -> String {
        if n < 20 {
            ones[n as usize].to_string()
        } else {
            let tens_digit = n / 10;
            let ones_digit = n % 10;

            if ones_digit == 0 {
                tens[tens_digit as usize].to_string()
            } else {
                format!(
                    "{}-{}",
                    tens[tens_digit as usize], ones[ones_digit as usize]
                )
            }
        }
    }

    let mut result = String::new();

    if n >= 1_000_000 {
        let millions = n / 1_000_000;
        result.push_str(&spell_hundreds(millions, &ones, &tens));
        result.push_str(" million");

        let remainder = n % 1_000_000;
        if remainder > 0 {
            result.push(' ');
            result.push_str(&spell(remainder));
        }
    } else if n >= 1_000 {
        let thousands = n / 1_000;
        result.push_str(&spell_hundreds(thousands, &ones, &tens));
        result.push_str(" thousand");

        let remainder = n % 1_000;
        if remainder > 0 {
            result.push(' ');
            result.push_str(&spell_hundreds(remainder, &ones, &tens));
        }
    } else {
        result.push_str(&spell_hundreds(n, &ones, &tens));
    }

    result
}





#[test]
fn test_predefined() {
    assert_eq!(spell(0), String::from("zero"));
    assert_eq!(spell(1), String::from("one"));
    assert_eq!(spell(14), String::from("fourteen"));
    assert_eq!(spell(20), String::from("twenty"));
    assert_eq!(spell(22), String::from("twenty-two"));
    assert_eq!(spell(101), String::from("one hundred one"));
    assert_eq!(spell(120), String::from("one hundred twenty"));
    assert_eq!(spell(123), String::from("one hundred twenty-three"));
    assert_eq!(spell(1000), String::from("one thousand"));
    assert_eq!(spell(1055), String::from("one thousand fifty-five"));
    assert_eq!(
        spell(1234),
        String::from("one thousand two hundred thirty-four")
    );
    assert_eq!(
        spell(10123),
        String::from("ten thousand one hundred twenty-three")
    );
    assert_eq!(
        spell(910112),
        String::from("nine hundred ten thousand one hundred twelve")
    );
    assert_eq!(
        spell(651123),
        String::from("six hundred fifty-one thousand one hundred twenty-three")
    );

    assert_eq!(spell(810000), String::from("eight hundred ten thousand"));
    assert_eq!(spell(1000000), String::from("one million"));
}