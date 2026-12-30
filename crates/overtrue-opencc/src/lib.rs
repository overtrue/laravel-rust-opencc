//! OpenCC phrase and character conversion with the strategy order of php-opencc.
use aho_corasick::{AhoCorasick, MatchKind};
use std::{
    fmt,
    io::{self, BufRead, Write},
    str::FromStr,
    sync::LazyLock,
};

struct Dictionary {
    matcher: AhoCorasick,
    replacements: Vec<&'static str>,
}

impl Dictionary {
    fn build(data: &'static str) -> Self {
        let (keys, replacements): (Vec<_>, Vec<_>) = data
            .lines()
            .skip(1)
            .map(|line| line.split_once('\t').expect("valid bundled TSV"))
            .unzip();
        // PHP strtr chooses the longest key starting at the first matching byte.
        let matcher = AhoCorasick::builder()
            .match_kind(MatchKind::LeftmostLongest)
            .build(keys)
            .expect("valid bundled OpenCC dictionary");
        Self {
            matcher,
            replacements,
        }
    }

    fn apply(&self, text: &str) -> String {
        self.matcher.replace_all(text, &self.replacements)
    }
}

macro_rules! dictionary {
    ($name:ident,$file:literal) => {
        static $name: LazyLock<Dictionary> =
            LazyLock::new(|| Dictionary::build(include_str!(concat!("../data/", $file, ".tsv"))));
    };
}

dictionary!(SIMPLIFY, "t2s");
dictionary!(TRADITIONAL, "s2t");
dictionary!(TO_HK, "t2hk");
dictionary!(FROM_HK, "hk2t");
dictionary!(TO_TW, "t2tw");
dictionary!(FROM_TW, "tw2t");
dictionary!(TO_TW_PHRASES, "s2twp");
dictionary!(FROM_TW_PHRASES, "tw2sp");
dictionary!(TO_JP, "t2jp");
dictionary!(FROM_JP, "jp2t");

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvalidStrategy(pub String);
impl fmt::Display for InvalidStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unknown OpenCC strategy: {}", self.0)
    }
}
impl std::error::Error for InvalidStrategy {}

/// A reusable converter. Dictionaries are initialized on demand and shared by all instances.
#[derive(Clone, Copy, Debug)]
pub struct OpenCC {
    pub strategy: Strategy,
}

macro_rules! strategies {
    ($($id:ident, $method:ident, $long:literal => $first:ident $(, $second:ident)?;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Strategy { $($id),+ }

        impl Strategy {
            pub const ALL: &[Strategy] = &[$(Self::$id),+];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$id => $long),+ }
            }

            pub fn convert(self, input: &str) -> String {
                match self {
                    $(Self::$id => {
                        let output = $first.apply(input);
                        $(let output = $second.apply(&output);)?
                        output
                    }),+
                }
            }
        }

        impl FromStr for Strategy {
            type Err = InvalidStrategy;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                let key = input.trim().to_ascii_uppercase();
                match key.as_str() {
                    $(stringify!($id) | $long => Ok(Self::$id),)+
                    _ => {
                        // Also accept the camelCase method names of the PHP facade.
                        let compact = key.replace('_', "");
                        Self::ALL.iter().copied()
                            .find(|s| s.name().replace('_', "") == compact)
                            .ok_or_else(|| InvalidStrategy(input.into()))
                    }
                }
            }
        }

        impl OpenCC {
            $(pub fn $method(input: &str) -> String { Strategy::$id.convert(input) })+
        }
    };
}

strategies! {
    S2T, s2t, "SIMPLIFIED_TO_TRADITIONAL" => TRADITIONAL;
    S2HK, s2hk, "SIMPLIFIED_TO_HONGKONG" => TRADITIONAL, TO_HK;
    S2JP, s2jp, "SIMPLIFIED_TO_JAPANESE" => TRADITIONAL, TO_JP;
    S2TW, s2tw, "SIMPLIFIED_TO_TAIWAN" => TRADITIONAL, TO_TW;
    S2TWP, s2twp, "SIMPLIFIED_TO_TAIWAN_WITH_PHRASE" => TRADITIONAL, TO_TW_PHRASES;
    HK2T, hk2t, "HONGKONG_TO_TRADITIONAL" => FROM_HK;
    HK2S, hk2s, "HONGKONG_TO_SIMPLIFIED" => FROM_HK, SIMPLIFY;
    TW2S, tw2s, "TAIWAN_TO_SIMPLIFIED" => FROM_TW, SIMPLIFY;
    TW2T, tw2t, "TAIWAN_TO_TRADITIONAL" => FROM_TW;
    TW2SP, tw2sp, "TAIWAN_TO_SIMPLIFIED_WITH_PHRASE" => FROM_TW_PHRASES, SIMPLIFY;
    T2HK, t2hk, "TRADITIONAL_TO_HONGKONG" => TO_HK;
    T2S, t2s, "TRADITIONAL_TO_SIMPLIFIED" => SIMPLIFY;
    T2TW, t2tw, "TRADITIONAL_TO_TAIWAN" => TO_TW;
    T2JP, t2jp, "TRADITIONAL_TO_JAPANESE" => TO_JP;
    JP2T, jp2t, "JAPANESE_TO_TRADITIONAL" => FROM_JP;
    JP2S, jp2s, "JAPANESE_TO_SIMPLIFIED" => FROM_JP, SIMPLIFY;
}

impl Default for OpenCC {
    fn default() -> Self {
        Self::new(Strategy::S2T)
    }
}

impl OpenCC {
    pub const fn new(strategy: Strategy) -> Self {
        Self { strategy }
    }

    pub fn convert(&self, input: &str) -> String {
        self.strategy.convert(input)
    }

    pub fn convert_many<I: IntoIterator<Item = impl AsRef<str>>>(&self, inputs: I) -> Vec<String> {
        inputs
            .into_iter()
            .map(|s| self.convert(s.as_ref()))
            .collect()
    }

    /// Convert UTF-8 lines, preserving the original line endings. Phrases do not span lines.
    pub fn convert_stream(
        &self,
        mut input: impl BufRead,
        mut output: impl Write,
    ) -> io::Result<()> {
        let mut line = String::new();
        while input.read_line(&mut line)? != 0 {
            output.write_all(self.convert(&line).as_bytes())?;
            line.clear();
        }
        output.flush()
    }
}
