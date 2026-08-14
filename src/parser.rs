use crate::evals::{Expr, Op, Stmt, Token};

type TokenCursor = std::iter::Peekable<std::vec::IntoIter<Token>>;

fn expect_token(cursor: &mut TokenCursor, expected: fn(&Token)->bool, message: &str) {
    match cursor.next() {
        Some(token) if expected(&token) => {}
        other => panic!("{} Got {:?}", message, other),
    }
}
fn parse_if(cursor: &mut TokenCursor) -> Stmt {
    expect_token(cursor,  |token| matches!(token, Token::If), "Expected 'if'.");
    expect_token(cursor,  |token| matches!(token, Token::OpenPar), "Expected '(' after 'if'.");

    let condition = parse_addition(cursor);

    expect_token(cursor,  |token| matches!(token, Token::ClosePar), "Expected ')' after condition.");
    expect_token(cursor,  |token| matches!(token, Token::OpenBrace),  "Expected '{' after condition.");

    let then_branch = parse_block(cursor);
    let else_branch = if matches!(cursor.peek(), Some(Token::Else)) {
        cursor.next();
        expect_token(cursor, |token| matches!(token, Token::OpenBrace), "Expected '{' after 'else'.", );

        Some(parse_block(cursor))
    }
    else {  None };

    Stmt::If {
        condition,
        then_branch,
        else_branch,
    }
}

fn parse_statement(cursor: &mut TokenCursor) -> Stmt {
    match cursor.peek() {
        Some(Token::If) => parse_if(cursor),

        _ => {
            let expression = parse_addition(cursor);

            match cursor.next() {
                Some(Token::Semicolon) => {}
                other => panic!(
                    "Expected ';' after expression, got {:?}",
                    other
                ),
            }

            Stmt::Expr(expression)
        }
    }
}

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

        Some(other) => panic!("Error: {:?}", other),
        None => panic!("Ran out of tokens!"),
    }
}

fn parse_block(cursor: &mut TokenCursor) -> Vec<Stmt> {
    let mut statements = Vec::new();

    loop {
        match cursor.peek() {
            Some(Token::CloseBrace) => { cursor.next(); break; }
            Some(Token::EOF) | None => { panic!("Expected '}}' before end of file"); }
            _=>{ statements.push(parse_statement(cursor)); }
        }
    }

    statements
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
pub fn parse(tokens: Vec<Token>) -> Vec<Stmt> {
    let mut statements = Vec::new();
    let mut cursor = tokens.into_iter().peekable();

    loop {
        match cursor.peek() {
            Some(Token::EOF) | None => break,
            _ => statements.push(parse_statement(&mut cursor)),
        }
    }

    statements
}