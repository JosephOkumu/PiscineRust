#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        let mut swap_r = None;
        let mut swap_g = None;
        let mut swap_b = None;
        let mut swap_a = None;

        if self.r == first {
            swap_r = Some('r');
        } else if self.r == second {
            swap_r = Some('r');
        }

        if self.g == first {
            swap_g = Some('g');
        } else if self.g == second {
            swap_g = Some('g');
        }

        if self.b == first {
            swap_b = Some('b');
        } else if self.b == second {
            swap_b = Some('b');
        }

        if self.a == first {
            swap_a = Some('a');
        } else if self.a == second {
            swap_a = Some('a');
        }

        let mut fields = Vec::new();
        if let Some(f) = swap_r {
            fields.push(f);
        }
        if let Some(f) = swap_g {
            fields.push(f);
        }
        if let Some(f) = swap_b {
            fields.push(f);
        }
        if let Some(f) = swap_a {
            fields.push(f);
        }

        if fields.len() == 2 {
            let first_field = fields[0];
            let second_field = fields[1];
            match (first_field, second_field) {
                ('r', 'g') | ('g', 'r') => {
                    let temp = self.r;
                    self.r = self.g;
                    self.g = temp;
                }
                ('r', 'b') | ('b', 'r') => {
                    let temp = self.r;
                    self.r = self.b;
                    self.b = temp;
                }
                ('r', 'a') | ('a', 'r') => {
                    let temp = self.r;
                    self.r = self.a;
                    self.a = temp;
                }
                ('g', 'b') | ('b', 'g') => {
                    let temp = self.g;
                    self.g = self.b;
                    self.b = temp;
                }
                ('g', 'a') | ('a', 'g') => {
                    let temp = self.g;
                    self.g = self.a;
                    self.a = temp;
                }
                ('b', 'a') | ('a', 'b') => {
                    let temp = self.b;
                    self.b = self.a;
                    self.a = temp;
                }
                _ => {}
            }
        }

        self
    }
}