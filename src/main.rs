pub mod parser;
pub mod evals;
pub mod LLVM;
pub mod compiler;
pub mod lexer;

use std::io::{self};
use crate::lexer::tokenize;
use crate::LLVM::generate_llvm_ir;

fn main() -> io::Result<()> {
    let tokens = tokenize(("source.txt"));
    let expressions = parser::parse(tokens);
    let llvm_ir = generate_llvm_ir(&expressions).map_err(io::Error::other)?;
    println!("{}", llvm_ir);
    println!("Finished generating LLVM IR");

    //let asm = compile(llvm_ir);

    println!("Finished generating LLVM IR");

    Ok(())
}