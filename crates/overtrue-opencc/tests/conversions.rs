use overtrue_opencc::{OpenCC, Strategy};
use std::{fs, io, process::Command};

#[test]
fn php_regression_cases() {
    let mut count = 0;
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/testcases")).unwrap() {
        let path = entry.unwrap().path();
        let strategy: Strategy = path.file_stem().unwrap().to_str().unwrap().parse().unwrap();
        for line in fs::read_to_string(&path).unwrap().lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let (input, expected) = line.split_once("->").unwrap();
            assert_eq!(
                strategy.convert(input.trim()),
                expected.trim(),
                "{strategy:?} {input}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 49);
}

#[test]
fn all_strategies_and_aliases() {
    assert_eq!(Strategy::ALL.len(), 16);
    for &strategy in Strategy::ALL {
        for alias in [
            strategy.name().to_owned(),
            format!("{strategy:?}"),
            format!("{strategy:?}").to_lowercase(),
        ] {
            assert_eq!(alias.parse::<Strategy>().unwrap(), strategy);
        }
    }
    assert_eq!("simplifiedToTaiwanWithPhrase".parse(), Ok(Strategy::S2TWP));
    assert!("unknown".parse::<Strategy>().is_err());
    assert_eq!(OpenCC::s2jp("历史发票"), "歴史発票");
    assert_eq!(OpenCC::jp2s("日本語駅弁当"), "日本语驿辨当");
    assert_eq!(OpenCC::t2tw("裏面"), "裡面");
}

#[test]
fn distinguishes_variant_and_phrase_conversion() {
    assert_eq!(OpenCC::s2tw("服务器"), "服務器");
    assert_eq!(OpenCC::s2twp("服务器"), "伺服器");
    assert_eq!(
        OpenCC::default().convert("太后的头发很干燥。"),
        "太后的頭髮很乾燥。"
    );
    let c = OpenCC::new(Strategy::S2TWP);
    assert_eq!(
        c.convert_many(["程序员", "服务器", "🙂 ABC", ""]),
        ["程式設計師", "伺服器", "🙂 ABC", ""]
    );
}

#[test]
fn stream_preserves_line_endings_and_reports_errors() {
    let c = OpenCC::new(Strategy::S2TWP);
    let mut out = Vec::new();
    c.convert_stream("服务器\r\n\n程序员".as_bytes(), &mut out)
        .unwrap();
    assert_eq!(out, "伺服器\r\n\n程式設計師".as_bytes());
    assert!(c.convert_stream(&[255u8][..], io::sink()).is_err());
    let mut short = [0u8; 2];
    assert!(c.convert_stream("字".as_bytes(), &mut short[..]).is_err());
}

#[test]
fn cli_accepts_text_and_rejects_invalid_strategy() {
    let run = |s: &str| {
        Command::new(env!("CARGO_BIN_EXE_opencc"))
            .args(["服务器", s])
            .output()
            .unwrap()
    };
    let output = run("s2twp");
    assert!(output.status.success());
    assert_eq!(output.stdout, "伺服器\n".as_bytes());
    let error = run("unknown");
    assert!(!error.status.success());
    assert!(String::from_utf8_lossy(&error.stderr).contains("unknown"));
}
