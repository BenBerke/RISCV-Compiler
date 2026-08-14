use std::fmt::Write;

use crate::evals::{Expr, Op, Stmt};

pub struct LlvmGenerator {
    output: String,
    next_temporary: usize,
    next_label: usize,
}

impl LlvmGenerator {
    pub fn new() -> Self {
        Self {
            output: String::new(),
            next_temporary: 0,
            next_label: 0,
        }
    }

    fn create_temporary(&mut self) -> String {
        let temporary = format!("%tmp{}", self.next_temporary);
        self.next_temporary += 1;
        temporary
    }

    fn create_label(&mut self, name: &str) -> String {
        let label = format!("{}_{}", name, self.next_label);
        self.next_label += 1;
        label
    }

    fn compile_expression(&mut self, expression: &Expr) -> String {
        match expression {
            Expr::Number(value) => value.to_string(),
            Expr::Binary { left, op, right } => {
                let left_value = self.compile_expression(left);
                let right_value = self.compile_expression(right);
                let result = self.create_temporary();

                let instruction = match op {
                    Op::Plus => "add",
                    Op::Minus => "sub",
                    Op::Multiply => "mul",
                    Op::Divide => "sdiv",
                    _ => panic!("Unsupported operator: {:?}", op),
                };

                writeln!(
                    self.output,
                    "    {} = {} i32 {}, {}",
                    result,
                    instruction,
                    left_value,
                    right_value,
                )
                    .unwrap();

                result
            }
        }
    }

    fn compile_statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Expr(expression) => { self.compile_expression(expression); }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let then_label = self.create_label("if_then");
                let else_label = self.create_label("if_else");
                let end_label = self.create_label("if_end");

                let condition_value = self.compile_expression(condition);
                let comparison = self.create_temporary();

                // LLVM conditional branches require i1, so convert the i32
                // condition into true/false by comparing it against zero.
                writeln!(
                    self.output,
                    "    {} = icmp ne i32 {}, 0",
                    comparison,
                    condition_value,
                )
                    .unwrap();

                writeln!(
                    self.output,
                    "    br i1 {}, label %{}, label %{}",
                    comparison,
                    then_label,
                    else_label,
                )
                    .unwrap();

                writeln!(self.output, "{}:", then_label).unwrap();
                self.compile_block(then_branch);
                writeln!(self.output, "    br label %{}", end_label).unwrap();

                writeln!(self.output, "{}:", else_label).unwrap();

                if let Some(else_branch) = else_branch {
                    self.compile_block(else_branch);
                }

                writeln!(self.output, "    br label %{}", end_label).unwrap();
                writeln!(self.output, "{}:", end_label).unwrap();
            }
        }
    }

    fn compile_block(&mut self, statmenets: &[Stmt]) {
        for stmt in statmenets {
            self.compile_statement(stmt);
        }
    }
    pub fn compile(mut self, statements: &[Stmt]) -> String {
        writeln!(self.output, "define i32 @main() {{").unwrap();
        writeln!(self.output, "entry:").unwrap();

        self.compile_block(statements);

        writeln!(self.output, "    ret i32 0").unwrap();
        writeln!(self.output, "}}").unwrap();

        self.output
    }
}

pub fn generate_llvm_ir(statements: &[Stmt]) -> String {
    LlvmGenerator::new().compile(statements)
}
