// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// VisionVX backend: translates MIR to VisionVX bytecode.
// Section numbers refer to the VisionVX Specification 1.0.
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

use crate::compiler::mir::BinaryOperator;
use crate::compiler::mir::CallInstruction;
use crate::compiler::mir::Instruction;
use crate::compiler::mir::LiteralValue;
use crate::compiler::mir::MirBlockId;
use crate::compiler::mir::MirContext;
use crate::compiler::mir::MirFunction;
use crate::compiler::mir::MirType;
use crate::compiler::mir::MirValueId;
use crate::compiler::mir::UnaryOperator;
use crate::compiler::vx_asm::Assembler;
use crate::compiler::vx_asm::Inst;
use crate::compiler::vx_asm::Label;
use crate::compiler::vx_asm::Op;
use crate::compiler::vx_asm::PAGE_SIZE;
use crate::compiler::vx_asm::Reg;
use crate::compiler::vx_asm::Symbol;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Where Jump and Exit go for a MIR block that is currently being emitted.
#[derive(Clone, Copy)]
struct Target {
    /// Jump (restart) branches here.
    header: Label,
    /// Exit branches here.
    exit: Label,
    /// The Block or Choice result, which exits store to; None if it is Void, and for the function body.
    result: Option<MirValueId>,
}

/// What a MIR value is, in terms of the current frame. Offsets are from the frame pointer.
#[derive(Clone, Copy)]
enum Place {
    /// The value is stored in the 8 bytes at this offset.
    Slot(i32),
    /// The value is the address of this offset: an alloc, or a parameter's storage.
    Address(i32),
}

pub struct VxCompiler<'a> {
    mir: &'a MirContext,
    asm: Assembler,
    functions: HashMap<String, Label>,
    putchar: Label,
    uses_putchar: bool,
    /// The floating-point remainder routine; None until something needs it.
    fmod: Option<Label>,
    /// Where a failed console connection ends.
    fail: Label,
    places: HashMap<MirValueId, Place>,
    targets: HashMap<MirBlockId, Target>,
    /// Bytes of the current frame in use for slots and allocs, which grow down from the frame pointer.
    locals_size: u32,
    /// Bytes the current frame needs for arguments that its calls pass on the stack.
    outgoing_size: u32,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

// Register roles (Chapter 11). No value stays in a register between two MIR instructions.
const ZERO: Reg = Reg::R(0);
const RA: Reg = Reg::R(1);
const SP: Reg = Reg::R(2);
const FP: Reg = Reg::R(16);
/// Temporaries holding an instruction's operands and result.
const T0: Reg = Reg::R(4);
const T1: Reg = Reg::R(5);
/// Temporary for computing addresses, so it may be overwritten by any access to the frame.
const ADDR: Reg = Reg::R(6);
const FT0: Reg = Reg::F(0);
const FT1: Reg = Reg::F(1);
const FT2: Reg = Reg::F(2);
const FT3: Reg = Reg::F(3);

/// The first argument and return value are in r10 or f10. The specification doesn't say how integer and
/// floating-point arguments mix, nor where a seventh goes: here each kind counts its own registers, and
/// the rest are at the stack pointer, 8 bytes each.
const FIRST_ARG: u8 = 10;
const ARG_REGS: u8 = 6;

// Syscalls (Chapter 7): number in r11, arguments from r12, status in r10
const STATUS: Reg = Reg::R(10);
const SYS_NUMBER: Reg = Reg::R(11);
const SYS_ARG0: Reg = Reg::R(12);
const SYS_ARG1: Reg = Reg::R(13);
const SYS_EXIT: i16 = 0x01;
const SYS_POLL: i16 = 0x03;
const SYS_CONNECT: i16 = 0x31;
const SYS_SEND: i16 = 0x33;
const EVENT_CONNECTED: i16 = 0xE2;
const EVENT_DATA: i16 = 0xE3;

/// The name of the server that output goes to, as a 64-bit value.
const CONSOLE: i64 = i64::from_le_bytes(*b"console\0");

impl<'a> VxCompiler<'a> {
    /// Translates `mir` to VisionVX bytecode. Writes the image to output.vx, and a listing of it to output.vx.s.
    pub fn compile(mir: &'a MirContext) {
        let mut asm = Assembler::new();
        let putchar = asm.new_label("putchar");
        let fail = asm.new_label("fail");

        let mut compiler = Self {
            mir,
            asm,
            functions: HashMap::from([("putchar".to_string(), putchar)]),
            putchar,
            uses_putchar: false,
            fmod: None,
            fail,
            places: HashMap::new(),
            targets: HashMap::new(),
            locals_size: 0,
            outgoing_size: 0,
        };

        // in order of name, so that the same program always gives the same image
        let mut fns: Vec<_> = mir.fns.iter().collect();
        fns.sort_by_key(|(fn_name, _)| *fn_name);

        for (fn_name, _) in &fns {
            let label = compiler.asm.new_label(fn_name);
            compiler
                .functions
                .insert(fn_name.to_string(), label);
        }
        for (fn_name, fn_item) in &fns {
            compiler.emit_function(compiler.functions[*fn_name], fn_item);
        }

        if let Some(fmod) = compiler.fmod {
            compiler.emit_fmod(fmod);
        }
        if compiler.uses_putchar {
            compiler.emit_putchar();
        }
        let start = compiler.emit_start();

        std::fs::write("build/output.vx", compiler.asm.image(start))
            .expect("Failed to write VisionVX image to file");
        std::fs::write("build/output.vx.s", compiler.asm.listing(start))
            .expect("Failed to write VisionVX listing to file");
    }

    /// A parameter's value is the address of its storage, whatever the parameter's own type.
    fn ty(&self, id: MirValueId) -> MirType {
        match self.places.get(&id) {
            Some(Place::Address(_)) => MirType::Ptr,
            _ => self.mir.value(id).ty,
        }
    }

    fn emit(&mut self, inst: Inst) {
        self.asm.insts.push(inst);
    }

    fn emit_label(&mut self, label: Label) {
        // a jump to the next instruction does nothing
        if let Some(Inst::Jal(ZERO, dest)) = self.asm.insts.last()
            && *dest == label
        {
            self.asm.insts.pop();
        }
        self.emit(Inst::Label(label));
    }

    fn emit_jump(&mut self, dest: Label) {
        // nothing reaches the instruction after a jump, unless there is a label between them
        if !matches!(self.asm.insts.last(), Some(Inst::Jal(ZERO, _))) {
            self.emit(Inst::Jal(ZERO, dest));
        }
    }

    /// Loads `value` in as few instructions as it fits: li, then an lsi for each further 16 bits (Section 3.4).
    fn emit_constant(&mut self, reg: Reg, value: i64) {
        let mut shift = 48;
        while shift > 0 && (value << (64 - shift)) >> (64 - shift) == value {
            shift -= 16;
        }
        self.emit(Inst::Wide(Op::Li, reg, (value >> shift) as i16));
        while shift > 0 {
            shift -= 16;
            self.emit(Inst::Wide(Op::Lsi, reg, (value >> shift) as i16));
        }
    }

    /// Loads or stores `reg` at `offset` from the frame pointer.
    fn emit_frame_access(&mut self, op: Op, reg: Reg, offset: i32) {
        match i8::try_from(offset) {
            Ok(offset) => self.emit(Inst::Memory(op, reg, FP, offset)),
            Err(_) => {
                self.emit_constant(ADDR, offset as i64);
                self.emit(Inst::Register(Op::Add, ADDR, ADDR, FP));
                self.emit(Inst::Memory(op, reg, ADDR, 0));
            }
        }
    }

    fn emit_slot_load(&mut self, reg: Reg, offset: i32) {
        self.emit_frame_access(
            if let Reg::F(_) = reg { Op::Fld } else { Op::Ld },
            reg,
            offset,
        );
    }

    fn emit_slot_store(&mut self, reg: Reg, offset: i32) {
        self.emit_frame_access(
            if let Reg::F(_) = reg { Op::Fsd } else { Op::Sd },
            reg,
            offset,
        );
    }

    /// Reserves `size` bytes of the frame, aligned to 8, and returns their offset.
    fn reserve(&mut self, size: u32) -> i32 {
        self.locals_size += size.next_multiple_of(8);
        -(self.locals_size as i32)
    }

    /// Loads the value of `id` into `reg`, which must be of the right kind for its type.
    fn read(&mut self, id: MirValueId, reg: Reg) {
        match *self
            .places
            .get(&id)
            .unwrap_or_else(|| panic!("MIR value {:?} used before it is defined", id))
        {
            Place::Slot(offset) => self.emit_slot_load(reg, offset),
            Place::Address(offset) => match i8::try_from(offset) {
                Ok(offset) => self.emit(Inst::Immediate(Op::Addi, reg, FP, offset)),
                Err(_) => {
                    self.emit_constant(reg, offset as i64);
                    self.emit(Inst::Register(Op::Add, reg, reg, FP));
                }
            },
        }
    }

    /// Loads the value of `id` into `int` or `float`, whichever its type needs, and returns that register.
    fn read_either(&mut self, id: MirValueId, int: Reg, float: Reg) -> Reg {
        let reg = if self.ty(id) == MirType::F64 {
            float
        } else {
            int
        };
        self.read(id, reg);
        reg
    }

    /// Stores `reg` as the value of `id`.
    fn define(&mut self, id: MirValueId, reg: Reg) {
        let offset = match self.places.get(&id) {
            Some(Place::Slot(offset)) => *offset,
            Some(Place::Address(_)) => {
                panic!("MIR value {:?} is an address, and can't be assigned", id)
            }
            None => {
                let offset = self.reserve(8);
                self.places
                    .insert(id, Place::Slot(offset));
                offset
            }
        };
        self.emit_slot_store(reg, offset);
    }

    /// The instructions that load and store a `ty` in memory.
    fn memory_ops(ty: MirType) -> (Op, Op) {
        match ty {
            MirType::I64 | MirType::Ptr => (Op::Ld, Op::Sd),
            MirType::I8 => (Op::Lb, Op::Sb),
            MirType::I1 => (Op::Lbu, Op::Sb),
            MirType::F64 => (Op::Fld, Op::Fsd),
            MirType::Void => panic!("Void is not stored in memory"),
        }
    }

    /// Registers hold I8 sign-extended and I1 as 0 or 1. Wraps the result of 64-bit arithmetic in `reg` to that.
    fn emit_wrap(&mut self, ty: MirType, reg: Reg) {
        match ty {
            MirType::I8 => {
                self.emit(Inst::Immediate(Op::Slli, reg, reg, 56));
                self.emit(Inst::Immediate(Op::Srai, reg, reg, 56));
            }
            MirType::I1 => self.emit(Inst::Immediate(Op::Andi, reg, reg, 1)),
            _ => {}
        }
    }

    /// Where each argument of these types is passed: in a register, or at an offset into the stack arguments.
    /// Also returns the size of the stack arguments.
    fn argument_places(types: &[MirType]) -> (Vec<Result<Reg, u32>>, u32) {
        let (mut ints, mut floats, mut stack_size) = (0, 0, 0);
        let places = types
            .iter()
            .map(|ty| {
                let (count, reg): (_, fn(u8) -> Reg) = if *ty == MirType::F64 {
                    (&mut floats, Reg::F)
                } else {
                    (&mut ints, Reg::R)
                };
                if *count < ARG_REGS {
                    *count += 1;
                    Ok(reg(FIRST_ARG + *count - 1))
                } else {
                    stack_size += 8;
                    Err(stack_size - 8)
                }
            })
            .collect();
        (places, stack_size)
    }

    /// The frame, from the top: stack arguments, saved r1 and r16 (which r16 points to), slots and allocs,
    /// and the arguments of calls (which r2 points to).
    fn emit_function(&mut self, label: Label, fn_item: &MirFunction) {
        self.locals_size = 0;
        self.outgoing_size = 0;

        self.emit_label(label);
        self.emit(Inst::Immediate(Op::Addi, SP, SP, -16));
        self.emit(Inst::Memory(Op::Sd, RA, SP, 8));
        self.emit(Inst::Memory(Op::Sd, FP, SP, 0));
        self.emit(Inst::OneSource(Op::Mv, FP, SP));
        // the size of the frame is only known at the end, so these two are filled in there
        let frame_size_at = self.asm.insts.len();
        self.emit(Inst::Wide(Op::Li, T0, 0));
        self.emit(Inst::Wide(Op::Lsi, T0, 0));
        self.emit(Inst::Register(Op::Add, SP, SP, T0));

        let types: Vec<MirType> = fn_item
            .args
            .iter()
            .map(|param| self.mir.value(*param).ty)
            .collect();
        for (param, place) in fn_item
            .args
            .iter()
            .zip(Self::argument_places(&types).0)
        {
            let reg = place.unwrap_or_else(|offset| {
                self.emit_slot_load(T0, 16 + offset as i32);
                T0
            });
            let offset = self.reserve(8);
            self.emit_slot_store(reg, offset);
            self.places
                .insert(*param, Place::Address(offset));
        }

        for alloc in &fn_item.allocs {
            let element_size = match alloc.ty {
                MirType::I8 | MirType::I1 => 1,
                MirType::I64 | MirType::F64 | MirType::Ptr => 8,
                MirType::Void => panic!("Void can't be allocated"),
            };
            let offset = self.reserve(element_size * alloc.array_len.max(1));
            self.places
                .insert(alloc.result, Place::Address(offset));
        }

        let header = self.asm.new_label("body");
        let exit = self.asm.new_label("return");
        self.emit_block(fn_item.body, Target { header, exit, result: None });
        self.emit_label(exit);

        if fn_item.ty != MirType::Void {
            self.read_either(
                fn_item.ret_val.unwrap(),
                Reg::R(FIRST_ARG),
                Reg::F(FIRST_ARG),
            );
        }
        self.emit(Inst::OneSource(Op::Mv, SP, FP));
        self.emit(Inst::Memory(Op::Ld, FP, SP, 0));
        self.emit(Inst::Memory(Op::Ld, RA, SP, 8));
        self.emit(Inst::Immediate(Op::Addi, SP, SP, 16));
        self.emit_return();

        let frame_size = (self.locals_size + self.outgoing_size).next_multiple_of(16) as i32;
        self.asm.insts[frame_size_at] = Inst::Wide(Op::Li, T0, (-frame_size >> 16) as i16);
        self.asm.insts[frame_size_at + 1] = Inst::Wide(Op::Lsi, T0, -frame_size as i16);
    }

    fn emit_return(&mut self) {
        self.emit(Inst::Immediate(Op::Jalr, ZERO, RA, 0));
    }

    /// Gives a Block or Choice's result the slot that exits store it to; None if it is Void.
    fn result_slot(&mut self, result: MirValueId) -> Option<MirValueId> {
        if self.ty(result) == MirType::Void {
            return None;
        }
        let offset = self.reserve(8);
        self.places
            .insert(result, Place::Slot(offset));
        Some(result)
    }

    /// Emits `id` starting at `target.header`. Falling off the end exits it.
    fn emit_block(&mut self, id: MirBlockId, target: Target) {
        self.targets.insert(id, target);
        self.emit_label(target.header);
        self.emit_instructions(id);

        // falling off the end exits without storing: the result is undefined
        self.emit_jump(target.exit);
        self.targets.remove(&id);
    }

    /// Emits `id`'s instructions here, without making it a block that can be exited.
    fn emit_instructions(&mut self, id: MirBlockId) {
        let mir = self.mir;
        for instruction in &mir.block(id).instructions {
            self.emit_instruction(instruction);
        }
    }

    /// Branches to `dest` if `condition` holds (always, if None), then continues.
    fn emit_branch(&mut self, condition: Option<MirValueId>, dest: Label) {
        let Some(condition) = condition else {
            return self.emit_jump(dest);
        };
        // a branch only reaches 127 instructions, so it skips a jump, which reaches 32767
        let continue_label = self.asm.new_label("continue");
        self.read(condition, T0);
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, continue_label));
        self.emit(Inst::Jal(ZERO, dest));
        self.emit_label(continue_label);
    }

    fn emit_instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::Constant(constant) => {
                let value = match constant.literal {
                    LiteralValue::I8(value) => value as u32 as i8 as i64,
                    LiteralValue::I64(value) => value,
                    // a slot holds the same 8 bytes whichever kind of register stores it
                    LiteralValue::F64(value) => value.to_bits() as i64,
                    LiteralValue::I1(value) => value as i64,
                    LiteralValue::String(ref value) => {
                        let symbol = self
                            .asm
                            .add_rodata([value.as_bytes(), b"\0"].concat());
                        self.emit(Inst::La(T0, symbol));
                        return self.define(constant.result, T0);
                    }
                };
                self.emit_constant(T0, value);
                self.define(constant.result, T0);
            }

            Instruction::Binary(binary) => {
                let result = self.emit_binary(binary.operator, binary.left, binary.right);
                self.define(binary.result, result);
            }

            Instruction::Call(call) => self.emit_call(call),

            Instruction::Unary(unary) => {
                let ty = self.ty(unary.operand);
                let operand = self.read_either(unary.operand, T0, FT0);
                match (unary.operator, ty) {
                    (UnaryOperator::Neg, MirType::F64) => {
                        self.emit(Inst::OneSource(Op::Fneg, operand, operand))
                    }
                    (UnaryOperator::Neg, _) => {
                        self.emit(Inst::OneSource(Op::Neg, operand, operand));
                        self.emit_wrap(ty, operand);
                    }
                    // logical on I1, bitwise on the rest
                    (UnaryOperator::Not, MirType::I1) => {
                        self.emit(Inst::Immediate(Op::Xori, operand, operand, 1))
                    }
                    (UnaryOperator::Not, MirType::F64) => panic!("Not is not defined on F64"),
                    (UnaryOperator::Not, _) => {
                        self.emit(Inst::OneSource(Op::Not, operand, operand))
                    }
                }
                self.define(unary.result, operand);
            }

            Instruction::Load(load) => {
                let ty = self.mir.value(load.result).ty;
                let reg = if ty == MirType::F64 { FT0 } else { T0 };
                self.read(load.ptr, T0);
                self.emit(Inst::Memory(Self::memory_ops(ty).0, reg, T0, 0));
                self.define(load.result, reg);
            }

            Instruction::Store(store) => {
                let store_op = Self::memory_ops(self.ty(store.value)).1;
                self.read(store.ptr, T0);
                let value = self.read_either(store.value, T1, FT0);
                self.emit(Inst::Memory(store_op, value, T0, 0));
            }

            Instruction::Block(block) => {
                let name = &self.mir.block(block.block).name;
                let header = self.asm.new_label(name);
                let exit = self
                    .asm
                    .new_label(&format!("{name}_exit"));
                let result = self.result_slot(block.result);

                self.emit_block(block.block, Target { header, exit, result });
                self.emit_label(exit);
            }

            Instruction::Choice(choice) => {
                // exiting any arm leaves the Choice, storing to its result
                let result = self.result_slot(choice.result);
                let merge = self.asm.new_label("choice_merge");

                for arm in &choice.arms {
                    // reached only once every earlier arm's condition has failed
                    self.emit_instructions(arm.condition_block);

                    let body = self
                        .asm
                        .new_label(&self.mir.block(arm.body).name);
                    let next = self.asm.new_label("choice_next");
                    // skips a jump, for its range: see emit_branch
                    self.read(arm.condition, T0);
                    self.emit(Inst::Branch(Op::Bne, T0, ZERO, body));
                    self.emit(Inst::Jal(ZERO, next));

                    self.emit_block(arm.body, Target { header: body, exit: merge, result });
                    self.emit_label(next);
                }

                // no arm's condition held
                if let Some(otherwise) = choice.otherwise {
                    let header = self
                        .asm
                        .new_label(&self.mir.block(otherwise).name);
                    self.emit_block(otherwise, Target { header, exit: merge, result });
                }
                self.emit_label(merge);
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

                // storing before a conditional exit is harmless: if the exit isn't taken, the result is only
                // read after a later exit overwrites it, or after falling off the end (undefined anyway)
                if let (Some(result), Some(value)) = (target.result, exit.value) {
                    let value = self.read_either(value, T0, FT0);
                    self.define(result, value);
                }
                self.emit_branch(exit.condition, target.exit);
            }
        }
    }

    fn emit_call(&mut self, call: &CallInstruction) {
        let label = *self
            .functions
            .get(&call.fn_name)
            .unwrap_or_else(|| panic!("call to undefined function {}", call.fn_name));
        self.uses_putchar |= label == self.putchar;

        let types: Vec<MirType> = call
            .arguments
            .iter()
            .map(|arg| self.ty(*arg))
            .collect();
        let (places, stack_size) = Self::argument_places(&types);
        self.outgoing_size = self.outgoing_size.max(stack_size);

        // reading an argument only overwrites ADDR and its own register, so never an earlier argument
        for (arg, place) in call.arguments.iter().zip(places) {
            match place {
                Ok(reg) => self.read(*arg, reg),
                Err(offset) => {
                    // a slot's 8 bytes can be copied through an integer register, whatever its type
                    self.read(*arg, T0);
                    self.emit_constant(ADDR, offset as i64);
                    self.emit(Inst::Register(Op::Add, ADDR, ADDR, SP));
                    self.emit(Inst::Memory(Op::Sd, T0, ADDR, 0));
                }
            }
        }
        self.emit(Inst::Jal(RA, label));

        match self.ty(call.dest) {
            MirType::Void => {}
            MirType::F64 => self.define(call.dest, Reg::F(FIRST_ARG)),
            _ => self.define(call.dest, Reg::R(FIRST_ARG)),
        }
    }

    /// Returns the register the result is in.
    fn emit_binary(
        &mut self,
        operator: BinaryOperator,
        left: MirValueId,
        right: MirValueId,
    ) -> Reg {
        let ty = self.ty(left);

        if ty == MirType::F64 {
            self.read(left, FT0);
            self.read(right, FT1);
            let (op, dst, l, r) = match operator {
                BinaryOperator::Add => (Op::Fadd, FT0, FT0, FT1),
                BinaryOperator::Sub => (Op::Fsub, FT0, FT0, FT1),
                BinaryOperator::Mul => (Op::Fmul, FT0, FT0, FT1),
                BinaryOperator::Div => (Op::Fdiv, FT0, FT0, FT1),
                BinaryOperator::Rem => {
                    let fmod = *self
                        .fmod
                        .get_or_insert_with(|| self.asm.new_label("fmod"));
                    self.emit(Inst::Jal(RA, fmod));
                    return FT0;
                }
                BinaryOperator::Eq => (Op::Feq, T0, FT0, FT1),
                // less or greater, so false if either is NaN
                BinaryOperator::Ne => {
                    self.emit(Inst::Register(Op::Flt, T1, FT1, FT0));
                    self.emit(Inst::Register(Op::Flt, T0, FT0, FT1));
                    (Op::Or, T0, T0, T1)
                }
                BinaryOperator::Lt => (Op::Flt, T0, FT0, FT1),
                BinaryOperator::Le => (Op::Fle, T0, FT0, FT1),
                BinaryOperator::Gt => (Op::Flt, T0, FT1, FT0),
                BinaryOperator::Ge => (Op::Fle, T0, FT1, FT0),
                BinaryOperator::BitAnd
                | BinaryOperator::BitOr
                | BinaryOperator::BitXor
                | BinaryOperator::Shl
                | BinaryOperator::Shr => {
                    panic!("{operator:?} is not defined on F64")
                }
            };
            self.emit(Inst::Register(op, dst, l, r));
            return dst;
        }

        self.read(left, T0);
        self.read(right, T1);
        let (op, l, r) = match operator {
            BinaryOperator::Add => (Op::Add, T0, T1),
            BinaryOperator::Sub => (Op::Sub, T0, T1),
            BinaryOperator::Mul => (Op::Mul, T0, T1),
            BinaryOperator::Div => (Op::Div, T0, T1),
            BinaryOperator::Rem => (Op::Rem, T0, T1),
            BinaryOperator::BitAnd => (Op::And, T0, T1),
            BinaryOperator::BitOr => (Op::Or, T0, T1),
            BinaryOperator::BitXor | BinaryOperator::Eq | BinaryOperator::Ne => (Op::Xor, T0, T1),
            BinaryOperator::Shl => (Op::Sll, T0, T1),
            BinaryOperator::Shr => (Op::Sra, T0, T1),
            BinaryOperator::Lt | BinaryOperator::Ge => (Op::Slt, T0, T1),
            BinaryOperator::Gt | BinaryOperator::Le => (Op::Slt, T1, T0),
        };
        self.emit(Inst::Register(op, T0, l, r));

        match operator {
            // the operands are equal if their xor, an unsigned number, is less than 1
            BinaryOperator::Eq => self.emit(Inst::Immediate(Op::Sltiu, T0, T0, 1)),
            BinaryOperator::Ne => self.emit(Inst::Register(Op::Sltu, T0, ZERO, T0)),
            BinaryOperator::Ge | BinaryOperator::Le => {
                self.emit(Inst::Immediate(Op::Xori, T0, T0, 1))
            }
            BinaryOperator::Lt | BinaryOperator::Gt => {}
            _ => self.emit_wrap(ty, T0),
        }
        T0
    }

    /// FT0 = the remainder of FT0 / FT1 with the sign of FT0, as C's fmod: the instruction set has none.
    /// Every step is exact: it subtracts |FT1| times each power of two that fits, largest first.
    fn emit_fmod(&mut self, label: Label) {
        let (x, y, multiple, scratch, sign) = (FT0, FT1, FT2, FT3, T1);
        let invalid = self.asm.new_label("fmod_invalid");
        let grow = self.asm.new_label("fmod_grow");
        let shrink = self.asm.new_label("fmod_shrink");
        let skip = self.asm.new_label("fmod_skip");
        let done = self.asm.new_label("fmod_done");
        let positive = self.asm.new_label("fmod_positive");

        self.emit_label(label);
        self.emit(Inst::OneSource(Op::Fmvxf, sign, x));
        self.emit(Inst::OneSource(Op::Fabs, x, x));
        self.emit(Inst::OneSource(Op::Fabs, y, y));

        // NaN if x is infinite or NaN (x - x is then NaN), or y is zero or NaN
        self.emit(Inst::OneSource(Op::Fmvfx, multiple, ZERO));
        self.emit(Inst::Register(Op::Fsub, scratch, x, x));
        self.emit(Inst::Register(Op::Feq, T0, scratch, multiple));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, invalid));
        self.emit(Inst::Register(Op::Flt, T0, multiple, y));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, invalid));

        // multiple = y doubled for as long as it stays within x
        self.emit(Inst::OneSource(Op::Fmv, multiple, y));
        self.emit_label(grow);
        self.emit(Inst::Register(Op::Fadd, scratch, multiple, multiple));
        self.emit(Inst::Register(Op::Fle, T0, scratch, x));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, shrink));
        self.emit(Inst::OneSource(Op::Fmv, multiple, scratch));
        self.emit_jump(grow);

        // subtract it wherever it fits, halving it back down to y
        self.emit_label(shrink);
        self.emit(Inst::Register(Op::Fle, T0, multiple, x));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, skip));
        self.emit(Inst::Register(Op::Fsub, x, x, multiple));
        self.emit_label(skip);
        self.emit(Inst::Register(Op::Feq, T0, multiple, y));
        self.emit(Inst::Branch(Op::Bne, T0, ZERO, done));
        self.emit_constant(T0, 0.5f64.to_bits() as i64);
        self.emit(Inst::OneSource(Op::Fmvfx, scratch, T0));
        self.emit(Inst::Register(Op::Fmul, multiple, multiple, scratch));
        self.emit_jump(shrink);

        self.emit_label(done);
        self.emit(Inst::Branch(Op::Bge, sign, ZERO, positive));
        self.emit(Inst::OneSource(Op::Fneg, x, x));
        self.emit_label(positive);
        self.emit_return();

        self.emit_label(invalid);
        self.emit(Inst::OneSource(Op::Fmvfx, x, ZERO));
        self.emit(Inst::Register(Op::Fdiv, x, x, x));
        self.emit_return();
    }

    fn emit_syscall(&mut self, number: i16) {
        self.emit(Inst::Wide(Op::Li, SYS_NUMBER, number));
        self.emit(Inst::System(Op::Syscall));
    }

    /// Waits for the console's next event, and fails unless it is `event`.
    fn emit_wait(&mut self, event: i16) {
        // the deadline that never comes, vx_tick_never, is all ones
        self.emit(Inst::Wide(Op::Li, SYS_ARG0, -1));
        self.emit_syscall(SYS_POLL);
        self.emit(Inst::Wide(Op::Li, T0, event));
        self.emit(Inst::Branch(Op::Bne, SYS_NUMBER, T0, self.fail));
    }

    /// Prints the low byte of the first argument. There is no output syscall: output goes to a console server,
    /// through a page shared with it (Section 37.9). The specification doesn't define the console's protocol,
    /// so this takes turns (Section 27.2) with one byte at the start of the page: the program stores it and
    /// sends, and the console sends back once it has read it.
    fn emit_putchar(&mut self) {
        self.emit_label(self.putchar);
        self.emit(Inst::La(T0, Symbol::Bss));
        self.emit(Inst::Memory(Op::Sb, Reg::R(FIRST_ARG), T0, 0));
        self.emit_constant(SYS_ARG0, CONSOLE);
        self.emit_syscall(SYS_SEND);
        self.emit(Inst::Branch(Op::Bne, STATUS, ZERO, self.fail));
        self.emit_wait(EVENT_DATA);
        self.emit_return();

        // faults, so that lost output is reported (Section 4.1)
        self.emit_label(self.fail);
        self.emit(Inst::System(Op::Break));
    }

    /// Where the thread starts: connects to the console if the program prints, then calls main and exits.
    /// main's result is dropped, because threads have no exit codes (Section 37.9).
    fn emit_start(&mut self) -> Label {
        let main = *self
            .functions
            .get("main")
            .expect("no main function");
        let start = self.asm.new_label("start");
        self.emit_label(start);

        if self.uses_putchar {
            self.asm.bss_size = PAGE_SIZE;
            self.emit_constant(SYS_ARG0, CONSOLE);
            self.emit(Inst::La(SYS_ARG1, Symbol::Bss));
            self.emit_syscall(SYS_CONNECT);
            self.emit(Inst::Branch(Op::Bne, STATUS, ZERO, self.fail));
            self.emit_wait(EVENT_CONNECTED);
        }

        self.emit(Inst::Jal(RA, main));
        self.emit_syscall(SYS_EXIT);
        start
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
