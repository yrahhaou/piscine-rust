pub struct RomanNumber(pub Vec<RomanDigit>);

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum RomanDigit {
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

use RomanDigit::*;

impl RomanNumber {
    pub fn from(num: u32) -> Self {
        // This would be the implementation from the previous exercise
        // For simplicity, I'll implement a basic version
        let mut result = Vec::new();
        let mut n = num;
        
        while n >= 1000 {
            result.push(M);
            n -= 1000;
        }
        
        if n >= 900 {
            result.push(C);
            result.push(M);
            n -= 900;
        }
        
        if n >= 500 {
            result.push(D);
            n -= 500;
        }
        
        if n >= 400 {
            result.push(C);
            result.push(D);
            n -= 400;
        }
        
        while n >= 100 {
            result.push(C);
            n -= 100;
        }
        
        if n >= 90 {
            result.push(X);
            result.push(C);
            n -= 90;
        }
        
        if n >= 50 {
            result.push(L);
            n -= 50;
        }
        
        if n >= 40 {
            result.push(X);
            result.push(L);
            n -= 40;
        }
        
        while n >= 10 {
            result.push(X);
            n -= 10;
        }
        
        if n >= 9 {
            result.push(I);
            result.push(X);
            n -= 9;
        }
        
        if n >= 5 {
            result.push(V);
            n -= 5;
        }
        
        if n >= 4 {
            result.push(I);
            result.push(V);
            n -= 4;
        }
        
        while n >= 1 {
            result.push(I);
            n -= 1;
        }
        
        RomanNumber(result)
    }
    
    fn to_u32(&self) -> u32 {
        let mut result = 0;
        let digits = &self.0;
        let mut i = 0;
        
        while i < digits.len() {
            match digits[i] {
                M => result += 1000,
                D => result += 500,
                C => {
                    if i + 1 < digits.len() {
                        match digits[i + 1] {
                            M => { result += 900; i += 1; }
                            D => { result += 400; i += 1; }
                            _ => result += 100,
                        }
                    } else {
                        result += 100;
                    }
                }
                L => result += 50,
                X => {
                    if i + 1 < digits.len() {
                        match digits[i + 1] {
                            C => { result += 90; i += 1; }
                            L => { result += 40; i += 1; }
                            _ => result += 10,
                        }
                    } else {
                        result += 10;
                    }
                }
                V => result += 5,
                I => {
                    if i + 1 < digits.len() {
                        match digits[i + 1] {
                            X => { result += 9; i += 1; }
                            V => { result += 4; i += 1; }
                            _ => result += 1,
                        }
                    } else {
                        result += 1;
                    }
                }
            }
            i += 1;
        }
        
        result
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;
    
    fn next(&mut self) -> Option<Self::Item> {
        // Convert current Roman number to integer, add 1, then convert back
        let current_value = self.to_u32();
        let next_value = current_value + 1;
        *self = RomanNumber::from(next_value);
        Some(self.clone())
    }
}

impl Clone for RomanNumber {
    fn clone(&self) -> Self {
        RomanNumber(self.0.clone())
    }
}

impl std::fmt::Debug for RomanNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RomanNumber({:?})", self.0)
    }
}