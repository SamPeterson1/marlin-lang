// =============================================================================
// Copyright (C) 2027 Sam Peterson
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
use std::collections::HashSet;

use inkwell::AddressSpace;
use inkwell::FloatPredicate;
use inkwell::IntPredicate;
use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::intrinsics::Intrinsic;
use inkwell::module::Linkage;
use inkwell::module::Module;
use inkwell::types::BasicType as _;
use inkwell::types::BasicTypeEnum;
use inkwell::values::BasicValueEnum;
use inkwell::values::FunctionValue;
use inkwell::values::PointerValue;
use marlin_frontend::ast::BasicType;
use marlin_frontend::compiler::mir::BinaryOperator;
use marlin_frontend::compiler::mir::BlockTerminator;
use marlin_frontend::compiler::mir::Instruction;
use marlin_frontend::compiler::mir::Literal;
use marlin_frontend::compiler::mir::MirBlockId;
use marlin_frontend::compiler::mir::MirContext;
use marlin_frontend::compiler::mir::MirFunction;
use marlin_frontend::compiler::mir::MirLValueId;
use marlin_frontend::compiler::mir::MirRValueId;
use marlin_frontend::compiler::mir::UnaryOperator;
use marlin_frontend::compiler::types::ResolvedType;
use marlin_frontend::compiler::types::Ty;

use crate::struct_fields::ordered_fields;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Translates MIR to LLVM IR.
pub struct MirCompiler<'a, 'ctx> {
    mir: &'a MirContext,
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    functions: HashMap<String, FunctionValue<'ctx>>,
    /// Where each lvalue is in memory.
    lvalues: HashMap<MirLValueId, PointerValue<'ctx>>,
    rvalues: HashMap<MirRValueId, BasicValueEnum<'ctx>>,
    /// The LLVM block of each MIR block that has been reached so far.
    blocks: HashMap<MirBlockId, BasicBlock<'ctx>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'a, 'ctx> MirCompiler<'a, 'ctx> {
    /// Translates every function to LLVM IR, and writes it to build/output.ll.
    ///
    /// # Arguments
    /// - `context`: the LLVM context to use.
    /// - `mir`: the functions.
    ///
    /// # Panics
    /// If the file can't be written, or LLVM rejects the IR.
    ///
    /// # Examples
    /// ```ignore
    /// MirCompiler::compile(&Context::create(), ctx.mir_context);
    /// ```
    pub fn compile(context: &'ctx Context, mir: &'a MirContext) {
        let module = context.create_module("my_module");
        // C's takes an int, but only looks at the low byte, and ours takes a u8
        let putchar = module.add_function(
            "putchar",
            context
                .i32_type()
                .fn_type(&[context.i8_type().into()], false),
            None,
        );

        let getchar = module.add_function("getchar", context.i32_type().fn_type(&[], false), None);

        let open = module.add_function(
            "open",
            context.i32_type().fn_type(
                &[
                    context
                        .ptr_type(AddressSpace::default())
                        .into(),
                    context.i32_type().into(),
                    context.i32_type().into(),
                ],
                false,
            ),
            None,
        );

        let read = module.add_function(
            "read",
            context.i64_type().fn_type(
                &[
                    context.i32_type().into(),
                    context
                        .ptr_type(AddressSpace::default())
                        .into(),
                    context.i64_type().into(),
                ],
                false,
            ),
            None,
        );

        let write = module.add_function(
            "write",
            context.i64_type().fn_type(
                &[
                    context.i32_type().into(),
                    context
                        .ptr_type(AddressSpace::default())
                        .into(),
                    context.i64_type().into(),
                ],
                false,
            ),
            None,
        );

        let close = module.add_function(
            "close",
            context
                .i32_type()
                .fn_type(&[context.i32_type().into()], false),
            None,
        );

        let malloc = module.add_function(
            "malloc",
            context
                .ptr_type(AddressSpace::default())
                .fn_type(&[context.i64_type().into()], false),
            None,
        );

        let free = module.add_function(
            "free",
            context.void_type().fn_type(
                &[context
                    .ptr_type(AddressSpace::default())
                    .into()],
                false,
            ),
            None,
        );

        let mut compiler = Self {
            mir,
            context,
            module,
            builder: context.create_builder(),
            functions: HashMap::from([
                ("putchar".to_string(), putchar),
                ("getchar".to_string(), getchar),
                ("open".to_string(), open),
                ("read".to_string(), read),
                ("write".to_string(), write),
                ("close".to_string(), close),
                ("malloc".to_string(), malloc),
                ("free".to_string(), free),
            ]),
            lvalues: HashMap::new(),
            rvalues: HashMap::new(),
            blocks: HashMap::new(),
        };

        // in order of name, so that the same program always gives the same output
        let fns = mir.fns();
        let mut fns: Vec<_> = fns.iter().collect();
        fns.sort_by_key(|(fn_name, _)| *fn_name);

        // all of them are declared first, so that they can call each other
        for (fn_name, function) in &fns {
            let param_types: Vec<_> = function
                .args
                .iter()
                .map(|arg| {
                    compiler
                        .llvm_type(mir.lvalue(*arg).ty)
                        .into()
                })
                .collect();
            let fn_type = compiler
                .llvm_type(function.ret_ty)
                .fn_type(&param_types, false);
            // only main is visible to libc, so that no other name can replace one of its functions
            let linkage = (*fn_name != "main").then_some(Linkage::Internal);
            let fn_value = compiler
                .module
                .add_function(fn_name, fn_type, linkage);
            compiler
                .functions
                .insert(fn_name.to_string(), fn_value);
        }
        for (fn_name, function) in &fns {
            compiler.emit_function(compiler.functions[*fn_name], function);
        }

        compiler
            .module
            .print_to_file("build/output.ll")
            .expect("Failed to write LLVM IR to file");
        compiler
            .module
            .verify()
            .expect("LLVM rejected build/output.ll");
    }

    /// Gets the LLVM type that holds a type. Void is an empty struct, so that it can be used like any other
    /// type.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Panics
    /// If `ty` is a slice, which has no size.
    ///
    /// # Examples
    /// ```ignore
    /// self.llvm_type(u32_ty); // i32
    /// ```
    fn llvm_type(&self, ty: Ty) -> BasicTypeEnum<'ctx> {
        match &*ty {
            ResolvedType::Basic(BasicType::I32 | BasicType::U32) => self.context.i32_type().into(),
            ResolvedType::Basic(BasicType::I64 | BasicType::U64) => self.context.i64_type().into(),
            ResolvedType::Basic(BasicType::F32) => self.context.f32_type().into(),
            ResolvedType::Basic(BasicType::F64) => self.context.f64_type().into(),
            ResolvedType::Basic(BasicType::Boolean) => self.context.bool_type().into(),
            ResolvedType::Basic(BasicType::I8 | BasicType::U8) => self.context.i8_type().into(),
            ResolvedType::Basic(BasicType::Void) => self
                .context
                .struct_type(&[], false)
                .into(),
            ResolvedType::Ptr(_) => self
                .context
                .ptr_type(AddressSpace::default())
                .into(),
            ResolvedType::Array(array) => self
                .llvm_type(array.ty)
                .array_type(u32::try_from(array.size).expect("array is too long"))
                .into(),
            ResolvedType::Slice(_) => {
                panic!("a slice has no size, so it can only be used through a pointer")
            }
            ResolvedType::Struct(struct_ty) => {
                let fields: Vec<_> = ordered_fields(struct_ty)
                    .into_iter()
                    .map(|(_, ty)| self.llvm_type(ty))
                    .collect();
                self.context
                    .struct_type(&fields, false)
                    .into()
            }
        }
    }

    /// Gets the index of a field in the LLVM type of its struct.
    ///
    /// # Arguments
    /// - `ty`: the type of the struct.
    /// - `field_name`: the field.
    ///
    /// # Panics
    /// If `ty` is not a struct with that field.
    ///
    /// # Examples
    /// ```ignore
    /// Self::field_index(struct_ty, "b"); // for `struct S { b: u8, a: i64 }`, 1
    /// ```
    fn field_index(ty: Ty, field_name: &str) -> u32 {
        let ResolvedType::Struct(struct_ty) = &*ty else {
            panic!("{ty:?} is not a struct");
        };
        ordered_fields(struct_ty)
            .iter()
            .position(|(name, _)| *name == field_name)
            .expect("checked by the type checker") as u32
    }

    /// Gets the address of an lvalue.
    ///
    /// # Arguments
    /// - `id`: the lvalue.
    ///
    /// # Panics
    /// If no instruction has defined it yet.
    ///
    /// # Examples
    /// ```ignore
    /// let address = self.address(load.lvalue);
    /// ```
    fn address(&self, id: MirLValueId) -> PointerValue<'ctx> {
        *self
            .lvalues
            .get(&id)
            .unwrap_or_else(|| panic!("MIR lvalue {id:?} used before it is defined"))
    }

    /// Gets the LLVM value of an rvalue.
    ///
    /// # Arguments
    /// - `id`: the rvalue.
    ///
    /// # Panics
    /// If no instruction has defined it yet.
    ///
    /// # Examples
    /// ```ignore
    /// let value = self.value(store.value);
    /// ```
    fn value(&self, id: MirRValueId) -> BasicValueEnum<'ctx> {
        *self
            .rvalues
            .get(&id)
            .unwrap_or_else(|| panic!("MIR rvalue {id:?} used before it is defined"))
    }

    /// Gets the LLVM block of a MIR block, which is made the first time.
    ///
    /// # Arguments
    /// - `fn_value`: the function the block is in.
    /// - `id`: the MIR block.
    ///
    /// # Examples
    /// ```ignore
    /// let dest = self.block(fn_value, jump.dest);
    /// ```
    fn block(&mut self, fn_value: FunctionValue<'ctx>, id: MirBlockId) -> BasicBlock<'ctx> {
        *self
            .blocks
            .entry(id)
            .or_insert_with(|| {
                self.context
                    .append_basic_block(fn_value, "")
            })
    }

    /// Emits a function's body.
    ///
    /// # Arguments
    /// - `fn_value`: the function, which has no blocks yet.
    /// - `function`: its MIR.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_function(self.functions["main"], &mir.fns()["main"]);
    /// ```
    fn emit_function(&mut self, fn_value: FunctionValue<'ctx>, function: &MirFunction) {
        // every alloca is in the entry block, because mem2reg only promotes those
        let entry = self
            .context
            .append_basic_block(fn_value, "");
        self.builder.position_at_end(entry);
        for id in function
            .args
            .iter()
            .chain(&function.variables)
        {
            let ty = self.llvm_type(self.mir.lvalue(*id).ty);
            let ptr = self
                .builder
                .build_alloca(ty, "")
                .unwrap();
            self.lvalues.insert(*id, ptr);
        }
        for (arg, param) in function
            .args
            .iter()
            .zip(fn_value.get_param_iter())
        {
            self.builder
                .build_store(self.address(*arg), param)
                .unwrap();
        }
        let body = self.block(fn_value, function.body);
        self.builder
            .build_unconditional_branch(body)
            .unwrap();

        // following the jumps reaches a value's definition before its uses, and skips blocks that never run
        let mir = self.mir;
        let mut emitted = HashSet::new();
        let mut pending = vec![function.body];
        while let Some(id) = pending.pop() {
            if !emitted.insert(id) {
                continue;
            }
            let llvm_block = self.block(fn_value, id);
            self.builder.position_at_end(llvm_block);

            let block = mir.block(id);
            for instruction in &block.instructions {
                self.emit_instruction(instruction);
            }

            match &block.terminator {
                BlockTerminator::Jump(jump) => {
                    let dest = self.block(fn_value, jump.dest);
                    self.builder
                        .build_unconditional_branch(dest)
                        .unwrap();
                    pending.push(jump.dest);
                }
                BlockTerminator::Branch(branch) => {
                    let condition = self
                        .value(branch.condition)
                        .into_int_value();
                    let then = self.block(fn_value, branch.then);
                    let otherwise = self.block(fn_value, branch.otherwise);
                    self.builder
                        .build_conditional_branch(condition, then, otherwise)
                        .unwrap();
                    pending.extend([branch.otherwise, branch.then]);
                }
                BlockTerminator::Return(ret) => {
                    self.builder
                        .build_return(Some(&self.value(ret.value)))
                        .unwrap();
                }
            }
        }
    }

    /// Emits an instruction at the end of the current block.
    ///
    /// # Arguments
    /// - `instruction`: the instruction, whose operands are already defined.
    ///
    /// # Examples
    /// ```ignore
    /// for instruction in &block.instructions {
    ///     self.emit_instruction(instruction);
    /// }
    /// ```
    fn emit_instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::Constant(constant) => {
                let value = match &constant.literal {
                    Literal::Int(value, _) => self
                        .llvm_type(self.mir.rvalue(constant.result).ty)
                        .into_int_type()
                        .const_int(*value, false)
                        .into(),
                    Literal::Float(value, _) => self
                        .llvm_type(self.mir.rvalue(constant.result).ty)
                        .into_float_type()
                        .const_float(**value)
                        .into(),
                    Literal::Bool(value) => self
                        .context
                        .bool_type()
                        .const_int(*value as u64, false)
                        .into(),
                    Literal::String(value) => {
                        // the terminating 0 is added here
                        let string = self
                            .context
                            .const_string(value.as_bytes(), true);
                        let global = self
                            .module
                            .add_global(string.get_type(), None, "");
                        global.set_initializer(&string);
                        global.set_constant(true);
                        global.set_linkage(Linkage::Private);
                        global.as_pointer_value().into()
                    }
                    Literal::Struct(struct_literal) => {
                        let ty = self.mir.rvalue(constant.result).ty;
                        let mut value = self
                            .llvm_type(ty)
                            .into_struct_type()
                            .get_undef();
                        for (field_name, field) in &struct_literal.fields {
                            value = self
                                .builder
                                .build_insert_value(
                                    value,
                                    self.value(*field),
                                    Self::field_index(ty, field_name),
                                    "",
                                )
                                .unwrap()
                                .into_struct_value();
                        }
                        value.into()
                    }
                };
                self.rvalues
                    .insert(constant.result, value);
            }

            Instruction::Binary(binary) => {
                let value = self.emit_binary(binary.operator, binary.left, binary.right);
                self.rvalues
                    .insert(binary.result, value);
            }

            Instruction::Unary(unary) => {
                let operand = self.value(unary.operand);
                let value = match unary.operator {
                    UnaryOperator::Neg
                        if self
                            .mir
                            .rvalue(unary.operand)
                            .ty
                            .is_float() =>
                    {
                        self.builder
                            .build_float_neg(operand.into_float_value(), "")
                            .unwrap()
                            .into()
                    }
                    UnaryOperator::Neg => self
                        .builder
                        .build_int_neg(operand.into_int_value(), "")
                        .unwrap()
                        .into(),
                    // logical on a bool, bitwise on the rest
                    UnaryOperator::Not => self
                        .builder
                        .build_not(operand.into_int_value(), "")
                        .unwrap()
                        .into(),
                };
                self.rvalues.insert(unary.result, value);
            }

            Instruction::Call(call) => {
                let args: Vec<_> = call
                    .arguments
                    .iter()
                    .map(|arg| self.value(*arg).into())
                    .collect();
                let returned = self
                    .builder
                    .build_call(self.functions[&call.fn_name], &args, "")
                    .unwrap();

                let ret_ty = self.mir.rvalue(call.dest).ty;
                let value = if let ResolvedType::Basic(BasicType::Void) = &*ret_ty {
                    // C's putchar returns an int, but ours returns void
                    self.llvm_type(ret_ty).const_zero()
                } else {
                    returned
                        .try_as_basic_value()
                        .unwrap_basic()
                };
                self.rvalues.insert(call.dest, value);
            }

            Instruction::Cast(cast) => {
                let value = self.emit_cast(cast.operand, self.mir.rvalue(cast.result).ty);
                self.rvalues.insert(cast.result, value);
            }

            Instruction::Load(load) => {
                let ty = self.llvm_type(self.mir.lvalue(load.lvalue).ty);
                let value = self
                    .builder
                    .build_load(ty, self.address(load.lvalue), "")
                    .unwrap();
                self.rvalues.insert(load.result, value);
            }

            Instruction::Store(store) => {
                self.builder
                    .build_store(self.address(store.lvalue), self.value(store.value))
                    .unwrap();
            }

            Instruction::AddressOf(address_of) => {
                let address = self.address(address_of.lvalue);
                self.rvalues
                    .insert(address_of.result, address.into());
            }

            Instruction::Deref(deref) => {
                let ptr = self
                    .value(deref.ptr)
                    .into_pointer_value();
                self.lvalues.insert(deref.result, ptr);
            }

            Instruction::Index(index) => {
                let element_ty = self.llvm_type(self.mir.lvalue(index.result).ty);
                // LLVM would extend an i32 as a signed number
                let element_index = self
                    .builder
                    .build_int_cast_sign_flag(
                        self.value(index.index).into_int_value(),
                        self.context.i64_type(),
                        !self
                            .mir
                            .rvalue(index.index)
                            .ty
                            .is_unsigned(),
                        "",
                    )
                    .unwrap();
                let element = unsafe {
                    self.builder
                        .build_gep(element_ty, self.address(index.array), &[element_index], "")
                        .unwrap()
                };
                self.lvalues
                    .insert(index.result, element);
            }

            Instruction::Field(field) => {
                let ty = self.mir.lvalue(field.value).ty;
                let address = self
                    .builder
                    .build_struct_gep(
                        self.llvm_type(ty),
                        self.address(field.value),
                        Self::field_index(ty, &field.field_name),
                        "",
                    )
                    .unwrap();
                self.lvalues
                    .insert(field.result, address);
            }
        }
    }

    /// Emits a cast at the end of the current block.
    ///
    /// # Arguments
    /// - `operand`: the value to cast.
    /// - `ty`: the type to cast it to.
    ///
    /// # Returns
    /// The value as a `ty`. An integer is extended according to its own type's sign, or loses its high bits. A
    /// float is rounded toward zero, and to the nearest integer if it does not fit.
    ///
    /// # Examples
    /// ```ignore
    /// let code = self.emit_cast(letter, i64_ty);
    /// ```
    fn emit_cast(&self, operand: MirRValueId, ty: Ty) -> BasicValueEnum<'ctx> {
        let value = self.value(operand);
        let is_signed = !self
            .mir
            .rvalue(operand)
            .ty
            .is_unsigned();
        match (value, self.llvm_type(ty)) {
            // every pointer is the same type to LLVM, and a pointer to a slice does not hold its length
            (BasicValueEnum::PointerValue(_), BasicTypeEnum::PointerType(_)) => value,
            (BasicValueEnum::FloatValue(float), BasicTypeEnum::FloatType(ty)) => self
                .builder
                .build_float_cast(float, ty, "")
                .unwrap()
                .into(),

            (BasicValueEnum::PointerValue(pointer), BasicTypeEnum::IntType(ty)) => self
                .builder
                .build_ptr_to_int(pointer, ty, "")
                .unwrap()
                .into(),
            (BasicValueEnum::IntValue(int), BasicTypeEnum::PointerType(ty)) => {
                // LLVM would extend an i32 as an unsigned number
                let address = self
                    .builder
                    .build_int_cast_sign_flag(int, self.context.i64_type(), is_signed, "")
                    .unwrap();
                self.builder
                    .build_int_to_ptr(address, ty, "")
                    .unwrap()
                    .into()
            }
            (BasicValueEnum::IntValue(int), BasicTypeEnum::IntType(ty)) => self
                .builder
                .build_int_cast_sign_flag(int, ty, is_signed, "")
                .unwrap()
                .into(),
            (BasicValueEnum::IntValue(int), BasicTypeEnum::FloatType(ty)) if is_signed => self
                .builder
                .build_signed_int_to_float(int, ty, "")
                .unwrap()
                .into(),
            (BasicValueEnum::IntValue(int), BasicTypeEnum::FloatType(ty)) => self
                .builder
                .build_unsigned_int_to_float(int, ty, "")
                .unwrap()
                .into(),
            (BasicValueEnum::FloatValue(float), BasicTypeEnum::IntType(int_ty)) => {
                // fptosi and fptoui would be undefined for a float that does not fit
                let convert = if ty.is_unsigned() {
                    "llvm.fptoui.sat"
                } else {
                    "llvm.fptosi.sat"
                };
                let convert = Intrinsic::find(convert)
                    .unwrap()
                    .get_declaration(&self.module, &[int_ty.into(), float.get_type().into()])
                    .unwrap();
                self.builder
                    .build_call(convert, &[float.into()], "")
                    .unwrap()
                    .try_as_basic_value()
                    .unwrap_basic()
            }
            _ => unreachable!("checked by the type checker"),
        }
    }

    /// Emits a binary operation at the end of the current block.
    ///
    /// # Arguments
    /// - `operator`: the operator.
    /// - `left`: the left operand.
    /// - `right`: the right operand.
    ///
    /// # Returns
    /// The result.
    ///
    /// # Panics
    /// If `operator` is bitwise and the operands are floats.
    ///
    /// # Examples
    /// ```ignore
    /// let sum = self.emit_binary(BinaryOperator::Add, left, right);
    /// ```
    fn emit_binary(
        &self,
        operator: BinaryOperator,
        left: MirRValueId,
        right: MirRValueId,
    ) -> BasicValueEnum<'ctx> {
        let b = &self.builder;
        let (l, r) = (self.value(left), self.value(right));

        if self.mir.rvalue(left).ty.is_float() {
            let (l, r) = (l.into_float_value(), r.into_float_value());
            let compare = |predicate| {
                b.build_float_compare(predicate, l, r, "")
                    .unwrap()
                    .into()
            };
            return match operator {
                BinaryOperator::Add => b
                    .build_float_add(l, r, "")
                    .unwrap()
                    .into(),
                BinaryOperator::Sub => b
                    .build_float_sub(l, r, "")
                    .unwrap()
                    .into(),
                BinaryOperator::Mul => b
                    .build_float_mul(l, r, "")
                    .unwrap()
                    .into(),
                BinaryOperator::Div => b
                    .build_float_div(l, r, "")
                    .unwrap()
                    .into(),
                BinaryOperator::Rem => b
                    .build_float_rem(l, r, "")
                    .unwrap()
                    .into(),
                BinaryOperator::Eq => compare(FloatPredicate::OEQ),
                BinaryOperator::Ne => compare(FloatPredicate::ONE),
                BinaryOperator::Lt => compare(FloatPredicate::OLT),
                BinaryOperator::Le => compare(FloatPredicate::OLE),
                BinaryOperator::Gt => compare(FloatPredicate::OGT),
                BinaryOperator::Ge => compare(FloatPredicate::OGE),
                BinaryOperator::BitAnd
                | BinaryOperator::BitOr
                | BinaryOperator::BitXor
                | BinaryOperator::Shl
                | BinaryOperator::Shr => {
                    panic!("{operator:?} is not defined on floats")
                }
            };
        }

        let is_unsigned = self.mir.rvalue(left).ty.is_unsigned();
        let (l, r) = (l.into_int_value(), r.into_int_value());
        let compare = |predicate| {
            b.build_int_compare(predicate, l, r, "")
                .unwrap()
                .into()
        };
        match operator {
            BinaryOperator::Add => b
                .build_int_add(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Sub => b
                .build_int_sub(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Mul => b
                .build_int_mul(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Div if is_unsigned => b
                .build_int_unsigned_div(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Div => b
                .build_int_signed_div(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Rem if is_unsigned => b
                .build_int_unsigned_rem(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Rem => b
                .build_int_signed_rem(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::BitAnd => b.build_and(l, r, "").unwrap().into(),
            BinaryOperator::BitOr => b.build_or(l, r, "").unwrap().into(),
            BinaryOperator::BitXor => b.build_xor(l, r, "").unwrap().into(),
            BinaryOperator::Shl => b
                .build_left_shift(l, r, "")
                .unwrap()
                .into(),
            BinaryOperator::Shr => b
                .build_right_shift(l, r, !is_unsigned, "")
                .unwrap()
                .into(),
            BinaryOperator::Eq => compare(IntPredicate::EQ),
            BinaryOperator::Ne => compare(IntPredicate::NE),
            BinaryOperator::Lt if is_unsigned => compare(IntPredicate::ULT),
            BinaryOperator::Lt => compare(IntPredicate::SLT),
            BinaryOperator::Le if is_unsigned => compare(IntPredicate::ULE),
            BinaryOperator::Le => compare(IntPredicate::SLE),
            BinaryOperator::Gt if is_unsigned => compare(IntPredicate::UGT),
            BinaryOperator::Gt => compare(IntPredicate::SGT),
            BinaryOperator::Ge if is_unsigned => compare(IntPredicate::UGE),
            BinaryOperator::Ge => compare(IntPredicate::SGE),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
