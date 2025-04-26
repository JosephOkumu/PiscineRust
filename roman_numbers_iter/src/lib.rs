#[derive(Debug, PartialEq, Clone)]
pub enum RomanDigit {
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Debug, PartialEq, Clone)]
pub struct RomanNumber {
    digits: Vec<RomanDigit>,
}

impl RomanNumber {
    pub fn from(n: u32) -> Self {
        let mut num = n;
        let mut digits = Vec::new();
        
        while num > 0 {
            match num {
                1000..=3999 => {
                    digits.push(RomanDigit::M);
                    num -= 1000;
                },
                900..=999 => {
                    digits.push(RomanDigit::C);
                    digits.push(RomanDigit::M);
                    num -= 900;
                },
                500..=899 => {
                    digits.push(RomanDigit::D);
                    num -= 500;
                },
                400..=499 => {
                    digits.push(RomanDigit::C);
                    digits.push(RomanDigit::D);
                    num -= 400;
                },
                100..=399 => {
                    digits.push(RomanDigit::C);
                    num -= 100;
                },
                90..=99 => {
                    digits.push(RomanDigit::X);
                    digits.push(RomanDigit::C);
                    num -= 90;
                },
                50..=89 => {
                    digits.push(RomanDigit::L);
                    num -= 50;
                },
                40..=49 => {
                    digits.push(RomanDigit::X);
                    digits.push(RomanDigit::L);
                    num -= 40;
                },
                10..=39 => {
                    digits.push(RomanDigit::X);
                    num -= 10;
                },
                9 => {
                    digits.push(RomanDigit::I);
                    digits.push(RomanDigit::X);
                    num -= 9;
                },
                5..=8 => {
                    digits.push(RomanDigit::V);
                    num -= 5;
                },
                4 => {
                    digits.push(RomanDigit::I);
                    digits.push(RomanDigit::V);
                    num -= 4;
                },
                1..=3 => {
                    digits.push(RomanDigit::I);
                    num -= 1;
                },
                _ => panic!("Invalid number"),
            }
        }
        
        RomanNumber { digits }
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;
    
    fn next(&mut self) -> Option<Self::Item> {
        // Convert current number to integer
        let current_value = self.to_u32();
        
        // If we've reached the maximum representable value, return None
        if current_value >= 3999 {
            return None;
        }
        
        // Create next number by adding I
        let next_value = current_value + 1;
        *self = RomanNumber::from(next_value);
        
        Some(self.clone())
    }
}

impl RomanNumber {
    fn to_u32(&self) -> u32 {
        let mut total = 0;
        let mut prev_value = 0;
        
        for digit in self.digits.iter().rev() {
            let value = match digit {
                RomanDigit::I => 1,
                RomanDigit::V => 5,
                RomanDigit::X => 10,
                RomanDigit::L => 50,
                RomanDigit::C => 100,
                RomanDigit::D => 500,
                RomanDigit::M => 1000,
            };
            
            if value < prev_value {
                total -= value;
            } else {
                total += value;
            }
            
            prev_value = value;
        }
        
        total
    }
}