use regex::Regex;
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

    pub fn raw(&self) -> String {
        self.raw.clone()
    }

    pub fn lines(&self) -> InputLines<String> {
        InputLines {
            lines: self.raw.lines().map(|l| l.to_owned()).collect::<Vec<_>>(),
        }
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

    pub fn with_n_positive_numbers<const N: usize, T>(
        self,
        f: impl Fn([u32; N]) -> T,
    ) -> InputLines<T> {
        let lines = self.n_positive_numbers::<N>().into_iter().map(f).collect();

        InputLines { lines }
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
