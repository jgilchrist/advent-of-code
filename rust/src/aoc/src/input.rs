use regex::Regex;
use std::str::FromStr;
use utils::geometry::d2::grid::Grid;
use utils::inputs::Captures;

pub struct Input {
    raw: String,
}

impl Input {
    pub fn new(s: String) -> Self {
        Self {
            raw: s.trim().to_string(),
        }
    }

    pub fn raw(self) -> String {
        self.raw.clone()
    }

    pub fn separated_by<T>(self, separator: &str) -> Vec<T>
    where
        T: FromStr,
        <T as FromStr>::Err: std::fmt::Debug,
    {
        self.raw
            .split(separator)
            .map(|i| i.parse::<T>().unwrap())
            .collect()
    }

    pub fn comma_separated<T>(self) -> Vec<T>
    where
        T: FromStr,
        <T as FromStr>::Err: std::fmt::Debug,
    {
        self.separated_by::<T>(",")
    }

    pub fn split_once(self, delimiter: &str) -> (Input, Input) {
        let (left, right) = self.raw.split_once(delimiter).unwrap();
        (Self::new(left.to_string()), Self::new(right.to_string()))
    }

    pub fn lines(self) -> InputLines<String> {
        InputLines {
            lines: self.raw.lines().map(|l| l.to_owned()).collect::<Vec<_>>(),
        }
    }

    pub fn grid<T>(self) -> Grid<T>
    where
        T: From<char>,
    {
        let lines = self.raw.lines().collect::<Vec<_>>();
        let x_size = lines[0].len();
        let y_size = lines.len();

        Grid::new(
            x_size,
            y_size,
            self.raw
                .lines()
                .collect::<String>()
                .chars()
                .map(|c| c.into())
                .collect(),
        )
    }

    pub fn chars(&self) -> Vec<char> {
        self.raw.chars().collect()
    }

    pub fn with_chars<T>(&self, f: impl Fn(char) -> T) -> Vec<T> {
        self.chars().into_iter().map(f).collect()
    }
}

pub struct InputLines<T> {
    lines: Vec<T>,
}

impl<T> InputLines<T> {
    pub fn raw(self) -> Vec<T> {
        self.lines
    }
}

impl InputLines<String> {
    pub fn map<T>(self, f: impl Fn(Input) -> T) -> Vec<T> {
        self.lines.into_iter().map(|l| f(Input::new(l))).collect()
    }

    pub fn n_numbers<const N: usize>(self) -> Vec<[i32; N]> {
        let numbers_regex = Regex::new(r"-?\d+").unwrap();

        self.lines
            .iter()
            .map(|s| {
                numbers_regex
                    .find_iter(s)
                    .map(|i| i.as_str().parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("Incorrect number of numbers")
            })
            .collect::<Vec<_>>()
    }

    pub fn with_n_numbers<const N: usize, T>(self, f: impl Fn([i32; N]) -> T) -> Vec<T> {
        self.n_numbers::<N>().into_iter().map(f).collect()
    }

    pub fn positive_numbers(self) -> Vec<Vec<u32>> {
        let positive_numbers_regex = Regex::new(r"\d+").unwrap();

        self.lines
            .iter()
            .map(|s| {
                positive_numbers_regex
                    .find_iter(&s)
                    .map(|i| i.as_str().parse::<u32>().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("Incorrect number of numbers")
            })
            .collect::<Vec<_>>()
    }

    pub fn n_positive_numbers<const N: usize>(self) -> Vec<[u32; N]> {
        let positive_numbers_regex = Regex::new(r"\d+").unwrap();

        self.lines
            .iter()
            .map(|s| {
                positive_numbers_regex
                    .find_iter(&s)
                    .map(|i| i.as_str().parse::<u32>().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("Incorrect number of numbers")
            })
            .collect::<Vec<_>>()
    }

    pub fn with_n_positive_numbers<const N: usize, T>(self, f: impl Fn([u32; N]) -> T) -> Vec<T> {
        self.n_positive_numbers::<N>().into_iter().map(f).collect()
    }

    pub fn with_regex<T>(
        self,
        regex: &'static str,
        transform_fn: fn(&mut Captures) -> T,
    ) -> Vec<T> {
        let compiled_regex = Regex::new(regex).unwrap();

        self.lines
            .into_iter()
            .map(|l| {
                if let Some(captures) = compiled_regex.captures(&l) {
                    return transform_fn(&mut Captures::new(captures));
                }

                panic!("Did not match any regexes: \"{l}\"");
            })
            .collect()
    }

    pub fn with_regexes<T, const N: usize>(
        self,
        regexes: [(&'static str, fn(&mut Captures) -> T); N],
    ) -> Vec<T> {
        let compiled_regexes = regexes
            .into_iter()
            .map(|(re, x)| ("^".to_owned() + re + "$", x))
            .map(|(re, x)| (Regex::new(&re).unwrap(), x))
            .collect::<Vec<_>>();

        self.lines
            .into_iter()
            .map(|l| {
                let regexes: &[(Regex, fn(&mut Captures) -> T)] = &compiled_regexes;
                for (regex, transform_fn) in regexes {
                    if let Some(captures) = regex.captures(&l) {
                        return transform_fn(&mut Captures::new(captures));
                    }
                }

                panic!("Did not match any regexes: \"{l}\"");
            })
            .collect()
    }
}
