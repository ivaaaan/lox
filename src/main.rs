use std::{env, error::Error};

use crate::{interpreter::Interpreter, parser::Parser, scanner::Scanner};

mod interpreter;
mod parser;
mod scanner;
mod syntax_tree;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.is_empty() {
        panic!("empty args");
    }

    let filename = &args[1];

    let file = std::fs::read(filename)?;

    run(&file)
}

fn run(source: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut scanner = Scanner::new(source.to_vec());
    let tokens = scanner.scan_tokens()?;

    let mut parser = Parser::new(tokens);

    let expr = parser.parse();

    if let Some(v) = expr {
        println!("expression: {}", v);
        let interpreter = Interpreter::new();
        let object = interpreter.eval(&v)?;

        println!("result: {}", object);
    }

    Ok(())
}
