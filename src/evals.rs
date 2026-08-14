#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    If,
    Else,

    Identifier(String),
    Number(i32),

    Equal,
    OpenPar,
    ClosePar,
    OpenBrace,
    CloseBrace,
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

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),

    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
}