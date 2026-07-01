use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
struct AppArgs {
    src: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = AppArgs::parse();
    dbg!(&args);

    let input = std::fs::read_to_string(&args.src)?;

    let tokenizer = zgegc::tokenizer::Tokenizer::tokenize(&input);
    dbg!(&tokenizer);

    let source_again = tokenizer.fold(String::new(), |mut acc, token| {
        acc.push_str(&*token.text);
        acc
    });
    println!("{source_again}");
    assert_eq!(input, source_again);
    Ok(())
}
