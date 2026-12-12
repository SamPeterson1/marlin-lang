use std::collections::HashMap;

use chrono::format::Parsed;
use chumsky::span::{SimpleSpan, SimpleSpanned, Spanned};
use inkwell::IntPredicate;
use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::values::{BasicValueEnum, FunctionValue, PointerValue};
use logos::Span;

use crate::ast::{AssignmentExpr, BinaryExpr, BinaryOperator, Expr, IfExpr, Literal, LiteralExpr, MathExpr, ParsedType, ParsedTypeEnum, PrimaryExpr, PrintExpr, ResultStatement, UnaryExpr, UnaryOperator};
use crate::{
    ast::{ASTNode, BlockExpr, DeclarationExpr, LoopExpr, VarExpr, VarId},
    lexer::Position,
};

pub struct Compiler<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    vars: HashMap<VarId, PointerValue<'ctx>>,
    putchar: FunctionValue<'ctx>,
    main: FunctionValue<'ctx>,
}

impl<'ctx> Compiler<'ctx> {
    pub fn new(context: &'ctx Context) -> Self {
        let module = context.create_module("my_module");
        let builder = context.create_builder();
        let function_type = context.void_type().fn_type(&[], false);
        let main = module.add_function("main", function_type, None);
        let block = context.append_basic_block(main, "entry");
        builder.position_at_end(block);

        let putchar = {
            let i32_type = context.i32_type();
            let putchar_type = i32_type.fn_type(&[context.i32_type().into()], false);
            module.add_function("putchar", putchar_type, None)
        };

        Self {
            context,
            module,
            builder,
            vars: HashMap::new(),
            putchar,
            main,
        }
    }

    pub fn compile(&mut self, root: &[SimpleSpanned<ASTNode, Position>]) {
        root.iter().for_each(|node| { self.compile_node(&node.inner); });
        self.builder.build_return(None);

        //save to file
        self.module.print_to_file("output.ll").expect("Failed to write LLVM IR to file");
    }
}

impl<'ast, 'ctx> Compiler<'ctx> {
    fn compile_var(&mut self, node: &'ast VarExpr) -> BasicValueEnum<'ctx> {
        let id = node.id.expect("resolved");
        let ptr = *self.vars.get(&id).expect("Variable not found");
        
        match *node.parsed_type.as_ref().expect("resolved").parsed_type {
            ParsedTypeEnum::Integer => {
                self.builder.build_load(self.context.i64_type(), ptr, &format!("load_int{}", id)).unwrap()
            },
            ParsedTypeEnum::Double => {
                self.builder.build_load(self.context.f64_type(), ptr, &format!("load_double{}", id)).unwrap()
            },
            ParsedTypeEnum::Boolean => {
                self.builder.build_load(self.context.bool_type(), ptr, &format!("load_bool{}", id)).unwrap()
            },
            ParsedTypeEnum::Char => {
                self.builder.build_load(self.context.i64_type(), ptr, &format!("load_char{}", id)).unwrap()
            },
            ParsedTypeEnum::Void => {
                panic!("Cannot load a variable of type void");
            },
        }
    }

    fn compile_declaration(&mut self, node: &'ast DeclarationExpr) {
        let id = node.id.expect("resolved");
        let name = &format!("var{}", id);
        let var = match *node.declaration_type.parsed_type {
            ParsedTypeEnum::Integer => {
                self.builder.build_alloca(self.context.i64_type(), name).unwrap()
            },
            ParsedTypeEnum::Double => {
                self.builder.build_alloca(self.context.f64_type(), name).unwrap()
            },
            ParsedTypeEnum::Boolean => {
                self.builder.build_alloca(self.context.bool_type(), name).unwrap()
            },
            ParsedTypeEnum::Char => {
                self.builder.build_alloca(self.context.i64_type(), name).unwrap()
            },
            ParsedTypeEnum::Void => {
                panic!("Cannot declare a variable of type void");
            },
        };

        if let Some(expr) = &node.expr {
            let value = self.compile_node(&expr.inner).expect("an initializer has a value");
            self.builder.build_store(var, value).unwrap();
        }


        self.vars.insert(id, var);
    }

    /// Statements produce no value; an expression statement produces its value.
    fn compile_node(&mut self, node: &'ast ASTNode) -> Option<BasicValueEnum<'ctx>> {
        match node {
            ASTNode::Declaration(declaration) => { self.compile_declaration(&declaration.inner); None },
            ASTNode::Result(result) => { self.compile_result(&result.inner); None },
            ASTNode::Expr(expr) => self.compile_expr(&expr.inner),
            ASTNode::Print(print) => { self.compile_print(&print.inner); None },
        }
    }

    fn compile_assignment(&mut self, node: &'ast AssignmentExpr) -> BasicValueEnum<'ctx> {
        let id = node.assignee.inner.id.expect("resolved");
        let ptr = *self.vars.get(&id).expect("Variable not found");

        let value = self.compile_expr(&node.expr.inner).unwrap();
        self.builder.build_store(ptr, value);
        value
    }

    fn compile_result(&mut self, node: &'ast ResultStatement) {
        unimplemented!()
    }

    fn compile_expr(&mut self, node: &'ast Expr) -> Option<BasicValueEnum<'ctx>> {
        match node {
            Expr::Assignment(assignment) => Some(self.compile_assignment(&assignment.inner)),
            Expr::Loop(loop_expr) => self.compile_loop(&loop_expr.inner),
            Expr::If(if_expr) => self.compile_if(&if_expr.inner),
            Expr::Block(block) => self.compile_block(&block.inner),
            Expr::Math(math) => self.compile_math(&math.inner),
        }
    }

    fn compile_math(&mut self, node: &'ast MathExpr) -> Option<BasicValueEnum<'ctx>> {
        match node {
            MathExpr::Binary(binary) => Some(self.compile_binary(&binary.inner)),
            MathExpr::Unary(unary) => Some(self.compile_unary(&unary.inner)),
            MathExpr::Primary(primary) => self.compile_primary(&primary.inner),
        }
    }

    fn compile_binary(&mut self, node: &'ast BinaryExpr) -> BasicValueEnum<'ctx> {
        let right_block = self.context.append_basic_block(self.main, "right");
        let merge_block = self.context.append_basic_block(self.main, "merge");
        let left = self.compile_math(&node.left.inner).unwrap();
        let left_end_block = self.builder.get_insert_block().unwrap();

        if node.operator.inner == BinaryOperator::And {
            self.builder.build_conditional_branch(left.into_int_value(), right_block, merge_block).unwrap();
        } else if node.operator.inner == BinaryOperator::Or {
            self.builder.build_conditional_branch(left.into_int_value(), merge_block, right_block).unwrap();
        } else {
            self.builder.build_unconditional_branch(right_block).unwrap();
        }

        self.builder.position_at_end(right_block);
        let right = self.compile_math(&node.right.inner).unwrap();
        let right_end_block = self.builder.get_insert_block().unwrap();

        let (left, right) = (left.into_int_value(), right.into_int_value());


        let eval: BasicValueEnum<'ctx> = match node.operator.inner {
            BinaryOperator::And => self.builder.build_and(left, right, "and").unwrap().into(),
            BinaryOperator::Or => self.builder.build_or(left, right, "or").unwrap().into(),
            BinaryOperator::Plus => self.builder.build_int_add(left, right, "add").unwrap().into(),
            BinaryOperator::Minus => self.builder.build_int_sub(left, right, "sub").unwrap().into(),
            BinaryOperator::Times => self.builder.build_int_mul(left, right, "mul").unwrap().into(),
            BinaryOperator::Divide => self.builder.build_int_signed_div(left, right, "div").unwrap().into(),
            BinaryOperator::Modulo => self.builder.build_int_signed_rem(left, right, "rem").unwrap().into(),
            BinaryOperator::BitwiseAnd => self.builder.build_and(left, right, "bitand").unwrap().into(),
            BinaryOperator::BitwiseOr => self.builder.build_or(left, right, "bitor").unwrap().into(),
            BinaryOperator::BitwiseXor => self.builder.build_xor(left, right, "bitxor").unwrap().into(),
            BinaryOperator::LeftShift => self.builder.build_left_shift(left, right, "shl").unwrap().into(),
            BinaryOperator::RightShift => self.builder.build_right_shift(left, right, true, "shr").unwrap().into(),
            BinaryOperator::Equal => self.builder.build_int_compare(IntPredicate::EQ, left, right, "eq").unwrap().into(),
            BinaryOperator::NotEqual => self.builder.build_int_compare(IntPredicate::NE, left, right, "ne").unwrap().into(),
            BinaryOperator::Less => self.builder.build_int_compare(IntPredicate::SLT, left, right, "lt").unwrap().into(),
            BinaryOperator::LessEqual => self.builder.build_int_compare(IntPredicate::SLE, left, right, "le").unwrap().into(),
            BinaryOperator::Greater => self.builder.build_int_compare(IntPredicate::SGT, left, right, "gt").unwrap().into(),
            BinaryOperator::GreaterEqual => self.builder.build_int_compare(IntPredicate::SGE, left, right, "ge").unwrap().into(),
        };
        self.builder.build_unconditional_branch(merge_block).unwrap();

        self.builder.position_at_end(merge_block);


        let phi = self.builder.build_phi(eval.get_type(), "phi").unwrap();

        if matches!(node.operator.inner, BinaryOperator::And | BinaryOperator::Or) {
            phi.add_incoming(&[(&left, left_end_block)]);
        } 
        phi.add_incoming(&[(&eval, right_end_block)]);

        phi.as_basic_value()
    }

    fn compile_unary(&mut self, node: &'ast UnaryExpr) -> BasicValueEnum<'ctx> {
        let expr = self.compile_math(&node.expr.inner).unwrap();
        let expr = expr.into_int_value();

        match node.operator.inner {
            UnaryOperator::BitwiseNot => self.builder.build_not(expr, "not").unwrap().into(),
            UnaryOperator::Negative => self.builder.build_int_neg(expr, "neg").unwrap().into(),
            UnaryOperator::Not => self.builder.build_int_compare(IntPredicate::EQ, expr, self.context.bool_type().const_int(0, false), "not").unwrap().into(),
            UnaryOperator::Deref => unimplemented!(),
        }
    }

    fn compile_primary(&mut self, node: &'ast PrimaryExpr) -> Option<BasicValueEnum<'ctx>> {
        match node {
            PrimaryExpr::Literal(literal) => Some(self.compile_literal(&literal.inner)),
            PrimaryExpr::Var(var) => Some(self.compile_var(&var.inner)),
            PrimaryExpr::Parens(expr) => self.compile_expr(&expr.inner),
        }
    }

    fn compile_literal(&mut self, node: &'ast LiteralExpr) -> BasicValueEnum<'ctx> {
        match *node.value {
            Literal::Int(value) => {
                self.context.i64_type().const_int(value as u64, false).into()
            },
            Literal::Double(value) => {
                self.context.f64_type().const_float(value).into()
            },
            Literal::Bool(value) => {
                self.context.bool_type().const_int(value as u64, false).into()
            },
            Literal::Char(value) => {
                self.context.i64_type().const_int(value as u64, false).into()
            },
            Literal::String(_) => {
                unimplemented!()
            }
        }
    }

    fn compile_loop(&mut self, node: &'ast LoopExpr) -> Option<BasicValueEnum<'ctx>> {
        if let Some(initial) = &node.initial {
            self.compile_node(&initial.inner);
        }

        let loop_condition_block = self.context.append_basic_block(self.main, "loop_condition");
        let loop_body_block = self.context.append_basic_block(self.main, "loop_body");
        let loop_end_block = self.context.append_basic_block(self.main, "loop_end");

        self.builder.build_unconditional_branch(loop_condition_block).unwrap();
        self.builder.position_at_end(loop_condition_block);
        
        if let Some(condition) = &node.condition {
            let condition_result = self.compile_expr(condition).unwrap().into_int_value();
            self.builder.build_conditional_branch(condition_result, loop_body_block, loop_end_block).unwrap();
        } else {
            self.builder.build_unconditional_branch(loop_body_block).unwrap();
        }

        self.builder.position_at_end(loop_body_block);
        self.compile_block(&node.body);
        
        if let Some(increment) = &node.increment {
            self.compile_node(increment);
        }

        self.builder.build_unconditional_branch(loop_condition_block).unwrap();
        self.builder.position_at_end(loop_end_block);
        
        None
    }

    fn compile_if(&mut self, node: &'ast IfExpr) -> Option<BasicValueEnum<'ctx>> {
        let condition = self.compile_expr(&node.condition.inner).unwrap();
        let true_block = self.context.append_basic_block(self.main, "if_true");
        let false_block = self.context.append_basic_block(self.main, "if_false");
        let merge_block = self.context.append_basic_block(self.main, "if_merge");

        self.builder.build_conditional_branch(condition.into_int_value(), true_block, false_block).unwrap();

        self.builder.position_at_end(true_block);
        self.compile_node(&node.success.inner);
        self.builder.build_unconditional_branch(merge_block).unwrap();

        self.builder.position_at_end(false_block);
        if let Some(fail) = &node.fail {
            self.compile_node(&fail.inner);
        }
        self.builder.build_unconditional_branch(merge_block).unwrap();

        self.builder.position_at_end(merge_block);

        None
    }

    fn compile_block(&mut self, node: &'ast BlockExpr) -> Option<BasicValueEnum<'ctx>> {
        for statement in &node.statements {
            self.compile_node(&statement.inner);
        }

        None
    }

    fn compile_print(&mut self, node: &'ast PrintExpr) {
        let value = self.compile_expr(&node.expr.inner).unwrap();
        // putchar takes an i32: widens i1/i8, narrows i64 (keeping the low byte that putchar prints)
        let value = self.builder.build_int_cast_sign_flag(value.into_int_value(), self.context.i32_type(), false, "to_i32").unwrap();
        self.builder.build_call(self.putchar, &[value.into()], "putchar").unwrap();
    }
}
