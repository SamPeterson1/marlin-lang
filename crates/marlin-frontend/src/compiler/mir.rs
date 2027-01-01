// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// MIR, the intermediate representation that the backends compile.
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

use std::cell::Ref;
use std::cell::RefCell;
use std::cell::RefMut;
use std::collections::HashMap;
use std::hash::Hash;

use ordered_float::NotNan;

use crate::compiler::types::ResolvedType;
use crate::compiler::types::Ty;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirLValueId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirRValueId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirBlockId(usize);

#[derive(Clone, Copy)]
pub struct MirValue {
    pub ty: Ty,
}

pub struct JumpInstruction {
    pub dest: MirBlockId,
}

pub struct BranchInstruction {
    pub condition: MirRValueId,
    pub then: MirBlockId,
    pub otherwise: MirBlockId,
}

pub struct BinaryInstruction {
    pub left: MirRValueId,
    pub right: MirRValueId,
    pub result: MirRValueId,
    pub operator: BinaryOperator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

pub struct UnaryInstruction {
    pub operand: MirRValueId,
    pub result: MirRValueId,
    pub operator: UnaryOperator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOperator {
    Neg,
    Not,
}

pub struct DerefInstruction {
    pub ptr: MirRValueId,
    pub result: MirLValueId,
}

pub struct IndexInstruction {
    pub array: MirLValueId,
    pub index: MirRValueId,
    pub result: MirLValueId,
}

pub struct AddressOfInstruction {
    pub lvalue: MirLValueId,
    pub result: MirRValueId,
}

pub struct CastInstruction {
    pub operand: MirRValueId,
    pub result: MirRValueId,
}

pub struct LoadInstruction {
    pub lvalue: MirLValueId,
    pub result: MirRValueId,
}

pub struct StoreInstruction {
    pub lvalue: MirLValueId,
    pub value: MirRValueId,
}

#[derive(Clone)]
pub enum Literal {
    Struct(StructLiteral),
    Int(u64, IntSuffix),
    Float(NotNan<f64>, FloatSuffix),
    Bool(bool),
    String(String),
}

#[derive(Clone)]
pub struct StructLiteral {
    pub fields: Vec<(String, MirRValueId)>,
}

pub struct ConstantInstruction {
    pub literal: Literal,
    pub result: MirRValueId,
}

pub struct FieldInstruction {
    pub value: MirLValueId,
    pub result: MirLValueId,
    pub field_name: String,
}

pub struct CallInstruction {
    pub fn_name: String,
    pub arguments: Vec<MirRValueId>,
    pub dest: MirRValueId,
}

pub struct ReturnInstruction {
    pub value: MirRValueId,
}

pub enum Instruction {
    Store(StoreInstruction),
    Deref(DerefInstruction),
    Index(IndexInstruction),
    Field(FieldInstruction),
    AddressOf(AddressOfInstruction),
    Cast(CastInstruction),
    Call(CallInstruction),
    Binary(BinaryInstruction),
    Unary(UnaryInstruction),
    Load(LoadInstruction),
    Constant(ConstantInstruction),
}

pub struct MirFunction {
    pub variables: Vec<MirLValueId>,
    pub args: Vec<MirLValueId>,
    pub body: MirBlockId,
    pub ret_ty: Ty,
}

pub struct MirContext {
    inner: RefCell<MirContextInner>,
}

struct MirContextInner {
    blocks: Vec<Option<MirBlock>>,
    lvalues: Vec<MirValue>,
    rvalues: Vec<MirValue>,
    pub fns: HashMap<String, MirFunction>,
}

pub struct MirBlock {
    pub instructions: Vec<Instruction>,
    pub terminator: BlockTerminator,
}

pub enum BlockTerminator {
    Jump(JumpInstruction),
    Branch(BranchInstruction),
    Return(ReturnInstruction),
}

/// Builds one block, and then the ones that are chained after it.
pub struct MirBlockBuilder<'ctx, T> {
    ctx: &'ctx MirContext,
    /// The block being built.
    id: MirBlockId,
    instructions: Vec<Instruction>,
    /// The builder for the next chained block, or `()` if there are none.
    next: T,
}

/// A function that is still being built.
pub struct MirFunctionBuilder<'ctx> {
    ctx: &'ctx MirContext,
    /// The block the function starts in.
    entry: MirBlockId,
    args: Vec<MirLValueId>,
    variables: Vec<MirLValueId>,
    ret_ty: Ty,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'ctx, T> MirBlockBuilder<'ctx, T> {
    /// Adds a block to build directly after the current one, before any that were already chained. So
    /// blocks are chained in the reverse of the order they are built in.
    ///
    /// # Returns
    /// The builder, which now has to finish one more block, and the new block's id. The builder stays on
    /// the current block.
    ///
    /// # Examples
    /// ```ignore
    /// // if condition { ... }
    /// let (builder, after) = builder.chain();
    /// let (builder, then) = builder.chain();
    /// let builder = builder.finish(BlockTerminator::branch(condition, then, after));
    /// // ... builds in `then`
    /// let builder = builder.finish(BlockTerminator::jump(after));
    /// // ... builds in `after`
    /// ```
    pub fn chain(self) -> (MirBlockBuilder<'ctx, MirBlockBuilder<'ctx, T>>, MirBlockId) {
        let id = self.ctx.new_block_id();
        let next = MirBlockBuilder { ctx: self.ctx, id, instructions: vec![], next: self.next };
        let builder = MirBlockBuilder {
            ctx: self.ctx,
            id: self.id,
            instructions: self.instructions,
            next,
        };

        (builder, id)
    }

    /// Builds with a builder that has no chained blocks, whatever this one has. Functions that call
    /// themselves need this, because their argument can't be a longer chain each time.
    ///
    /// # Arguments
    /// - `f`: gets the builder, and returns it with a value. It may return it on a different block, in
    ///   which case this builder continues there.
    ///
    /// # Returns
    /// The builder, with the same blocks chained as before, and the value from `f`.
    ///
    /// # Examples
    /// ```ignore
    /// let (builder, value) = builder.with_inner(|builder| compile_expr(builder, expr));
    /// ```
    pub fn with_inner<R>(
        self,
        f: impl FnOnce(MirBlockBuilder<'ctx, ()>) -> (MirBlockBuilder<'ctx, ()>, R),
    ) -> (Self, R) {
        let next = self.next;
        let inner = MirBlockBuilder::<'ctx, ()> {
            ctx: self.ctx,
            id: self.id,
            instructions: self.instructions,
            next: (),
        };

        let (inner, value) = f(inner);

        let builder = Self {
            ctx: inner.ctx,
            id: inner.id,
            instructions: inner.instructions,
            next,
        };
        (builder, value)
    }
}

impl<'ctx, T> MirBlockBuilder<'ctx, MirBlockBuilder<'ctx, T>> {
    /// Finishes the current block, and continues in the next chained one.
    ///
    /// # Arguments
    /// - `terminator`: what the block ends with. Nothing jumps to the next block unless a terminator does
    ///   so.
    ///
    /// # Returns
    /// The builder, which now has one block less to finish.
    ///
    /// # Examples
    /// ```ignore
    /// let builder = builder.finish(BlockTerminator::jump(after));
    /// ```
    pub fn finish(self, terminator: BlockTerminator) -> MirBlockBuilder<'ctx, T> {
        self.ctx.finish_block(
            self.id,
            MirBlock { instructions: self.instructions, terminator },
        );

        self.next
    }
}

impl<'ctx> MirBlockBuilder<'ctx, ()> {
    /// Finishes the last block of a function. Private, so that only `MirFunctionBuilder::finish` can.
    ///
    /// # Arguments
    /// - `terminator`: what the block ends with.
    ///
    /// # Examples
    /// ```ignore
    /// builder.finish(BlockTerminator::ret(value));
    /// ```
    fn finish(self, terminator: BlockTerminator) {
        self.ctx.finish_block(
            self.id,
            MirBlock { instructions: self.instructions, terminator },
        );
    }
}

impl MirContext {
    pub fn new() -> Self {
        Self {
            inner: RefCell::new(MirContextInner {
                blocks: vec![],
                lvalues: vec![],
                rvalues: vec![],
                fns: HashMap::new(),
            }),
        }
    }

    fn inner_mut(&self) -> RefMut<'_, MirContextInner> {
        self.inner.borrow_mut()
    }

    fn inner(&self) -> Ref<'_, MirContextInner> {
        self.inner.borrow()
    }

    /// Starts a function, and its first block.
    ///
    /// # Arguments
    /// - `ret_ty`: the return type.
    ///
    /// # Returns
    /// The builder for the function, and the one for its blocks. Finishing the function takes both, so
    /// it can't be done while blocks are still chained.
    ///
    /// # Examples
    /// ```ignore
    /// // fn id(x: i32) -> i32 { result x; }
    /// let (mut function, mut builder) = ctx.start_fn(i32_ty);
    /// let x = function.build_arg(i32_ty);
    /// let value = builder.build_load(x);
    /// function.finish("id".to_string(), builder, value);
    /// ```
    pub fn start_fn(&self, ret_ty: Ty) -> (MirFunctionBuilder<'_>, MirBlockBuilder<'_, ()>) {
        let builder = self.start_block();
        let function = MirFunctionBuilder {
            ctx: self,
            entry: builder.id,
            args: vec![],
            variables: vec![],
            ret_ty,
        };
        (function, builder)
    }

    /// Reserves the id for a block, which has no contents until it is finished.
    ///
    /// # Returns
    /// The block's id.
    ///
    /// # Examples
    /// ```ignore
    /// let next = ctx.new_block_id();
    /// ```
    fn new_block_id(&self) -> MirBlockId {
        let mut inner = self.inner_mut();
        inner.blocks.push(None);
        MirBlockId(inner.blocks.len() - 1)
    }

    /// Starts a block with nothing chained after it. Private, so that a function only gets the builder
    /// from `start_fn`.
    ///
    /// # Returns
    /// The builder for the block.
    ///
    /// # Examples
    /// ```ignore
    /// let builder = ctx.start_block();
    /// ```
    fn start_block(&self) -> MirBlockBuilder<'_, ()> {
        let id = self.new_block_id();
        MirBlockBuilder { ctx: self, id, instructions: vec![], next: () }
    }

    fn finish_block(&self, id: MirBlockId, block: MirBlock) {
        self.inner_mut().blocks[id.0] = Some(block);
    }

    /// Gets an lvalue.
    ///
    /// # Arguments
    /// - `id`: the lvalue's id.
    pub fn lvalue(&self, id: MirLValueId) -> MirValue {
        self.inner().lvalues[id.0]
    }

    /// Gets an rvalue.
    ///
    /// # Arguments
    /// - `id`: the rvalue's id.
    pub fn rvalue(&self, id: MirRValueId) -> MirValue {
        self.inner().rvalues[id.0]
    }

    /// Gets a finished block.
    ///
    /// # Arguments
    /// - `id`: the block's id.
    ///
    /// # Panics
    /// If the block is not finished.
    ///
    /// # Examples
    /// ```ignore
    /// for instruction in &ctx.block(function.body).instructions {}
    /// ```
    pub fn block(&self, id: MirBlockId) -> Ref<'_, MirBlock> {
        Ref::map(self.inner(), |inner| {
            inner.blocks[id.0]
                .as_ref()
                .expect("block is not finished")
        })
    }

    /// Gets every finished function, by name.
    ///
    /// # Examples
    /// ```ignore
    /// let main = &ctx.fns()["main"];
    /// ```
    pub fn fns(&self) -> Ref<'_, HashMap<String, MirFunction>> {
        Ref::map(self.inner(), |inner| &inner.fns)
    }

    /// Makes the id for an lvalue.
    ///
    /// # Arguments
    /// - `ty`: the type of the value it holds.
    fn alloc_lvalue(&self, ty: Ty) -> MirLValueId {
        let mut inner = self.inner_mut();
        inner.lvalues.push(MirValue { ty });
        MirLValueId(inner.lvalues.len() - 1)
    }

    /// Makes the id for an rvalue.
    ///
    /// # Arguments
    /// - `ty`: its type.
    fn alloc_rvalue(&self, ty: Ty) -> MirRValueId {
        let mut inner = self.inner_mut();
        inner.rvalues.push(MirValue { ty });
        MirRValueId(inner.rvalues.len() - 1)
    }

    fn insert_fn(&self, name: String, func: MirFunction) {
        self.inner_mut().fns.insert(name, func);
    }
}

impl BlockTerminator {
    /// Makes a terminator that always jumps to the same block.
    ///
    /// # Arguments
    /// - `dest`: the block to jump to.
    pub fn jump(dest: MirBlockId) -> Self {
        Self::Jump(JumpInstruction { dest })
    }

    /// Makes a terminator that jumps to one of two blocks.
    ///
    /// # Arguments
    /// - `condition`: a bool.
    /// - `then`: the block to jump to if `condition` is true.
    /// - `otherwise`: the block to jump to if `condition` is false.
    pub fn branch(condition: MirRValueId, then: MirBlockId, otherwise: MirBlockId) -> Self {
        Self::Branch(BranchInstruction { condition, then, otherwise })
    }

    /// Makes a terminator that returns from the function.
    ///
    /// # Arguments
    /// - `value`: the value to return.
    pub fn ret(value: MirRValueId) -> Self {
        Self::Return(ReturnInstruction { value })
    }
}

impl<'ctx> MirFunctionBuilder<'ctx> {
    /// Adds an argument to the function, after the ones it already has.
    ///
    /// # Arguments
    /// - `ctx`: the context the function is in.
    /// - `ty`: the argument's type.
    ///
    /// # Returns
    /// The argument, which holds the value that the function is called with.
    pub fn build_arg(&mut self, ty: Ty) -> MirLValueId {
        let arg = self.ctx.alloc_lvalue(ty);
        self.args.push(arg);
        arg
    }

    /// Adds a variable to the function.
    ///
    /// # Arguments
    /// - `ctx`: the context the function is in.
    /// - `ty`: the variable's type.
    ///
    /// # Returns
    /// The variable, which holds nothing yet.
    pub fn build_variable(&mut self, ty: Ty) -> MirLValueId {
        let variable = self.ctx.alloc_lvalue(ty);
        self.variables.push(variable);
        variable
    }

    /// Finishes the function, and adds it to the context.
    ///
    /// # Arguments
    /// - `name`: the function's name.
    /// - `builder`: the builder for its blocks, which is on the last one.
    /// - `retval`: the value it returns.
    pub fn finish(self, name: String, builder: MirBlockBuilder<'ctx, ()>, retval: MirRValueId) {
        builder.finish(BlockTerminator::ret(retval));

        let function = MirFunction {
            variables: self.variables,
            args: self.args,
            body: self.entry,
            ret_ty: self.ret_ty,
        };
        self.ctx.insert_fn(name, function);
    }
}

impl<T> MirBlockBuilder<'_, T> {
    /// Builds a read of an lvalue.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `lvalue`: the lvalue to read.
    ///
    /// # Returns
    /// The value it holds.
    pub fn build_load(&mut self, lvalue: MirLValueId) -> MirRValueId {
        let result = self
            .ctx
            .alloc_rvalue(self.ctx.lvalue(lvalue).ty);
        self.instructions
            .push(Instruction::Load(LoadInstruction { lvalue, result }));
        result
    }

    /// Builds a write to an lvalue.
    ///
    /// # Arguments
    /// - `lvalue`: the lvalue to write to.
    /// - `value`: the value to write.
    pub fn build_store(&mut self, lvalue: MirLValueId, value: MirRValueId) {
        self.instructions
            .push(Instruction::Store(StoreInstruction { lvalue, value }));
    }

    /// Builds a dereference, which does not read what the pointer points to.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `ptr`: the pointer.
    ///
    /// # Returns
    /// The lvalue that `ptr` points to.
    ///
    /// # Panics
    /// If `ptr` is not a pointer.
    pub fn build_deref(&mut self, ptr: MirRValueId) -> MirLValueId {
        let ResolvedType::Ptr(ty) = *self.ctx.rvalue(ptr).ty else {
            panic!("dereference of something that is not a pointer");
        };
        let result = self.ctx.alloc_lvalue(ty);
        self.instructions
            .push(Instruction::Deref(DerefInstruction { ptr, result }));
        result
    }

    /// Builds an index into an array or slice, which does not read the element.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `array`: the array or slice.
    /// - `index`: which element, as an integer.
    /// - `ty`: the type of an element.
    ///
    /// # Returns
    /// The lvalue of the element.
    pub fn build_index(&mut self, array: MirLValueId, index: MirRValueId, ty: Ty) -> MirLValueId {
        let result = self.ctx.alloc_lvalue(ty);
        self.instructions
            .push(Instruction::Index(IndexInstruction {
                array,
                index,
                result,
            }));
        result
    }

    /// Builds the address of an lvalue.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `lvalue`: the lvalue.
    /// - `ty`: the type of the pointer, not of what it points to.
    ///
    /// # Returns
    /// A pointer to `lvalue`.
    pub fn build_address_of(&mut self, lvalue: MirLValueId, ty: Ty) -> MirRValueId {
        let result = self.ctx.alloc_rvalue(ty);
        self.instructions
            .push(Instruction::AddressOf(AddressOfInstruction {
                lvalue,
                result,
            }));
        result
    }

    /// Builds a cast.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `operand`: the value to cast.
    /// - `ty`: the type to cast it to.
    ///
    /// # Returns
    /// The value as a `ty`.
    pub fn build_cast(&mut self, operand: MirRValueId, ty: Ty) -> MirRValueId {
        let result = self.ctx.alloc_rvalue(ty);
        self.instructions
            .push(Instruction::Cast(CastInstruction { operand, result }));
        result
    }

    /// Builds a binary operation.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `left`: the left operand.
    /// - `right`: the right operand, of the same type as `left`.
    /// - `operator`: the operator.
    /// - `ty`: the type of the result: bool for a comparison, and otherwise the type of the operands.
    ///
    /// # Returns
    /// The result.
    pub fn build_binary(
        &mut self,
        left: MirRValueId,
        right: MirRValueId,
        operator: BinaryOperator,
        ty: Ty,
    ) -> MirRValueId {
        let result = self.ctx.alloc_rvalue(ty);
        self.instructions
            .push(Instruction::Binary(BinaryInstruction {
                left,
                right,
                result,
                operator,
            }));
        result
    }

    /// Builds a unary operation.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `operand`: the operand.
    /// - `operator`: the operator.
    ///
    /// # Returns
    /// The result, of the same type as `operand`.
    pub fn build_unary(&mut self, operand: MirRValueId, operator: UnaryOperator) -> MirRValueId {
        let result = self
            .ctx
            .alloc_rvalue(self.ctx.rvalue(operand).ty);
        self.instructions
            .push(Instruction::Unary(UnaryInstruction {
                operand,
                result,
                operator,
            }));
        result
    }

    /// Builds a constant.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `literal`: the constant's value.
    /// - `ty`: the constant's type.
    ///
    /// # Returns
    /// The constant.
    pub fn build_constant(&mut self, literal: Literal, ty: Ty) -> MirRValueId {
        let result = self.ctx.alloc_rvalue(ty);
        self.instructions
            .push(Instruction::Constant(ConstantInstruction {
                literal,
                result,
            }));
        result
    }

    /// Builds a function call.
    ///
    /// # Arguments
    /// - `ctx`: the context the block is in.
    /// - `fn_name`: the function's name.
    /// - `arguments`: the arguments.
    /// - `ret_ty`: the function's return type.
    ///
    /// # Returns
    /// What the function returned.
    pub fn build_call(
        &mut self,
        fn_name: String,
        arguments: Vec<MirRValueId>,
        ret_ty: Ty,
    ) -> MirRValueId {
        let dest = self.ctx.alloc_rvalue(ret_ty);
        self.instructions
            .push(Instruction::Call(CallInstruction {
                fn_name,
                arguments,
                dest,
            }));
        dest
    }

    pub fn build_field(
        &mut self,
        value: MirLValueId,
        field_name: String,
        field_ty: Ty,
    ) -> MirLValueId {
        let result = self.ctx.alloc_lvalue(field_ty);
        self.instructions
            .push(Instruction::Field(FieldInstruction {
                value,
                result,
                field_name,
            }));
        result
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
