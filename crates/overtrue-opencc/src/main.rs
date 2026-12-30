use overtrue_opencc::OpenCC;
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let usage = "Usage: opencc <text|-> [strategy] (default: s2t)";
    let input = args.next().ok_or(usage)?;
    if input == "--help" || input == "-h" {
        println!("{usage}");
        return Ok(());
    }
    let converter = OpenCC::new(args.next().as_deref().unwrap_or("s2t").parse()?);
    if args.next().is_some() {
        return Err(usage.into());
    }
    if input == "-" {
        converter.convert_stream(io::stdin().lock(), io::stdout().lock())?;
    } else {
        writeln!(io::stdout().lock(), "{}", converter.convert(&input))?;
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
