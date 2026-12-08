pub struct Numbers {
    /// First number
    num1: i64,
    /// Second number
    num2: i64,
}

impl Numbers {
    pub fn new(a: i64, b: i64) -> Self {
        Self { num1: a, num2: b }
    }

    pub fn add(&self) -> i64 {
        self.num1 + self.num2
    }

    pub fn sub(&self) -> i64 {
        self.num1 - self.num2
    }
}
