use std::fmt::Write;
use std::path::Component::ParentDir;
use crate::evals::{Expr, Op, Token, Stmt};

pub struct CodeGenerator{
    output: String,
    next_label: usize,
}

impl CodeGenerator{
    pub fn new() -> Self {
        Self {
            output: String::new(),
            next_label: 0
        }
    }

    fn create_label(&mut self) -> usize {
        let label = self.next_label;
        self.next_label += 1;
        label
    }

    fn compile_expression(&mut self, expression: &Expr){
        match expression{
            Expr::Number(value) => { writeln!(&mut self.output, "move rax {}", value).unwrap(); },
            Expr::Binary { left, op, right } => {
                self.compile_expression(left);
                    writeln!(self.output, "push rax").unwrap();
                self.compile_expression(right);
                writeln!(self.output, "mov rcx, rax").unwrap();
                writeln!(self.output, "pop rax").unwrap();

                match op {
                    Op::Plus => {
                        writeln!(self.output, "add rax, rcx").unwrap();
                    }

                    Op::Minus => {
                        writeln!(self.output, "sub rax, rcx").unwrap();
                    }

                    Op::Multiply => {
                        writeln!(self.output, "imul rax, rcx").unwrap();
                    }

                    Op::Divide => {
                        writeln!(self.output, "cqo").unwrap();
                        writeln!(self.output, "idiv rcx").unwrap();
                    }

                    _ => panic!("Unsupported operator"),
                }
            }
        }
    }

    fn compile_statement(&mut self, statement: &Stmt){
        match statement {
            Stmt::Expr(expr) => { self.compile_expression(expr); },

            Stmt::If {condition, then_branch, else_branch} => {
                let else_label = self.create_label();
                let end_label = self.create_label();

                self.compile_expression(condition);

                writeln!(self.output, "    cmp rax, 0").unwrap();
                writeln!(self.output, "    je  {}", end_label).unwrap();

                self.compile_block(then_branch);

                writeln!(self.output, "    jmp .L{}", end_label).unwrap();
                writeln!(self.output, ".L{}:", else_label).unwrap();

                if let Some(else_branch) = else_branch {
                    self.compile_block(else_branch);
                }

                writeln!(self.output, ".L{}:", end_label).unwrap();
            }
        }
    }

    fn compile_block(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.compile_statement(statement);
        }
    }

    pub fn compile(mut self, statements: &[Stmt]) -> String {
        self.compile_block(statements);
        self.output
    }
}

pub fn generate_assembly(statements: &[Stmt]) -> String {
    CodeGenerator::new().compile(statements)
}