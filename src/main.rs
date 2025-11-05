use pest::{iterators::Pair, Parser};
use anyhow::anyhow;

#[derive(pest_derive::Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

fn main() -> anyhow::Result<()> {
    let a = Grammar::parse(Rule::file, "52.6769\n-19.39\n-2048.156\n")?;
    println!("{:?}", a);
    Ok(())
}

