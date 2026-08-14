#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    If,

    Identifier(String),
    Number(i32),

    Equal,
    OpenPar,
    ClosePar,
    Plus,
    Minus,
    Star,
    Slash,
    Semicolon,

    EqualEqual,

    EOF,
    Unknown(char),
}

#[derive(Debug, Clone)]
pub enum Op {
    Plus,
    Minus,
    Multiply,
    Divide,
}
#[derive(Debug, Clone)]
pub enum Expr{
    Number(i32),
    Binary {
        left: Box<Expr>,
        op: Op,
        right: Box<Expr>,
    },
}