pub mod parser;
pub mod evals;
pub mod compiler;

use evals::Token;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use crate::compiler::{generate_assembly};
use std::fs;

fn main() -> io::Result<()> {
    let file = File::open("source.txt")?;
    let reader = BufReader::new(file);

    let mut tokens: Vec<Token> = Vec::new();

    let mut line_count: usize = 1;

    for line_result in reader.lines() {
        let line = line_result?;

        let mut char_count: usize = 0;

        if line.trim_start().starts_with("//") { continue; }

        let mut chars = line.chars().peekable();

        while let Some(c) = chars.next() {
            if c.is_whitespace() { continue; }

            if c.is_alphabetic() {
                let mut word = String::new();
                word.push(c);

                while let Some(c) = chars.peek() {
                    if c.is_alphabetic() { word.push(chars.next().unwrap()); }
                    else { break; }
                }

                match word.as_str() {
                    "if"=> { tokens.push(Token::If); },
                    _=> { println!("[SYNTAX ERROR] Unknown keyword at line: {}, char: {}",
                                   line_count, char_count); },
                }
            }
            else if c.is_numeric() {
                let mut num_str = String::new();
                num_str.push(c);
                while let Some(c) = chars.peek() {
                    if c.is_numeric() { num_str.push(chars.next().unwrap()); }
                    else { break; }
                }
                let num = num_str.parse::<i32>().unwrap();
                tokens.push(Token::Number(num));
            }
            else {
                match (c, chars.peek()) {
                    ('=', Some(&'=')) => {
                        chars.next();
                        tokens.push(Token::EqualEqual);
                    },
                    ('=', _) => tokens.push(Token::Equal),
                    ('(', _) => tokens.push(Token::OpenPar),
                    (')', _) => tokens.push(Token::ClosePar),
                    ('+', _) => tokens.push(Token::Plus),
                    ('-', _) => tokens.push(Token::Minus),
                    ('*', _) => tokens.push(Token::Star),
                    ('/', _) => tokens.push(Token::Slash),
                    (';', _) => tokens.push(Token::Semicolon),
                    (other, _) => tokens.push(Token::Unknown(other)),
                }
            }

            char_count += 1;
        }

        line_count+=1;
    }

    tokens.push(Token::EOF);

    println!("Total tokens generated: {}", tokens.len());
    for token in &tokens {
        println!("{:?}", token);
    }

    let expressions = parser::parse(tokens);
    let asm = generate_assembly(&expressions);

    let output_file_name = "output.s";
    fs::write(output_file_name, asm).expect("Unable to write file");
    println!("Assembly written to {}", output_file_name);

    Ok(())
}