mod lexer;
mod parser;
mod rules;
use crate::rules::get_rule;
use lexer::tokenize;
use parser::parser::earley_parse;
use parser::tree::{extract_tree, print_tree};
use std::env;

fn main() {
    // 1. Get your verified grammar
    let args: Vec<String> = env::args().collect();

    // Safety check: Did the user provide input?
    if args.len() < 2 {
        eprintln!("Usage: cargo run <expression>");
        eprintln!("Example: cargo run 10 + 5 * 2");
        std::process::exit(1);
    }

    // Join all arguments just in case the user forgot quotes (e.g. cargo run 10 + 5)
    // args[1..] takes everything after the program name
    let raw_input = args[1..].join(" ");

    println!("Input: '{}'", raw_input);
    let grammar = get_rule();

    // 2. Create Input: "1" "+" "0" "*" "1"
    // Note: Your grammar only supports "0" and "1" as numbers!
    let input = tokenize(&raw_input);

    println!("Parsing: {:?}", input);

    // 3. Run Parser
    let chart = earley_parse(&input, &grammar);

    // 4. Build Tree
    if let Some(tree) = extract_tree(&chart, &grammar, &input) {
        println!("\n--- Parse Successful ---");
        print_tree(&tree);
    } else {
        println!("\n--- Parse Failed ---");
        // Tip: If it fails, check if your input contains numbers other than "0" or "1"
    }
}
