use regex::Regex;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{LazyLock, RwLock};
use utils::captures::Captures;
use utils::geometry::d2::grid::Grid;

static COMPILED_REGEXES: LazyLock<RwLock<HashMap<String, Regex>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

pub fn compiled_regex(pattern: &str) -> Regex {
    if let Some(regex) = COMPILED_REGEXES
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(pattern)
    {
        return regex.clone();
    }

    let compiled =
        Regex::new(pattern).unwrap_or_else(|e| panic!("Invalid regex \"{pattern}\": {e}"));

    COMPILED_REGEXES
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .entry(pattern.to_owned())
        .or_insert(compiled)
        .clone()
}

pub trait Regexlike {
    fn to_regex(self) -> Regex;
}

impl Regexlike for Regex {
    fn to_regex(self) -> Regex {
        self
    }
}

impl Regexlike for &'static str {
    fn to_regex(self) -> Regex {
        compiled_regex(self)
    }
}

impl Regexlike for String {
    fn to_regex(self) -> Regex {
        compiled_regex(&self)
    }
}

#[derive(Clone, Debug)]
pub struct Input {
    raw: String,
}

impl Input {
    pub fn new(s: &str) -> Self {
        Self { raw: s.to_string() }
    }

    pub fn raw(&self) -> String {
        self.raw.clone()
    }

    pub fn parse<T>(&self) -> T
    where
        T: FromStr,
        <T as FromStr>::Err: std::fmt::Debug,
    {
        self.raw().parse::<T>().unwrap()
    }

    pub fn separated_by(&self, separator: &str) -> Inputs {
        Inputs {
            s: self.raw.split(separator).map(|i| Self::new(i)).collect(),
        }
    }

    pub fn comma_separated(&self) -> Inputs {
        self.separated_by(",")
    }

    pub fn split(&self, delimiter: &str) -> Inputs {
        Inputs {
            s: self.raw.split(delimiter).map(|i| Self::new(i)).collect(),
        }
    }

    pub fn split_once(&self, delimiter: &str) -> (Self, Self) {
        let (left, right) = self.raw.split_once(delimiter).unwrap();
        (Self::new(left), Self::new(right))
    }

    pub fn n_lines<const N: usize>(&self) -> [Self; N] {
        self.lines()
            .s
            .try_into()
            .expect("Incorrect number of lines")
    }

    pub fn lines(&self) -> Inputs {
        Inputs {
            s: self.raw.lines().map(|l| Self::new(l)).collect::<Vec<_>>(),
        }
    }

    pub fn grid<T>(&self) -> Grid<T>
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

    pub fn numbers(&self) -> Vec<i32> {
        let numbers_regex = compiled_regex(r"-?\d+");

        numbers_regex
            .find_iter(&self.raw)
            .map(|i| i.as_str().parse::<i32>().unwrap())
            .collect::<Vec<_>>()
    }

    pub fn n_numbers<const N: usize>(&self) -> [i32; N] {
        self.numbers()
            .try_into()
            .expect("Incorrect number of numbers")
    }

    pub fn with_n_numbers<const N: usize, T>(&self, f: impl Fn([i32; N]) -> T) -> T {
        f(self.n_numbers::<N>())
    }

    pub fn positive_numbers(&self) -> Vec<u32> {
        let positive_numbers_regex = compiled_regex(r"\d+");

        positive_numbers_regex
            .find_iter(&self.raw)
            .map(|i| i.as_str().parse::<u32>().unwrap())
            .collect::<Vec<_>>()
    }

    pub fn n_positive_numbers<const N: usize>(&self) -> [u32; N] {
        self.positive_numbers()
            .try_into()
            .expect("Incorrect number of numbers")
    }

    pub fn with_n_positive_numbers<const N: usize, T>(&self, f: impl FnOnce([u32; N]) -> T) -> T {
        f(self.n_positive_numbers::<N>())
    }

    pub fn with_match<T>(&self, regex: impl Regexlike, transform_fn: fn(&mut Captures) -> T) -> T {
        let regex = regex.to_regex();

        if let Some(captures) = regex.captures(&self.raw) {
            return transform_fn(&mut Captures::new(captures));
        }

        panic!("Did not match any regexes: \"{}\"", self.raw);
    }

    pub fn with_possible_match<T>(
        &self,
        regex: impl Regexlike,
        transform_fn: fn(&mut Captures) -> T,
    ) -> Option<T> {
        let regex = regex.to_regex();

        if let Some(captures) = regex.captures(&self.raw) {
            return Some(transform_fn(&mut Captures::new(captures)));
        }

        None
    }

    pub fn with_matches<T>(
        &self,
        regex: impl Regexlike,
        transform_fn: fn(&mut Captures) -> T,
    ) -> Vec<T> {
        let regex = regex.to_regex();

        regex
            .captures_iter(&self.raw)
            .collect::<Vec<_>>()
            .into_iter()
            .map(move |l| transform_fn(&mut Captures::new(l)))
            .collect()
    }

    #[allow(clippy::type_complexity)]
    pub fn with_regexes<T, const N: usize>(
        &self,
        regexes: [(&'static str, fn(&mut Captures) -> T); N],
    ) -> T {
        let compiled_regexes = regexes
            .into_iter()
            .map(|(re, x)| (compiled_regex(&format!("^{re}$")), x))
            .collect::<Vec<_>>();

        for (regex, transform_fn) in &compiled_regexes {
            if let Some(captures) = regex.captures(&self.raw) {
                return transform_fn(&mut Captures::new(captures));
            }
        }

        panic!("Did not match any regexes: \"{}\"", self.raw);
    }
}

pub struct Inputs {
    s: Vec<Input>,
}

impl Inputs {
    pub fn raw(&self) -> Vec<String> {
        self.map(|l| l.raw())
    }

    pub fn map<T>(&self, f: impl Fn(&Input) -> T) -> Vec<T> {
        self.s.clone().into_iter().map(|l| f(&l)).collect()
    }

    pub fn parse<T>(&self) -> Vec<T>
    where
        T: FromStr,
        <T as FromStr>::Err: std::fmt::Debug,
    {
        self.map(|l| l.parse())
    }

    pub fn n_numbers<const N: usize>(&self) -> Vec<[i32; N]> {
        self.map(Input::n_numbers)
    }

    pub fn with_n_numbers<const N: usize, T>(&self, f: fn([i32; N]) -> T) -> Vec<T> {
        self.map(|s| s.with_n_numbers::<N, T>(f))
    }

    pub fn positive_numbers(&self) -> Vec<Vec<u32>> {
        self.map(Input::positive_numbers)
    }

    pub fn n_positive_numbers<const N: usize>(&self) -> Vec<[u32; N]> {
        self.map(Input::n_positive_numbers)
    }

    pub fn with_n_positive_numbers<const N: usize, T>(&self, f: fn([u32; N]) -> T) -> Vec<T> {
        self.map(|s| s.with_n_positive_numbers::<N, T>(f))
    }

    pub fn with_regex<T>(&self, regex: &str, transform_fn: fn(&mut Captures) -> T) -> Vec<T> {
        self.map(|s| s.with_match(regex.to_owned(), transform_fn))
    }

    #[allow(clippy::type_complexity)]
    pub fn with_regexes<T, const N: usize>(
        self,
        regexes: [(&'static str, fn(&mut Captures) -> T); N],
    ) -> Vec<T> {
        self.map(|s| s.with_regexes(regexes))
    }
}

impl IntoIterator for Inputs {
    type Item = Input;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.s.into_iter()
    }
}
