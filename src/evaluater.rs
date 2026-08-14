use crate::evals::*;

fn evaluate(expr: &Expr) -> i32 {
    match expr {
        // Base case: If it's a number, just return the raw integer!
        Expr::Number(val) => *val,

        // Recursive case: If it's a binary operation, crack it open
        Expr::Binary { left, op, right } => {
            let left_val = evaluate(left);
            let right_val = evaluate(right);

            match op {
                Op::Plus => left_val + right_val,
                Op::Multiply => left_val * right_val,
                Op::Minus => left_val - right_val,
                Op::Divide => left_val / right_val,
                _ => panic!("Unknown operator"),
            }
        }
    }
}
pub fn evaluater(expressions: Vec<Expr>) {
    for expr in expressions {
        let val = evaluate(&expr);
        println!("{}", val);
    }
}