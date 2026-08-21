use inkwell::{basic_block::BasicBlock, builder::Builder, context::Context, module::Module, values::{FunctionValue, IntValue}, IntPredicate, };
use crate::evals::{Expr, Op, Stmt};
use std::path::Path;

type CodegenResult<T> = Result<T, String>;

pub struct LlvmGenerator<'ctx> {
    context: &'ctx Context,
    builder: Builder<'ctx>,
    module: Module<'ctx>,
    main_function: FunctionValue<'ctx>,
}

impl<'ctx> LlvmGenerator<'ctx> {
    pub fn new(context: &'ctx Context) -> Self {
        eprintln!("LLVM 2.1: create module");
        let module = context.create_module("main_module");

        eprintln!("LLVM 2.2: create builder");
        let builder = context.create_builder();

        eprintln!("LLVM 2.3: get i32 type");
        let i32_type = context.i32_type();

        eprintln!("LLVM 2.4: create function type");
        let main_type = i32_type.fn_type(&[], false);

        eprintln!("LLVM 2.5: add main function");
        let main_function = module.add_function("main", main_type, None);

        eprintln!("LLVM 2.6: append entry block");
        let entry_block = context.append_basic_block(main_function, "entry");

        eprintln!("LLVM 2.7: position builder");
        builder.position_at_end(entry_block);

        eprintln!("LLVM 2.8: generator created");

        Self { context, builder, module, main_function, }
    }

    fn compile_expression(&self, expression: &Expr, ) -> CodegenResult<IntValue<'ctx>> {
        match expression {
            Expr::Number(value) => {
                eprintln!("LLVM N1: compiling number {value}");

                let i32_type = self.context.i32_type();
                eprintln!("LLVM N2: obtained i32 type");

                let constant = i32_type.const_int(*value as u64, false);
                eprintln!("LLVM N3: created integer constant");

                Ok(constant)
            }

            Expr::Binary { left, op, right } => {
                eprintln!("LLVM B1: {op:?}, compiling left");
                let left_value = self.compile_expression(left)?;

                eprintln!("LLVM B2: {op:?}, compiling right");
                let right_value = self.compile_expression(right)?;

                eprintln!("LLVM B3: building {op:?} instruction");

                let result = match op {
                    Op::Plus => {
                        self.builder
                            .build_int_add(left_value, right_value, "add_tmp")
                    }
                    Op::Minus => {
                        self.builder
                            .build_int_sub(left_value, right_value, "sub_tmp")
                    }
                    Op::Multiply => {
                        self.builder
                            .build_int_mul(left_value, right_value, "multiply_tmp")
                    }
                    Op::Divide => {
                        self.builder
                            .build_int_signed_div(left_value, right_value, "divide_tmp")
                    }
                    _ => return Err(format!("Unsupported binary operator: {op:?}")),
                };

                eprintln!("LLVM B4: builder call completed");

                result.map_err(|error| error.to_string())
            }
        }
    }

    fn current_block_is_terminated(&self) -> bool {
        return false;
        eprintln!("LLVM T1: calling get_insert_block");

        let block = self.builder.get_insert_block();

        eprintln!("LLVM T2: get_insert_block finished, block exists = {}", block.is_some());

        let Some(block) = block else { return false; };

        eprintln!("LLVM T3: calling get_terminator");

        let terminator = block.get_terminator();

        eprintln!("LLVM T4: get_terminator finished, terminator exists = {}", terminator.is_some());

        terminator.is_some()
    }

    fn branch_if_needed(&self, destination: BasicBlock<'ctx>) -> CodegenResult<()> {
        if !self.current_block_is_terminated() {
            self.builder.build_unconditional_branch(destination).map_err(|error| error.to_string())?;
        }

        Ok(())
    }

    fn compile_statement(&self, statement: &Stmt) -> CodegenResult<()> {
        match statement {
            Stmt::Expr(expression) => { self.compile_expression(expression)?; }
            Stmt::If { condition, then_branch, else_branch } => {
                let condition_value = self.compile_expression(condition)?;
                let zero = self.context.i32_type().const_zero();
                let condition_bool
                    = self.builder.build_int_compare(IntPredicate::NE, condition_value, zero, "if_condition").map_err(|error| error.to_string())?;

                let then_block = self.context.append_basic_block(self.main_function, "if_then");
                let else_block = self.context.append_basic_block(self.main_function, "if_else");
                let end_block = self.context.append_basic_block(self.main_function, "if_end");

                self.builder.build_conditional_branch(condition_bool, then_block, else_block).map_err(|error| error.to_string())?;

                self.builder.position_at_end(then_block);
                self.compile_block(then_branch)?;
                self.branch_if_needed(end_block)?;

                self.builder.position_at_end(else_block);

                if let Some(else_branch) = else_branch { self.compile_block(else_branch)?; }

                self.branch_if_needed(end_block)?;
                self.builder.position_at_end(end_block);

                self.builder.position_at_end(end_block);
            }
        }

        Ok(())
    }

    fn compile_block(&self, statements: &[Stmt], ) -> CodegenResult<()> {
        for statement in statements {
            if self.current_block_is_terminated() { break; }
            self.compile_statement(statement)?;
        }

        Ok(())
    }
    pub fn compile(self, statements: &[Stmt]) -> CodegenResult<Module<'ctx>> {
        eprintln!("LLVM 2.9: entering compile_block");
        self.compile_block(statements)?;
        eprintln!("LLVM 2.10: compile_block completed");

        eprintln!("LLVM 2.11: creating return value");
        let return_value = self.context.i32_type().const_zero();
        eprintln!("LLVM 2.12: return value created");

        eprintln!("LLVM 2.13: building return instruction");
        let return_result = self.builder.build_return(Some(&return_value));
        eprintln!(
            "LLVM 2.14: build_return finished: {}",
            return_result.is_ok()
        );
        return_result.map_err(|error| error.to_string())?;

        eprintln!("LLVM 2.15: verifying module");
        let verification = self.module.verify();
        eprintln!(
            "LLVM 2.16: verification finished: {}",
            verification.is_ok()
        );
        verification.map_err(|error| error.to_string())?;

        eprintln!("LLVM 2.17: returning module");
        Ok(self.module)
    }
}

fn generate_llvm_module<'ctx>(context: &'ctx Context, statements: &[Stmt]) -> CodegenResult<Module<'ctx>> {
    LlvmGenerator::new(context).compile(statements)
}

pub fn generate_llvm_ir(statements: &[Stmt]) -> CodegenResult<String> {
    eprintln!("LLVM 1: creating context");
    let context = Context::create();

    eprintln!("LLVM 2: generating module");
    let module = generate_llvm_module(&context, statements)?;

    eprintln!("LLVM 3: writing file");
    module.print_to_file(Path::new("code/output.ll")).map_err(|error| error.to_string())?;

    eprintln!("LLVM 4: converting IR to string");
    let ir = module.print_to_string().to_string();

    eprintln!("LLVM 5: disposing module");
    drop(module);

    eprintln!("LLVM 6: disposing context");
    drop(context);

    eprintln!("LLVM 7: completed");
    Ok(ir)
}