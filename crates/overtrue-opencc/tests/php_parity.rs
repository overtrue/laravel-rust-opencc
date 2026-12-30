//! Optional full dictionary comparison with the original PHP implementation.
use overtrue_opencc::Strategy;
use std::{fs, process::Command};

#[test]
#[ignore = "requires PHP with mbstring and a local php-opencc checkout"]
fn all_keys_in_all_strategies() {
    let source =
        std::env::var("PHP_OPENCC").expect("set PHP_OPENCC to the trusted php-opencc checkout");
    let mut files: Vec<_> = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/data"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "tsv"))
        .collect();
    files.sort();
    let mut text = String::new();
    for path in &files {
        for line in fs::read_to_string(path).unwrap().lines().skip(1) {
            text.push_str(line.split_once('\t').unwrap().0);
            text.push('\n');
        }
    }
    assert_eq!(text.lines().count(), 59982);
    for &strategy in Strategy::ALL {
        let output = Command::new("php")
            .current_dir(&source)
            .args([
                "-r",
                r#"
foreach (["Strategy","Dictionary","Contracts/ConverterInterface","Converter","OpenCC"] as $name) {
    require "src/$name.php";
}
$text = "";
foreach (array_slice($argv,2) as $path) {
    foreach (array_slice(file($path),1) as $line) {
        $text .= explode("\t", $line, 2)[0]."\n";
    }
}
echo Overtrue\PHPOpenCC\OpenCC::convert($text,$argv[1]);
"#,
            ])
            .arg(strategy.name())
            .args(&files)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected = String::from_utf8(output.stdout).unwrap();
        let result = strategy.convert(&text);
        assert_eq!(expected.lines().count(), result.lines().count());
        for (i, (actual, want)) in result.lines().zip(expected.lines()).enumerate() {
            assert_eq!(actual, want, "{strategy:?}, key #{}", i + 1);
        }
    }
}
