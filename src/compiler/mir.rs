// =============================================================================
// Copyright (C) 2026 Sam Peterson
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

use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirType {
    I64,
    I8,
    I1,
    F64,
    Ptr,
    /// No value: the result of a Block or Choice that no exit gives one. Has no slot and is never read.
    Void,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirValueId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirBlockId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MirFunctionId(usize);

pub struct MirValue {
    pub ty: MirType,
    name: String,
}

/// One `if` / `else if` arm. `condition_block` runs in place (it is not a block to exit) and
/// defines `condition`; if that holds `body` runs, otherwise the next arm is tried.
pub struct ChoiceArm {
    pub condition_block: MirBlockId,
    pub condition: MirValueId,
    pub body: MirBlockId,
}

/// An if / else-if chain. Every arm's body (and `otherwise`) is one level deep, and exiting it exits the Choice.
pub struct ChoiceInstruction {
    pub arms: Vec<ChoiceArm>,
    /// Runs if no arm's condition holds.
    pub otherwise: Option<MirBlockId>,
    pub result: MirValueId,
}

pub struct BlockInstruction {
    pub block: MirBlockId,
    pub result: MirValueId,
}

pub struct JumpInstruction {
    pub condition: Option<MirValueId>,
    pub dest: MirBlockId,
}

pub struct BinaryInstruction {
    pub left: MirValueId,
    pub right: MirValueId,
    pub result: MirValueId,
    pub operator: BinaryOperator,
}

/// Operand types must match; the backend picks the int/float instruction from them.
/// No And/Or: short-circuiting is lowered to Choice.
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
    pub operand: MirValueId,
    pub result: MirValueId,
    pub operator: UnaryOperator,
}

/// Not is bitwise on I64 and logical on Bool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOperator {
    Neg,
    Not,
}

/// result is a Ptr to a stack slot holding one `ty`.
pub struct AllocInstruction {
    pub ty: MirType,
    pub array_len: u32,
    pub result: MirValueId,
}

/// Pointers are untyped: result.ty is the type read.
pub struct LoadInstruction {
    pub ptr: MirValueId,
    pub result: MirValueId,
}

pub struct StoreInstruction {
    pub ptr: MirValueId,
    pub value: MirValueId,
}

pub struct ExitInstruction {
    pub condition: Option<MirValueId>,
    pub dest: MirBlockId,
    /// None leaves `dest`'s result undefined.
    pub value: Option<MirValueId>,
}

pub enum LiteralValue {
    String(String),
    I64(i64),
    I8(char),
    F64(f64),
    I1(bool),
}

pub struct ConstantInstruction {
    pub literal: LiteralValue,
    pub result: MirValueId,
}

pub struct CallInstruction {
    pub fn_name: String,
    pub arguments: Vec<MirValueId>,
    pub dest: MirValueId,
}

pub enum Instruction {
    Call(CallInstruction),
    Choice(ChoiceInstruction),
    Block(BlockInstruction),
    Jump(JumpInstruction),
    Exit(ExitInstruction),
    Binary(BinaryInstruction),
    Unary(UnaryInstruction),
    Load(LoadInstruction),
    Store(StoreInstruction),
    Constant(ConstantInstruction),
}

pub struct MirFunction {
    pub allocs: Vec<AllocInstruction>,
    pub args: Vec<MirValueId>,
    pub ret_val: Option<MirValueId>,
    pub body: MirBlockId,
    pub ty: MirType,
}

pub struct MirContext {
    blocks: Vec<MirBlock>,
    values: Vec<MirValue>,
    pub fns: HashMap<String, MirFunction>,
}

pub struct MirBlock {
    pub name: String,
    pub instructions: Vec<Instruction>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl MirContext {
    pub fn new() -> Self {
        Self { blocks: vec![], values: vec![], fns: HashMap::new() }
    }

    pub fn alloc_block(&mut self, name: impl Into<String>) -> MirBlockId {
        let id = self.blocks.len();
        self.blocks
            .push(MirBlock { name: name.into(), instructions: vec![] });

        MirBlockId(id)
    }

    pub fn alloc_value(&mut self, ty: MirType, name: impl Into<String>) -> MirValueId {
        let id = self.values.len();
        self.values
            .push(MirValue { ty, name: name.into() });

        MirValueId(id)
    }

    pub fn block(&self, id: MirBlockId) -> &MirBlock {
        &self.blocks[id.0]
    }

    pub fn value(&self, id: MirValueId) -> &MirValue {
        &self.values[id.0]
    }

    pub fn block_mut(&mut self, id: MirBlockId) -> &mut MirBlock {
        &mut self.blocks[id.0]
    }
}

impl MirContext {
    pub fn build_load(
        &mut self,
        block: MirBlockId,
        ptr: MirValueId,
        ty: MirType,
        name: impl Into<String>,
    ) -> MirValueId {
        let result = self.alloc_value(ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Load(LoadInstruction { ptr, result }));
        result
    }

    pub fn build_store(&mut self, block: MirBlockId, ptr: MirValueId, value: MirValueId) {
        self.blocks[block.0]
            .instructions
            .push(Instruction::Store(StoreInstruction { ptr, value }));
    }

    pub fn build_binary(
        &mut self,
        block: MirBlockId,
        left: MirValueId,
        right: MirValueId,
        operator: BinaryOperator,
        name: impl Into<String>,
    ) -> MirValueId {
        let result_ty = match operator {
            BinaryOperator::Eq
            | BinaryOperator::Ne
            | BinaryOperator::Ge
            | BinaryOperator::Gt
            | BinaryOperator::Le
            | BinaryOperator::Lt => MirType::I1,
            _ => self.values[left.0].ty,
        };

        let result = self.alloc_value(result_ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Binary(BinaryInstruction {
                left,
                right,
                result,
                operator,
            }));
        result
    }

    pub fn build_unary(
        &mut self,
        block: MirBlockId,
        operand: MirValueId,
        operator: UnaryOperator,
        name: impl Into<String>,
    ) -> MirValueId {
        let result_ty = self.values[operand.0].ty;

        let result = self.alloc_value(result_ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Unary(UnaryInstruction {
                operand,
                result,
                operator,
            }));
        result
    }

    pub fn build_alloc(
        &mut self,
        fn_name: impl Borrow<String>,
        ty: MirType,
        name: impl Into<String>,
    ) -> MirValueId {
        let result = self.alloc_value(MirType::Ptr, name);
        self.fns
            .get_mut(fn_name.borrow())
            .unwrap()
            .allocs
            .push(AllocInstruction { ty, array_len: 1, result });
        result
    }

    pub fn build_array_alloc(
        &mut self,
        fn_name: impl Borrow<String>,
        ty: MirType,
        array_len: u32,
        name: impl Into<String>,
    ) -> MirValueId {
        let result = self.alloc_value(MirType::Ptr, name);
        self.fns
            .get_mut(fn_name.borrow())
            .unwrap()
            .allocs
            .push(AllocInstruction { ty, array_len, result });
        result
    }

    pub fn build_constant(
        &mut self,
        block: MirBlockId,
        literal: LiteralValue,
        name: impl Into<String>,
    ) -> MirValueId {
        let result_ty = match literal {
            LiteralValue::I8(_) => MirType::I8,
            LiteralValue::I64(_) => MirType::I64,
            LiteralValue::F64(_) => MirType::F64,
            LiteralValue::I1(_) => MirType::I1,
            LiteralValue::String(_) => MirType::Ptr,
        };
        let result = self.alloc_value(result_ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Constant(ConstantInstruction {
                literal,
                result,
            }));
        result
    }

    pub fn build_block(
        &mut self,
        block: MirBlockId,
        ty: MirType,
        name: impl Into<String>,
    ) -> (MirBlockId, MirValueId) {
        let name = name.into();
        let new_block = self.alloc_block(name.clone());
        let result = self.alloc_value(ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Block(BlockInstruction {
                block: new_block,
                result,
            }));
        (new_block, result)
    }

    pub fn build_exit(&mut self, block: MirBlockId, dest: MirBlockId, value: MirValueId) {
        self.blocks[block.0]
            .instructions
            .push(Instruction::Exit(ExitInstruction {
                condition: None,
                dest,
                value: Some(value),
            }));
    }

    pub fn build_conditional_exit(
        &mut self,
        block: MirBlockId,
        dest: MirBlockId,
        condition: MirValueId,
        value: Option<MirValueId>,
    ) {
        self.blocks[block.0]
            .instructions
            .push(Instruction::Exit(ExitInstruction {
                condition: Some(condition),
                dest,
                value,
            }));
    }

    pub fn build_jump(&mut self, block: MirBlockId, dest: MirBlockId) {
        self.blocks[block.0]
            .instructions
            .push(Instruction::Jump(JumpInstruction { condition: None, dest }))
    }

    pub fn build_conditional_jump(
        &mut self,
        block: MirBlockId,
        condition: MirValueId,
        dest: MirBlockId,
    ) {
        self.blocks[block.0]
            .instructions
            .push(Instruction::Jump(JumpInstruction {
                condition: Some(condition),
                dest,
            }))
    }

    /// A two-way Choice on a `condition` already computed in `block`.
    pub fn build_choice(
        &mut self,
        block: MirBlockId,
        condition: MirValueId,
        ty: MirType,
        name: impl Into<String>,
    ) -> (MirBlockId, MirBlockId, MirValueId) {
        let name = name.into();
        let condition_block = self.alloc_block(format!("{name}_condition"));
        let true_block = self.alloc_block(format!("{name}_true"));
        let false_block = self.alloc_block(format!("{name}_false"));
        let arms = vec![ChoiceArm { condition_block, condition, body: true_block }];
        let result = self.build_choice_chain(block, arms, Some(false_block), ty, name);
        (true_block, false_block, result)
    }

    /// An if / else-if chain whose arms' blocks have already been built.
    pub fn build_choice_chain(
        &mut self,
        block: MirBlockId,
        arms: Vec<ChoiceArm>,
        otherwise: Option<MirBlockId>,
        ty: MirType,
        name: impl Into<String>,
    ) -> MirValueId {
        let result = self.alloc_value(ty, name);
        self.blocks[block.0]
            .instructions
            .push(Instruction::Choice(ChoiceInstruction {
                arms,
                otherwise,
                result,
            }));
        result
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
