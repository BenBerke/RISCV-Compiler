use crate::evals::{Expr, Op, Token};

fn parse_primary(cursor: &mut std::iter::Peekable<std::vec::IntoIter<Token>>) -> Expr{
    match cursor.next(){
        Some(Token::Number(val)) => Expr::Number(val),
        Some(Token::OpenPar) => {
          let expression = parse_addition(cursor);
            match cursor.next() {
                Some(Token::ClosePar) => expression,
                other => panic!("Expected ')', got {:?}", other),
            }
        },
        Some(other) => panic!("Expected a number or a '(', got {:?}", other),
        None => panic!("Ran out of tokens!"),
    }
}

fn parse_multiplication(cursor: &mut std::iter::Peekable<std::vec::IntoIter<Token>>) -> Expr{
    let mut left = parse_primary(cursor);

    while let Some(next_token) = cursor.peek(){
        match next_token {
            Token::Star => {
                cursor.next();

                let right = parse_primary(cursor);

                left = Expr::Binary {
                    left: Box::new(left),
                    op: Op::Multiply,
                    right: Box::new(right),
                };
            }
            Token::Slash => {
                cursor.next();

                let right = parse_primary(cursor);

                left = Expr::Binary {
                    left: Box::new(left),
                    op: Op::Divide,
                    right: Box::new(right),
                };
            }
            _=> { break; }
        }
    }

    left
}

fn parse_addition(cursor: &mut std::iter::Peekable<std::vec::IntoIter<Token>>) -> Expr{
    let mut left = parse_multiplication(cursor);

    while let Some(next_token) = cursor.peek(){
        match next_token {
            Token::Plus => {
                cursor.next();

                let right = parse_multiplication(cursor);

                left = Expr::Binary {
                    left: Box::new(left),
                    op: Op::Plus,
                    right: Box::new(right),
                };
            }
            Token::Minus => {
                cursor.next();

                let right = parse_multiplication(cursor);

                left = Expr::Binary {
                    left: Box::new(left),
                    op: Op::Minus,
                    right: Box::new(right),
                };
            }
            _ => { break; }
        }
    }

    left
}
pub fn parse(tokens: Vec<Token>) -> Vec<Expr> {
    let mut ret_vec: Vec<Expr> = Vec::new();
    let mut cursor = tokens.into_iter().peekable();

    while let Some(token) = cursor.peek() {
        if matches!(token, Token::EOF) { break; }

        let expression = parse_addition(&mut cursor);
        ret_vec.push(expression);

        match cursor.next() {
            Some(Token::Semicolon) => continue,
            Some(Token::EOF) | None => break,
            Some(other) => panic!("Expected ';' at the end of the expression, but got {:?}", other),
        }
    }
    ret_vec
}