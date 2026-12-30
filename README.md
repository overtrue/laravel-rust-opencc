# OpenCC for Rust

[overtrue/php-opencc](https://github.com/overtrue/php-opencc) 的 Rust 移植版。覆盖原版全部 16 种转换策略，包括简繁、台湾和香港异体字、台湾地区用词及日本新字体。词组和单字按原版顺序分组，同一组里优先匹配当前位置最长的词。字典编译进程序，各组在首次使用时建立索引并在进程内共享。运行时不依赖 PHP、系统 OpenCC 或网络。

## 安装

需要 Rust 1.99+。按需从 crates.io 安装独立库、Laravel for Rust 0.7.0 扩展或命令行工具。Laravel 扩展已导出核心类型。

```sh
cargo add overtrue-opencc@0.1
cargo add overtrue-laravel-opencc@0.1
cargo install overtrue-opencc --version 0.1
```

也可从 Git 安装。

```sh
cargo add --git https://github.com/overtrue/laravel-rust-opencc overtrue-opencc
cargo add --git https://github.com/overtrue/laravel-rust-opencc overtrue-laravel-opencc
cargo install --git https://github.com/overtrue/laravel-rust-opencc overtrue-opencc
```

## 使用

```rust
use overtrue_opencc::{OpenCC, Strategy};

assert_eq!(OpenCC::default().convert("太后的头发很干燥。"), "太后的頭髮很乾燥。");
assert_eq!(OpenCC::s2tw("服务器"), "服務器");
assert_eq!(OpenCC::s2twp("服务器"), "伺服器");
assert_eq!(OpenCC::tw2sp("滑鼠"), "鼠标");

let cc = OpenCC::new(Strategy::S2TWP);
assert_eq!(cc.convert_many(["程序员", "服务器"]), ["程式設計師", "伺服器"]);
let mut output = Vec::new();
cc.convert_stream("服务器\n".as_bytes(), &mut output).unwrap();
assert_eq!(output, "伺服器\n".as_bytes());
```

`convert_stream` 接受 `BufRead` 和 `Write`，逐行处理 UTF-8，保留行尾，不跨行匹配词组。文件可直接使用 `BufReader<File>` 和 `BufWriter<File>`。批量转换按输入顺序返回 `Vec<String>`。

```sh
opencc '汉字'
opencc '鼠标和服务器' s2twp
printf '程式設計師\n伺服器\n' | opencc - tw2sp
```

## 策略

默认策略为 `S2T`。字符串解析接受大小写不同的短名、原版常量全名和方法名，例如 `"s2twp".parse::<Strategy>()`、`SIMPLIFIED_TO_TAIWAN_WITH_PHRASE` 和 `simplifiedToTaiwanWithPhrase`。未知策略返回错误。每种策略也能直接用同名小写方法调用，例如 `OpenCC::jp2s("日本語")`。

| 来源 | 目标与策略 |
| --- | --- |
| 简体 | 繁体 `S2T`、香港 `S2HK`、台湾 `S2TW`、台湾含地区用词 `S2TWP`、日本新字体 `S2JP` |
| 繁体 | 简体 `T2S`、香港 `T2HK`、台湾 `T2TW`、日本新字体 `T2JP` |
| 香港 | 繁体 `HK2T`、简体 `HK2S` |
| 台湾 | 繁体 `TW2T`、简体 `TW2S`、简体含地区用词 `TW2SP` |
| 日本新字体 | 繁体 `JP2T`、简体 `JP2S` |

## Laravel for Rust

将提供者加入应用配置。

```rust
use laravel::foundation::Application;
use overtrue_laravel_opencc::OvertrueOpenCCServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(OvertrueOpenCCServiceProvider);
    })
    .create();
```

在 `.env` 配置 `OPENCC_STRATEGY=s2twp` 后，可在应用上下文中使用 `overtrue_laravel_opencc::convert("服务器").await?`，或注入 `Inject<OpenCC>` 调用实例方法。静态便捷方法始终使用名称指定的策略。

## 数据与验证

Rust 代码及 PHP 项目回归样例采用 MIT 许可。字典来自 [BYVoid/OpenCC](https://github.com/BYVoid/OpenCC) 的 [Apache 2.0 许可数据](https://github.com/BYVoid/OpenCC/blob/master/LICENSE)，取自 [php-opencc 的固定版本](https://github.com/overtrue/php-opencc/tree/fdeb3739bdd36434332bb6dca714a4b082edbd38/data)，按 PHP 的字典分组导出成 TSV。详见核心包内的 `data/NOTICE` 和 `data/LICENSE-APACHE`。结果以该快照为准，可能与其他版本 OpenCC 有差异。

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

可选的对照测试需要 PHP 8+、mbstring 和可信的原版源码目录。测试将全部 59,982 个字典键分别按 16 种策略转换，对比 PHP 与 Rust 的输出。

```sh
PHP_OPENCC=/path/to/php-opencc cargo test -p overtrue-opencc --test php_parity -- --ignored
```

维护字典时，在仓库根目录执行 `php scripts/export-dictionaries.php /path/to/php-opencc`。更新快照时同步更新脚本、归属声明和测试中的版本及数量。
