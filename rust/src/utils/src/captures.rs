use std::str::FromStr;

#[derive(Debug)]
pub struct Captures<'a> {
    captures: regex::Captures<'a>,
    idx: usize,
}

impl<'a> Captures<'a> {
    pub fn new(captures: regex::Captures<'a>) -> Self {
        Self { captures, idx: 1 }
    }

    pub fn full(&mut self) -> &str {
        self.captures.get(0).expect("No capture").as_str()
    }

    fn next_capture(&mut self) -> &str {
        let capture = self.captures.get(self.idx).expect("No capture").as_str();
        self.idx += 1;
        capture
    }

    fn try_next<T>(&mut self) -> Option<T>
    where
        T: FromStr,
    {
        let next_capture = self.next_capture();
        next_capture.parse::<T>().ok()
    }

    fn next<T>(&mut self) -> T
    where
        T: FromStr,
    {
        self.try_next().expect("No match")
    }

    pub fn next_string(&mut self) -> String {
        self.next::<String>()
    }

    pub fn next_u8(&mut self) -> u8 {
        self.next::<u8>()
    }

    pub fn next_u32(&mut self) -> u32 {
        self.next::<u32>()
    }

    pub fn next_i32(&mut self) -> i32 {
        self.next::<i32>()
    }
}
