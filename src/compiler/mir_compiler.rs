// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// LLVM backend: translates MIR to LLVM IR.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::collections::HashMap;

use inkwell::AddressSpace;
use inkwell::FloatPredicate;
use inkwell::IntPredicate;
use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::BasicType;
use inkwell::types::BasicTypeEnum;
use inkwell::values::BasicValueEnum;
use inkwell::values::FunctionValue;
use inkwell::values::PointerValue;
use inkwell::values::ValueKind;

use crate::compiler::mir::BinaryOperator;
use crate::compiler::mir::Instruction;
use crate::compiler::mir::LiteralValue;
use crate::compiler::mir::MirBlockId;
use crate::compiler::mir::MirContext;
use crate::compiler::mir::MirType;
use crate::compiler::mir::MirValueId;
use crate::compiler::mir::UnaryOperator;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Where Jump and Exit go for a MIR block that is currently being emitted.
#[derive(Clone, Copy)]
struct Target<'ctx> {
    /// Jump (restart) branches here.
    header: BasicBlock<'ctx>,
    /// Exit branches here.
    exit: BasicBlock<'ctx>,
    /// The Block or Choice result's stack slot, which exits store to; None for the function body.
    slot: Option<PointerValue<'ctx>>,
}

#[derive(Clone)]
struct Function<'ctx> {
    fn_value: FunctionValue<'ctx>,
    entry: Option<BasicBlock<'ctx>>,
    body: Option<BasicBlock<'ctx>>,
    ret: Option<BasicBlock<'ctx>>,
}

pub struct MirCompiler<'a, 'ctx> {
    mir: &'a MirContext,
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    /// Stays at the end of the entry block, so every alloca lands there (mem2reg only promotes those).
    alloca_builder: Builder<'ctx>,
    functions: HashMap<String, Function<'ctx>>,
    values: HashMap<MirValueId, BasicValueEnum<'ctx>>,
    targets: HashMap<MirBlockId, Target<'ctx>>,
    current_fn: Option<Function<'ctx>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'a, 'ctx> MirCompiler<'a, 'ctx> {
    /// Translates `function` to LLVM IR and writes it to output.ll.
    pub fn compile(context: &'ctx Context, mir: &'a MirContext) {
        let module = context.create_module("my_module");
        // C's takes an int, but only looks at the low byte, and our chars are i8
        let putchar = module.add_function(
            "putchar",
            context
                .i32_type()
                .fn_type(&[context.i8_type().into()], false),
            None,
        );

        let mut functions = HashMap::new();
        functions.insert(
            "putchar".to_string(),
            Function { fn_value: putchar, entry: None, body: None, ret: None },
        );

        let mut compiler = Self {
            mir,
            context,
            module,
            builder: context.create_builder(),
            alloca_builder: context.create_builder(),
            functions,
            values: HashMap::new(),
            targets: HashMap::new(),
            current_fn: None,
        };

        for (fn_name, fn_item) in &mir.fns {
            let mut param_types = Vec::new();

            for param in &fn_item.args {
                param_types.push(
                    compiler
                        .llvm_type(compiler.mir.value(*param).ty)
                        .into(),
                );
            }

            let fn_type = if fn_item.ty == MirType::Void {
                compiler
                    .context
                    .void_type()
                    .fn_type(param_types.as_slice(), false)
            } else {
                compiler
                    .llvm_type(fn_item.ty)
                    .fn_type(param_types.as_slice(), false)
            };
            let fn_value = compiler
                .module
                .add_function(&fn_name, fn_type, None);
            let entry = compiler
                .context
                .append_basic_block(fn_value, "entry");
            let body = compiler
                .context
                .append_basic_block(fn_value, "body");
            let ret = compiler
                .context
                .append_basic_block(fn_value, "return");

            compiler.functions.insert(
                fn_name.clone(),
                Function {
                    fn_value,
                    entry: Some(entry),
                    body: Some(body),
                    ret: Some(ret),
                },
            );
        }

        for (fn_name, fn_item) in &mir.fns {
            let fn_struct = compiler
                .functions
                .get(fn_name)
                .unwrap()
                .clone();
            compiler.current_fn = Some(fn_struct.clone());
            compiler
                .alloca_builder
                .position_at_end(fn_struct.entry.unwrap());
            compiler
                .builder
                .position_at_end(fn_struct.body.unwrap());

            for (i, param) in fn_item.args.iter().enumerate() {
                let arg_ptr = compiler.alloca(mir.value(*param).ty, 1, "param");
                compiler
                    .builder
                    .build_store(
                        arg_ptr,
                        fn_struct
                            .fn_value
                            .get_nth_param(i as u32)
                            .unwrap(),
                    )
                    .unwrap();
                compiler
                    .values
                    .insert(*param, arg_ptr.into());
            }

            for alloc in &fn_item.allocs {
                let ptr = compiler.alloca(alloc.ty, alloc.array_len, "var");
                compiler
                    .values
                    .insert(alloc.result, ptr.into());
            }

            compiler.emit_block(
                fn_item.body,
                Target {
                    header: fn_struct.body.unwrap(),
                    exit: fn_struct.ret.unwrap(),
                    slot: None,
                },
            );
            compiler
                .builder
                .position_at_end(fn_struct.ret.unwrap());

            if fn_item.ty != MirType::Void {
                compiler
                    .builder
                    .build_return(Some(&compiler.value(fn_item.ret_val.unwrap())))
                    .unwrap();
            } else {
                compiler
                    .builder
                    .build_return(None)
                    .unwrap();
            }

            compiler
                .alloca_builder
                .build_unconditional_branch(fn_struct.body.unwrap())
                .unwrap();
        }

        compiler
            .module
            .print_to_file("build/output.ll")
            .expect("Failed to write LLVM IR to file");
    }

    fn ty(&self, id: MirValueId) -> MirType {
        self.mir.value(id).ty
    }

    fn llvm_type(&self, ty: MirType) -> BasicTypeEnum<'ctx> {
        match ty {
            MirType::I8 => self.context.i8_type().into(),
            MirType::I64 => self.context.i64_type().into(),
            MirType::I1 => self.context.bool_type().into(),
            MirType::F64 => self.context.f64_type().into(),
            MirType::Ptr => self
                .context
                .ptr_type(AddressSpace::default())
                .into(),
            MirType::Void => panic!("Void has no LLVM type"),
        }
    }

    /// The stack slot a Block or Choice's exits store `result` to; None if it is Void.
    fn result_slot(&self, result: MirValueId, name: &str) -> Option<PointerValue<'ctx>> {
        (self.ty(result) != MirType::Void).then(|| self.alloca(self.ty(result), 1, name))
    }

    fn alloca(&self, ty: MirType, array_len: u32, name: &str) -> PointerValue<'ctx> {
        if array_len > 1 {
            self.alloca_builder
                .build_alloca(self.llvm_type(ty).array_type(array_len), name)
                .unwrap()
        } else {
            self.alloca_builder
                .build_alloca(self.llvm_type(ty), name)
                .unwrap()
        }
    }

    fn value(&self, id: MirValueId) -> BasicValueEnum<'ctx> {
        *self
            .values
            .get(&id)
            .expect(&format!("MIR value {:?} used before it is defined", id).to_string())
    }

    fn new_block(&self, name: &str) -> BasicBlock<'ctx> {
        self.context.append_basic_block(
            self.current_fn
                .as_ref()
                .unwrap()
                .fn_value,
            name,
        )
    }

    fn is_terminated(&self) -> bool {
        self.builder
            .get_insert_block()
            .unwrap()
            .get_terminator()
            .is_some()
    }

    /// Emits `id` starting at `target.header`. Falling off the end exits it.
    fn emit_block(&mut self, id: MirBlockId, target: Target<'ctx>) {
        self.targets.insert(id, target);
        self.builder
            .position_at_end(target.header);
        self.emit_instructions(id);

        // falling off the end exits without storing: the result is undefined
        if !self.is_terminated() {
            self.builder
                .build_unconditional_branch(target.exit)
                .unwrap();
        }
        self.targets.remove(&id);
    }

    /// Emits `id`'s instructions where the builder is, without making it a block that can be exited.
    fn emit_instructions(&mut self, id: MirBlockId) {
        for instruction in &self.mir.block(id).instructions {
            self.emit_instruction(instruction);
        }
    }

    /// Branches to `dest` if `condition` holds (always, if None), then continues in a fresh block.
    fn emit_branch(&mut self, condition: Option<MirValueId>, dest: BasicBlock<'ctx>) {
        let continue_block = self.new_block("continue");
        match condition {
            Some(condition) => {
                let condition = self.value(condition).into_int_value();
                self.builder
                    .build_conditional_branch(condition, dest, continue_block)
                    .unwrap();
            }
            // nothing jumps to continue_block: it holds any (unreachable) instructions that follow
            None => {
                self.builder
                    .build_unconditional_branch(dest)
                    .unwrap();
            }
        }
        self.builder
            .position_at_end(continue_block);
    }

    /// Continues at `merge`, reading `result` from `slot` (if it has one) after every exit has stored to it.
    fn emit_result(
        &mut self,
        result: MirValueId,
        slot: Option<PointerValue<'ctx>>,
        merge: BasicBlock<'ctx>,
        name: &str,
    ) {
        self.builder.position_at_end(merge);
        if let Some(slot) = slot {
            let value = self
                .builder
                .build_load(self.llvm_type(self.ty(result)), slot, name)
                .unwrap();
            self.values.insert(result, value);
        }
    }

    fn emit_instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::Constant(constant) => {
                let value: BasicValueEnum<'ctx> = match constant.literal {
                    LiteralValue::I8(value) => self
                        .context
                        .i8_type()
                        .const_int(value as u64, false)
                        .into(),
                    LiteralValue::I64(value) => self
                        .context
                        .i64_type()
                        .const_int(value as u64, true)
                        .into(),
                    LiteralValue::F64(value) => self
                        .context
                        .f64_type()
                        .const_float(value)
                        .into(),
                    LiteralValue::I1(value) => self
                        .context
                        .bool_type()
                        .const_int(value as u64, false)
                        .into(),
                    LiteralValue::String(ref value) => self
                        .builder
                        .build_global_string_ptr(&value, "string")
                        .unwrap()
                        .as_pointer_value()
                        .into(),
                };
                self.values
                    .insert(constant.result, value);
            }

            Instruction::Binary(binary) => {
                let value = self.emit_binary(binary.operator, binary.left, binary.right);
                self.values.insert(binary.result, value);
            }

            Instruction::Call(call) => {
                let fn_value = self
                    .functions
                    .get(&call.fn_name)
                    .unwrap()
                    .fn_value;
                let mut args = Vec::new();

                for arg in &call.arguments {
                    args.push(self.value(*arg).into());
                }

                let value = self
                    .builder
                    .build_call(fn_value, args.as_slice(), "call")
                    .unwrap();

                match value.try_as_basic_value() {
                    ValueKind::Basic(basic_val) => self.values.insert(call.dest, basic_val),
                    _ => None,
                };
            }

            Instruction::Unary(unary) => {
                let operand = self.value(unary.operand);
                let value: BasicValueEnum<'ctx> = match (unary.operator, self.ty(unary.operand)) {
                    (UnaryOperator::Neg, MirType::F64) => self
                        .builder
                        .build_float_neg(operand.into_float_value(), "neg")
                        .unwrap()
                        .into(),
                    (UnaryOperator::Neg, _) => self
                        .builder
                        .build_int_neg(operand.into_int_value(), "neg")
                        .unwrap()
                        .into(),
                    // bitwise on I64, logical on I1
                    (UnaryOperator::Not, _) => self
                        .builder
                        .build_not(operand.into_int_value(), "not")
                        .unwrap()
                        .into(),
                };
                self.values.insert(unary.result, value);
            }

            Instruction::Load(load) => {
                let ty = self.llvm_type(self.ty(load.result));
                let ptr = self
                    .value(load.ptr)
                    .into_pointer_value();
                let value = self
                    .builder
                    .build_load(ty, ptr, "load")
                    .unwrap();
                self.values.insert(load.result, value);
            }

            Instruction::Store(store) => {
                let ptr = self
                    .value(store.ptr)
                    .into_pointer_value();
                self.builder
                    .build_store(ptr, self.value(store.value))
                    .unwrap();
            }

            Instruction::Block(block) => {
                let name = &self.mir.block(block.block).name;
                let slot = self.result_slot(block.result, &format!("{name}_result"));
                let header = self.new_block(name);
                let exit = self.new_block(&format!("{name}_exit"));

                self.builder
                    .build_unconditional_branch(header)
                    .unwrap();
                self.emit_block(block.block, Target { header, exit, slot });

                self.emit_result(block.result, slot, exit, name);
            }

            Instruction::Choice(choice) => {
                // exiting any arm leaves the Choice, storing to its result slot
                let slot = self.result_slot(choice.result, "choice_result");
                let merge = self.new_block("choice_merge");

                for arm in &choice.arms {
                    // reached only once every earlier arm's condition has failed
                    self.emit_instructions(arm.condition_block);

                    let body = self.new_block(&self.mir.block(arm.body).name);
                    let next = self.new_block("choice_next");
                    let condition = self
                        .value(arm.condition)
                        .into_int_value();
                    self.builder
                        .build_conditional_branch(condition, body, next)
                        .unwrap();

                    self.emit_block(arm.body, Target { header: body, exit: merge, slot });
                    self.builder.position_at_end(next);
                }

                // no arm's condition held
                match choice.otherwise {
                    Some(otherwise) => {
                        let header = self.builder.get_insert_block().unwrap();
                        self.emit_block(otherwise, Target { header, exit: merge, slot });
                    }
                    None => {
                        self.builder
                            .build_unconditional_branch(merge)
                            .unwrap();
                    }
                }

                self.emit_result(choice.result, slot, merge, "choice");
            }

            Instruction::Jump(jump) => {
                let header = self
                    .targets
                    .get(&jump.dest)
                    .expect("Jump target must enclose the jump")
                    .header;
                self.emit_branch(jump.condition, header);
            }

            Instruction::Exit(exit) => {
                let target = *self
                    .targets
                    .get(&exit.dest)
                    .expect("Exit target must enclose the exit");

                // storing before a conditional exit is harmless: if the exit isn't taken, the slot is only
                // read after a later exit overwrites it, or after falling off the end (undefined anyway)
                if let (Some(slot), Some(value)) = (target.slot, exit.value) {
                    println!("Storing return value into slot {:?}", slot);
                    self.builder
                        .build_store(slot, self.value(value))
                        .unwrap();
                } else {
                    println!("Skipping return value into slot {:?}", target.slot);
                }
                self.emit_branch(exit.condition, target.exit);
            }
        }
    }

    fn emit_binary(
        &self,
        operator: BinaryOperator,
        left: MirValueId,
        right: MirValueId,
    ) -> BasicValueEnum<'ctx> {
        let b = &self.builder;
        let (l, r) = (self.value(left), self.value(right));

        if self.ty(left) == MirType::F64 {
            let (l, r) = (l.into_float_value(), r.into_float_value());
            let compare = |predicate, name| {
                b.build_float_compare(predicate, l, r, name)
                    .unwrap()
                    .into()
            };
            return match operator {
                BinaryOperator::Add => b
                    .build_float_add(l, r, "fadd")
                    .unwrap()
                    .into(),
                BinaryOperator::Sub => b
                    .build_float_sub(l, r, "fsub")
                    .unwrap()
                    .into(),
                BinaryOperator::Mul => b
                    .build_float_mul(l, r, "fmul")
                    .unwrap()
                    .into(),
                BinaryOperator::Div => b
                    .build_float_div(l, r, "fdiv")
                    .unwrap()
                    .into(),
                BinaryOperator::Rem => b
                    .build_float_rem(l, r, "frem")
                    .unwrap()
                    .into(),
                BinaryOperator::Eq => compare(FloatPredicate::OEQ, "feq"),
                BinaryOperator::Ne => compare(FloatPredicate::ONE, "fne"),
                BinaryOperator::Lt => compare(FloatPredicate::OLT, "flt"),
                BinaryOperator::Le => compare(FloatPredicate::OLE, "fle"),
                BinaryOperator::Gt => compare(FloatPredicate::OGT, "fgt"),
                BinaryOperator::Ge => compare(FloatPredicate::OGE, "fge"),
                BinaryOperator::BitAnd
                | BinaryOperator::BitOr
                | BinaryOperator::BitXor
                | BinaryOperator::Shl
                | BinaryOperator::Shr => {
                    panic!("{operator:?} is not defined on F64")
                }
            };
        }

        if self.ty(left) == MirType::Ptr {
            return unsafe {
                b.build_gep(
                    self.context.i8_type(),
                    l.into_pointer_value(),
                    &[r.into_int_value()],
                    "ptr_arithmetic",
                )
                .unwrap()
                .into()
            };
        }

        let (l, r) = (l.into_int_value(), r.into_int_value());
        let compare = |predicate, name| {
            b.build_int_compare(predicate, l, r, name)
                .unwrap()
                .into()
        };
        match operator {
            BinaryOperator::Add => b
                .build_int_add(l, r, "add")
                .unwrap()
                .into(),
            BinaryOperator::Sub => b
                .build_int_sub(l, r, "sub")
                .unwrap()
                .into(),
            BinaryOperator::Mul => b
                .build_int_mul(l, r, "mul")
                .unwrap()
                .into(),
            BinaryOperator::Div => b
                .build_int_signed_div(l, r, "div")
                .unwrap()
                .into(),
            BinaryOperator::Rem => b
                .build_int_signed_rem(l, r, "rem")
                .unwrap()
                .into(),
            BinaryOperator::BitAnd => b.build_and(l, r, "and").unwrap().into(),
            BinaryOperator::BitOr => b.build_or(l, r, "or").unwrap().into(),
            BinaryOperator::BitXor => b.build_xor(l, r, "xor").unwrap().into(),
            BinaryOperator::Shl => b
                .build_left_shift(l, r, "shl")
                .unwrap()
                .into(),
            BinaryOperator::Shr => b
                .build_right_shift(l, r, true, "shr")
                .unwrap()
                .into(),
            BinaryOperator::Eq => compare(IntPredicate::EQ, "eq"),
            BinaryOperator::Ne => compare(IntPredicate::NE, "ne"),
            BinaryOperator::Lt => compare(IntPredicate::SLT, "lt"),
            BinaryOperator::Le => compare(IntPredicate::SLE, "le"),
            BinaryOperator::Gt => compare(IntPredicate::SGT, "gt"),
            BinaryOperator::Ge => compare(IntPredicate::SGE, "ge"),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
