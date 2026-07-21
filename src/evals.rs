#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    If,

    Identifier(String),
    Number(i32),

    Equal,
    EqualEqual,
    OpenPar,
    ClosePar,
    Plus,
    Minus,
    Star,
    Slash,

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
pub enum Expr{
    Number(i32),
    Binary {
        left: Box<Expr>,
        op: Op,
        right: Box<Expr>,
    },
}