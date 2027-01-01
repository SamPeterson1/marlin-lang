// =============================================================================
// Copyright (C) 2027 Sam Peterson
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
use std::collections::HashSet;

use marlin_frontend::ast::BasicType;
use marlin_frontend::compiler::mir::BinaryOperator;
use marlin_frontend::compiler::mir::BlockTerminator;
use marlin_frontend::compiler::mir::CallInstruction;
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
use marlin_frontend::lexer::FloatSuffix;

use crate::struct_fields::ordered_fields;
use crate::vx_asm::Assembler;
use crate::vx_asm::Inst;
use crate::vx_asm::Label;
use crate::vx_asm::Op;
use crate::vx_asm::PAGE_SIZE;
use crate::vx_asm::Reg;
use crate::vx_asm::Symbol;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Where an lvalue is, in terms of the current frame. Offsets are from the frame pointer.
#[derive(Clone, Copy)]
enum Place {
    /// It is at this offset: a parameter or a variable.
    Frame(i32),
    /// Its address is stored at this offset.
    Pointer(i32),
}

pub struct VxCompiler<'a> {
    mir: &'a MirContext,
    asm: Assembler,
    functions: HashMap<String, Label>,
    putchar: Label,
    uses_putchar: bool,
    /// The floating-point remainder routine; None until something needs it.
    fmod: Option<Label>,
    /// The routines that convert between an f32 and an f64; None until something needs them.
    widen: Option<Label>,
    narrow: Option<Label>,
    /// Where a failed console connection ends.
    fail: Label,
    lvalues: HashMap<MirLValueId, Place>,
    /// The offset from the frame pointer that each rvalue is stored at: 8 bytes, or its size if it is in
    /// memory (see `is_in_memory`).
    rvalues: HashMap<MirRValueId, i32>,
    /// The label of each MIR block that has been reached so far.
    blocks: HashMap<MirBlockId, Label>,
    /// Bytes of the current frame in use for values and variables, which grow down from the frame pointer.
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
/// More temporaries. They are also argument registers, so these can't be used while arguments are in place.
const SCRATCH0: Reg = Reg::R(14);
const SCRATCH1: Reg = Reg::R(15);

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
            widen: None,
            narrow: None,
            fail,
            lvalues: HashMap::new(),
            rvalues: HashMap::new(),
            blocks: HashMap::new(),
            locals_size: 0,
            outgoing_size: 0,
        };

        // in order of name, so that the same program always gives the same image
        let fns = mir.fns();
        let mut fns: Vec<_> = fns.iter().collect();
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
        if let Some(widen) = compiler.widen {
            compiler.emit_widen(widen);
        }
        if let Some(narrow) = compiler.narrow {
            compiler.emit_narrow(narrow);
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

    /// Gets how many bytes a type takes in memory.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Panics
    /// If `ty` is a slice, which has no size.
    ///
    /// # Examples
    /// ```ignore
    /// Self::size_of(u32_ty); // 4
    /// ```
    fn size_of(ty: Ty) -> u32 {
        match &*ty {
            ResolvedType::Basic(BasicType::I64 | BasicType::U64 | BasicType::F64)
            | ResolvedType::Ptr(_) => 8,
            ResolvedType::Basic(BasicType::I32 | BasicType::U32 | BasicType::F32) => 4,
            ResolvedType::Basic(BasicType::I8 | BasicType::U8 | BasicType::Boolean) => 1,
            ResolvedType::Basic(BasicType::Void) => 0,
            ResolvedType::Array(array) => u32::try_from(array.size)
                .ok()
                .and_then(|size| size.checked_mul(Self::size_of(array.ty)))
                .expect("array is too long"),
            ResolvedType::Slice(_) => {
                panic!("a slice has no size, so it can only be used through a pointer")
            }
            ResolvedType::Struct(struct_ty) => {
                let end = ordered_fields(struct_ty)
                    .into_iter()
                    .fold(0, |end, (_, ty)| Self::field_end(end, ty));
                // so that the next struct in an array is aligned too
                end.checked_next_multiple_of(Self::align_of(ty))
                    .expect("struct is too large")
            }
        }
    }

    /// Gets what the address of a type must be a multiple of.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Panics
    /// If `ty` is a slice, which has no size.
    ///
    /// # Examples
    /// ```ignore
    /// Self::align_of(struct_ty); // for `struct S { a: u8, b: i32 }`, 4
    /// ```
    fn align_of(ty: Ty) -> u32 {
        match &*ty {
            ResolvedType::Array(array) => Self::align_of(array.ty),
            ResolvedType::Struct(struct_ty) => ordered_fields(struct_ty)
                .into_iter()
                .map(|(_, ty)| Self::align_of(ty))
                .max()
                .unwrap_or(1),
            // void has no size, but every address is a multiple of 1
            _ => Self::size_of(ty).max(1),
        }
    }

    /// Gets where a field ends in its struct.
    ///
    /// # Arguments
    /// - `previous_end`: where the field before it ends, or 0 for the first one.
    /// - `ty`: the field's type.
    ///
    /// # Panics
    /// If the offset does not fit in 32 bits.
    ///
    /// # Examples
    /// ```ignore
    /// Self::field_end(1, i32_ty); // 8, as it starts at 4
    /// ```
    fn field_end(previous_end: u32, ty: Ty) -> u32 {
        previous_end
            .checked_next_multiple_of(Self::align_of(ty))
            .and_then(|start| start.checked_add(Self::size_of(ty)))
            .expect("struct is too large")
    }

    /// Gets where a field starts in its struct.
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
    /// Self::field_offset(struct_ty, "b"); // for `struct S { a: u8, b: i32 }`, 4
    /// ```
    fn field_offset(ty: Ty, field_name: &str) -> i32 {
        let ResolvedType::Struct(struct_ty) = &*ty else {
            panic!("{ty:?} is not a struct");
        };
        let mut end = 0;
        for (name, ty) in ordered_fields(struct_ty) {
            end = Self::field_end(end, ty);
            if name == field_name {
                return (end - Self::size_of(ty)) as i32;
            }
        }
        unreachable!("checked by the type checker")
    }

    /// Checks whether a type is kept in memory because no register holds it: arrays, structs, and void, which
    /// is empty. A register that is said to hold such a value holds its address.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Examples
    /// ```ignore
    /// Self::is_in_memory(u32_ty); // false
    /// ```
    fn is_in_memory(ty: Ty) -> bool {
        matches!(
            &*ty,
            ResolvedType::Array(_) | ResolvedType::Struct(_) | ResolvedType::Basic(BasicType::Void)
        )
    }

    /// Checks whether a type is kept in floating-point registers, which only hold 64-bit floats.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Examples
    /// ```ignore
    /// Self::is_f64(u32_ty); // false
    /// ```
    fn is_f64(ty: Ty) -> bool {
        matches!(&*ty, ResolvedType::Basic(BasicType::F64))
    }

    /// Checks whether a type is a 32-bit float. No instruction works on those, so an integer register holds its
    /// 32 bits, and arithmetic converts it to an f64 and back.
    ///
    /// # Arguments
    /// - `ty`: the type.
    ///
    /// # Examples
    /// ```ignore
    /// Self::is_f32(u32_ty); // false
    /// ```
    fn is_f32(ty: Ty) -> bool {
        matches!(&*ty, ResolvedType::Basic(BasicType::F32))
    }

    /// Gets the type of an rvalue.
    ///
    /// # Arguments
    /// - `id`: the rvalue.
    ///
    /// # Examples
    /// ```ignore
    /// let ty = self.ty(unary.operand);
    /// ```
    fn ty(&self, id: MirRValueId) -> Ty {
        self.mir.rvalue(id).ty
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

    /// Puts the address of `offset` from the frame pointer in a register.
    ///
    /// # Arguments
    /// - `reg`: the register.
    /// - `offset`: the offset.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_frame_address(T0, offset);
    /// ```
    fn emit_frame_address(&mut self, reg: Reg, offset: i32) {
        match i8::try_from(offset) {
            Ok(offset) => self.emit(Inst::Immediate(Op::Addi, reg, FP, offset)),
            Err(_) => {
                self.emit_constant(reg, offset as i64);
                self.emit(Inst::Register(Op::Add, reg, reg, FP));
            }
        }
    }

    /// Gets where an lvalue is.
    ///
    /// # Arguments
    /// - `id`: the lvalue.
    ///
    /// # Panics
    /// If no instruction has defined it yet.
    ///
    /// # Examples
    /// ```ignore
    /// let place = self.place(load.lvalue);
    /// ```
    fn place(&self, id: MirLValueId) -> Place {
        *self
            .lvalues
            .get(&id)
            .unwrap_or_else(|| panic!("MIR lvalue {id:?} used before it is defined"))
    }

    /// Puts the address of an lvalue in a register.
    ///
    /// # Arguments
    /// - `id`: the lvalue.
    /// - `reg`: the register, which must be an integer one.
    ///
    /// # Panics
    /// If no instruction has defined `id` yet.
    ///
    /// # Examples
    /// ```ignore
    /// self.read_address(address_of.lvalue, T0);
    /// ```
    fn read_address(&mut self, id: MirLValueId, reg: Reg) {
        match self.place(id) {
            Place::Frame(offset) => self.emit_frame_address(reg, offset),
            Place::Pointer(offset) => self.emit_slot_load(reg, offset),
        }
    }

    /// Defines an lvalue that is wherever a register points.
    ///
    /// # Arguments
    /// - `id`: the lvalue.
    /// - `reg`: the register with its address.
    ///
    /// # Examples
    /// ```ignore
    /// self.define_address(deref.result, T0);
    /// ```
    fn define_address(&mut self, id: MirLValueId, reg: Reg) {
        let offset = self.reserve(8);
        self.lvalues
            .insert(id, Place::Pointer(offset));
        self.emit_slot_store(reg, offset);
    }

    /// Loads the value of `id` into `reg`, which must be of the right kind for its type.
    fn read(&mut self, id: MirRValueId, reg: Reg) {
        let offset = *self
            .rvalues
            .get(&id)
            .unwrap_or_else(|| panic!("MIR rvalue {id:?} used before it is defined"));
        if Self::is_in_memory(self.ty(id)) {
            self.emit_frame_address(reg, offset);
        } else {
            self.emit_slot_load(reg, offset);
        }
    }

    /// Loads the value of `id` into `int` or `float`, whichever its type needs, and returns that register.
    fn read_either(&mut self, id: MirRValueId, int: Reg, float: Reg) -> Reg {
        let reg = if Self::is_f64(self.ty(id)) {
            float
        } else {
            int
        };
        self.read(id, reg);
        reg
    }

    /// Stores `reg` as the value of `id`.
    fn define(&mut self, id: MirRValueId, reg: Reg) {
        let offset = self.reserve(8);
        self.rvalues.insert(id, offset);
        self.emit_slot_store(reg, offset);
    }

    /// Reserves the memory for an rvalue that is kept there.
    ///
    /// # Arguments
    /// - `id`: the rvalue.
    /// - `reg`: the register to put the memory's address in.
    ///
    /// # Examples
    /// ```ignore
    /// self.define_in_memory(load.result, T1);
    /// self.emit_copy(ty);
    /// ```
    fn define_in_memory(&mut self, id: MirRValueId, reg: Reg) {
        let offset = self.reserve(Self::size_of(self.ty(id)));
        self.rvalues.insert(id, offset);
        self.emit_frame_address(reg, offset);
    }

    /// The instructions that load and store a `ty` in memory.
    fn memory_ops(ty: Ty) -> (Op, Op) {
        match &*ty {
            ResolvedType::Basic(BasicType::I64 | BasicType::U64) | ResolvedType::Ptr(_) => {
                (Op::Ld, Op::Sd)
            }
            ResolvedType::Basic(BasicType::I32) => (Op::Lw, Op::Sw),
            ResolvedType::Basic(BasicType::U32 | BasicType::F32) => (Op::Lwu, Op::Sw),
            ResolvedType::Basic(BasicType::I8) => (Op::Lb, Op::Sb),
            ResolvedType::Basic(BasicType::U8 | BasicType::Boolean) => (Op::Lbu, Op::Sb),
            ResolvedType::Basic(BasicType::F64) => (Op::Fld, Op::Fsd),
            _ => panic!("no register holds a {ty:?}"),
        }
    }

    /// Copies a value that is kept in memory from where T0 points to where T1 points. Overwrites both.
    ///
    /// # Arguments
    /// - `ty`: the value's type.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(store.value, T0);
    /// self.read_address(store.lvalue, T1);
    /// self.emit_copy(ty);
    /// ```
    fn emit_copy(&mut self, ty: Ty) {
        let size = Self::size_of(ty);
        if size == 0 {
            return;
        }

        // the size is a multiple of the alignment
        let (load, store, step) = match Self::align_of(ty) {
            8 => (Op::Ld, Op::Sd, 8),
            4 => (Op::Lw, Op::Sw, 4),
            _ => (Op::Lb, Op::Sb, 1),
        };

        let next = self.asm.new_label("copy");
        self.emit_constant(SCRATCH0, size as i64);
        self.emit(Inst::Register(Op::Add, SCRATCH0, SCRATCH0, T0));
        self.emit_label(next);
        self.emit(Inst::Memory(load, SCRATCH1, T0, 0));
        self.emit(Inst::Memory(store, SCRATCH1, T1, 0));
        self.emit(Inst::Immediate(Op::Addi, T0, T0, step));
        self.emit(Inst::Immediate(Op::Addi, T1, T1, step));
        self.emit(Inst::Branch(Op::Bne, T0, SCRATCH0, next));
    }

    /// Registers hold a signed integer sign-extended, an unsigned one zero-extended, and a bool as 0 or 1.
    /// Wraps the result of 64-bit arithmetic in `reg` to that.
    fn emit_wrap(&mut self, ty: Ty, reg: Reg) {
        match &*ty {
            ResolvedType::Basic(BasicType::U8) => {
                self.emit(Inst::Immediate(Op::Slli, reg, reg, 56));
                self.emit(Inst::Immediate(Op::Srli, reg, reg, 56));
            }
            ResolvedType::Basic(BasicType::I8) => {
                self.emit(Inst::Immediate(Op::Slli, reg, reg, 56));
                self.emit(Inst::Immediate(Op::Srai, reg, reg, 56));
            }
            ResolvedType::Basic(BasicType::I32) => {
                self.emit(Inst::Immediate(Op::Slli, reg, reg, 32));
                self.emit(Inst::Immediate(Op::Srai, reg, reg, 32));
            }
            ResolvedType::Basic(BasicType::U32) => {
                self.emit(Inst::Immediate(Op::Slli, reg, reg, 32));
                self.emit(Inst::Immediate(Op::Srli, reg, reg, 32));
            }
            ResolvedType::Basic(BasicType::Boolean) => {
                self.emit(Inst::Immediate(Op::Andi, reg, reg, 1))
            }
            _ => {}
        }
    }

    /// Where each argument is passed: in a register, or at an offset into the stack arguments. Also returns
    /// the size of the stack arguments. A function that returns an array or a struct takes the address to
    /// write it to as an extra first argument.
    fn argument_places(args: &[Ty], ret_ty: Ty) -> (Vec<Result<Reg, u32>>, u32) {
        let (mut ints, mut floats, mut stack_size) = (0, 0, 0);
        if let ResolvedType::Array(_) | ResolvedType::Struct(_) = &*ret_ty {
            ints += 1;
        }
        let places = args
            .iter()
            .map(|ty| {
                let (count, reg): (_, fn(u8) -> Reg) = if Self::is_f64(*ty) {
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

    /// The frame, from the top: stack arguments, saved r1 and r16 (which r16 points to), values and variables,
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

        let mir = self.mir;
        let ret_slot = if let ResolvedType::Array(_) | ResolvedType::Struct(_) = &*fn_item.ret_ty {
            let offset = self.reserve(8);
            self.emit_slot_store(Reg::R(FIRST_ARG), offset);
            Some(offset)
        } else {
            None
        };

        // all of them are saved first, because copying one in memory overwrites argument registers
        let types: Vec<Ty> = fn_item
            .args
            .iter()
            .map(|arg| mir.lvalue(*arg).ty)
            .collect();
        for (arg, place) in fn_item
            .args
            .iter()
            .zip(Self::argument_places(&types, fn_item.ret_ty).0)
        {
            let reg = place.unwrap_or_else(|offset| {
                self.emit_slot_load(T0, 16 + offset as i32);
                T0
            });
            let offset = self.reserve(8);
            self.emit_slot_store(reg, offset);
            self.lvalues
                .insert(*arg, Place::Frame(offset));
        }
        // the caller passed the address of its own copy
        for (arg, ty) in fn_item.args.iter().zip(types) {
            if Self::is_in_memory(ty)
                && let Place::Frame(address) = self.place(*arg)
            {
                let offset = self.reserve(Self::size_of(ty));
                self.lvalues
                    .insert(*arg, Place::Frame(offset));
                self.emit_slot_load(T0, address);
                self.emit_frame_address(T1, offset);
                self.emit_copy(ty);
            }
        }

        for variable in &fn_item.variables {
            let offset = self.reserve(Self::size_of(mir.lvalue(*variable).ty));
            self.lvalues
                .insert(*variable, Place::Frame(offset));
        }

        // following the jumps reaches a value's definition before its uses, and skips blocks that never run
        let mut emitted = HashSet::new();
        let mut pending = vec![fn_item.body];
        while let Some(id) = pending.pop() {
            if !emitted.insert(id) {
                continue;
            }
            let label = self.block(id);
            self.emit_label(label);

            let block = mir.block(id);
            for instruction in &block.instructions {
                self.emit_instruction(instruction);
            }

            match &block.terminator {
                BlockTerminator::Jump(jump) => {
                    let dest = self.block(jump.dest);
                    self.emit_jump(dest);
                    pending.push(jump.dest);
                }
                BlockTerminator::Branch(branch) => {
                    // a branch only reaches 127 instructions, so it skips a jump, which reaches 32767
                    let otherwise = self.block(branch.otherwise);
                    let skip = self.asm.new_label("then");
                    self.read(branch.condition, T0);
                    self.emit(Inst::Branch(Op::Bne, T0, ZERO, skip));
                    self.emit(Inst::Jal(ZERO, otherwise));
                    self.emit_label(skip);
                    let then = self.block(branch.then);
                    self.emit_jump(then);
                    pending.extend([branch.otherwise, branch.then]);
                }
                BlockTerminator::Return(ret) => {
                    if let Some(offset) = ret_slot {
                        self.read(ret.value, T0);
                        self.emit_slot_load(T1, offset);
                        self.emit_copy(fn_item.ret_ty);
                    } else {
                        self.read_either(ret.value, Reg::R(FIRST_ARG), Reg::F(FIRST_ARG));
                    }
                    self.emit(Inst::OneSource(Op::Mv, SP, FP));
                    self.emit(Inst::Memory(Op::Ld, FP, SP, 0));
                    self.emit(Inst::Memory(Op::Ld, RA, SP, 8));
                    self.emit(Inst::Immediate(Op::Addi, SP, SP, 16));
                    self.emit_return();
                }
            }
        }

        let frame_size = (self.locals_size + self.outgoing_size).next_multiple_of(16) as i32;
        self.asm.insts[frame_size_at] = Inst::Wide(Op::Li, T0, (-frame_size >> 16) as i16);
        self.asm.insts[frame_size_at + 1] = Inst::Wide(Op::Lsi, T0, -frame_size as i16);
    }

    fn emit_return(&mut self) {
        self.emit(Inst::Immediate(Op::Jalr, ZERO, RA, 0));
    }

    /// Gets the label of a MIR block, which is made the first time.
    ///
    /// # Arguments
    /// - `id`: the block.
    ///
    /// # Examples
    /// ```ignore
    /// let dest = self.block(jump.dest);
    /// ```
    fn block(&mut self, id: MirBlockId) -> Label {
        *self
            .blocks
            .entry(id)
            .or_insert_with(|| self.asm.new_label("block"))
    }

    fn emit_instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::Constant(constant) => {
                let value = match &constant.literal {
                    Literal::Int(value, _) => *value as i64,
                    // a slot holds the same 8 bytes whichever kind of register stores it
                    Literal::Float(value, FloatSuffix::F64) => value.to_bits() as i64,
                    Literal::Float(value, FloatSuffix::F32) => {
                        (value.into_inner() as f32).to_bits() as i64
                    }
                    Literal::Bool(value) => *value as i64,
                    Literal::String(value) => {
                        let symbol = self
                            .asm
                            .add_rodata([value.as_bytes(), b"\0"].concat());
                        self.emit(Inst::La(T0, symbol));
                        return self.define(constant.result, T0);
                    }
                    Literal::Struct(struct_literal) => {
                        let struct_ty = self.ty(constant.result);
                        let offset = self.reserve(Self::size_of(struct_ty));
                        self.rvalues
                            .insert(constant.result, offset);
                        for (field_name, field) in &struct_literal.fields {
                            let ty = self.ty(*field);
                            let offset = offset + Self::field_offset(struct_ty, field_name);
                            let value = self.read_either(*field, T0, FT0);
                            if Self::is_in_memory(ty) {
                                self.emit_frame_address(T1, offset);
                                self.emit_copy(ty);
                            } else {
                                self.emit_frame_access(Self::memory_ops(ty).1, value, offset);
                            }
                        }
                        return;
                    }
                };
                self.emit_constant(T0, value);
                // -2^31 is the negation of 2^31, which is not an i32
                if let Literal::Int(..) = constant.literal {
                    self.emit_wrap(self.ty(constant.result), T0);
                }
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
                match (unary.operator, &*ty) {
                    (UnaryOperator::Neg, ResolvedType::Basic(BasicType::F32)) => {
                        self.emit_constant(ADDR, 1 << 31);
                        self.emit(Inst::Register(Op::Xor, operand, operand, ADDR))
                    }
                    (UnaryOperator::Neg, ResolvedType::Basic(BasicType::F64)) => {
                        self.emit(Inst::OneSource(Op::Fneg, operand, operand))
                    }
                    (UnaryOperator::Neg, _) => {
                        self.emit(Inst::OneSource(Op::Neg, operand, operand));
                        self.emit_wrap(ty, operand);
                    }
                    // logical on a bool, bitwise on the rest
                    (UnaryOperator::Not, ResolvedType::Basic(BasicType::Boolean)) => {
                        self.emit(Inst::Immediate(Op::Xori, operand, operand, 1))
                    }
                    (UnaryOperator::Not, ResolvedType::Basic(BasicType::F32 | BasicType::F64)) => {
                        panic!("Not is not defined on floats")
                    }
                    (UnaryOperator::Not, _) => {
                        self.emit(Inst::OneSource(Op::Not, operand, operand));
                        self.emit_wrap(ty, operand);
                    }
                }
                self.define(unary.result, operand);
            }

            // a pointer to a slice does not hold its length
            Instruction::Cast(cast) => {
                let (from, to) = (self.ty(cast.operand), self.ty(cast.result));
                self.read_either(cast.operand, T0, FT0);
                if from == to {
                    // nothing to convert
                } else if to.is_float() {
                    if Self::is_f32(from) {
                        self.emit_call_widen();
                    } else if from.is_integer() {
                        if Self::is_f32(to) {
                            self.emit_shorten(from);
                        }
                        self.emit_int_to_double(from);
                    }
                    if Self::is_f32(to) {
                        self.emit_call_narrow();
                    }
                } else if from.is_float() {
                    if Self::is_f32(from) {
                        self.emit_call_widen();
                    }
                    self.emit_double_to_integer(to);
                } else {
                    self.emit_wrap(to, T0);
                }
                self.define(cast.result, if Self::is_f64(to) { FT0 } else { T0 });
            }

            Instruction::Load(load) => {
                let ty = self.ty(load.result);
                if Self::is_in_memory(ty) {
                    self.read_address(load.lvalue, T0);
                    self.define_in_memory(load.result, T1);
                    return self.emit_copy(ty);
                }

                let reg = if Self::is_f64(ty) { FT0 } else { T0 };
                let load_op = Self::memory_ops(ty).0;
                match self.place(load.lvalue) {
                    Place::Frame(offset) => self.emit_frame_access(load_op, reg, offset),
                    Place::Pointer(offset) => {
                        self.emit_slot_load(T0, offset);
                        self.emit(Inst::Memory(load_op, reg, T0, 0));
                    }
                }
                self.define(load.result, reg);
            }

            Instruction::Store(store) => {
                let ty = self.ty(store.value);
                if Self::is_in_memory(ty) {
                    self.read(store.value, T0);
                    self.read_address(store.lvalue, T1);
                    return self.emit_copy(ty);
                }

                let value = self.read_either(store.value, T1, FT0);
                let store_op = Self::memory_ops(ty).1;
                match self.place(store.lvalue) {
                    Place::Frame(offset) => self.emit_frame_access(store_op, value, offset),
                    Place::Pointer(offset) => {
                        self.emit_slot_load(T0, offset);
                        self.emit(Inst::Memory(store_op, value, T0, 0));
                    }
                }
            }

            Instruction::AddressOf(address_of) => {
                self.read_address(address_of.lvalue, T0);
                self.define(address_of.result, T0);
            }

            Instruction::Deref(deref) => {
                self.read(deref.ptr, T0);
                self.define_address(deref.result, T0);
            }

            Instruction::Index(index) => {
                let element_size = Self::size_of(self.mir.lvalue(index.result).ty);
                self.read_address(index.array, T0);
                self.read(index.index, T1);
                if element_size != 1 {
                    self.emit_constant(ADDR, element_size as i64);
                    self.emit(Inst::Register(Op::Mul, T1, T1, ADDR));
                }
                self.emit(Inst::Register(Op::Add, T0, T0, T1));
                self.define_address(index.result, T0);
            }

            Instruction::Field(field) => {
                let field_offset =
                    Self::field_offset(self.mir.lvalue(field.value).ty, &field.field_name);
                match self.place(field.value) {
                    Place::Frame(offset) => {
                        self.lvalues
                            .insert(field.result, Place::Frame(offset + field_offset));
                    }
                    Place::Pointer(offset) => {
                        self.emit_slot_load(T0, offset);
                        self.emit_constant(ADDR, field_offset as i64);
                        self.emit(Inst::Register(Op::Add, T0, T0, ADDR));
                        self.define_address(field.result, T0);
                    }
                }
            }
        }
    }

    fn emit_call(&mut self, call: &CallInstruction) {
        let label = *self
            .functions
            .get(&call.fn_name)
            .unwrap_or_else(|| panic!("call to undefined function {}", call.fn_name));
        self.uses_putchar |= label == self.putchar;

        let ret_ty = self.ty(call.dest);
        let types: Vec<Ty> = call
            .arguments
            .iter()
            .map(|arg| self.ty(*arg))
            .collect();
        let (places, stack_size) = Self::argument_places(&types, ret_ty);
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
        if let ResolvedType::Array(_) | ResolvedType::Struct(_) = &*ret_ty {
            self.define_in_memory(call.dest, Reg::R(FIRST_ARG));
        } else if Self::is_in_memory(ret_ty) {
            // void, so nothing is written there
            self.define_in_memory(call.dest, ADDR);
        }
        self.emit(Inst::Jal(RA, label));

        if Self::is_f64(ret_ty) {
            self.define(call.dest, Reg::F(FIRST_ARG));
        } else if !Self::is_in_memory(ret_ty) {
            self.define(call.dest, Reg::R(FIRST_ARG));
        }
    }

    /// Returns the register the result is in.
    fn emit_binary(
        &mut self,
        operator: BinaryOperator,
        left: MirRValueId,
        right: MirRValueId,
    ) -> Reg {
        let ty = self.ty(left);

        if ty.is_float() {
            if Self::is_f32(ty) {
                self.read(right, T0);
                self.emit_call_widen();
                self.emit(Inst::OneSource(Op::Fmv, FT1, FT0));
                self.read(left, T0);
                self.emit_call_widen();
            } else {
                self.read(left, FT0);
                self.read(right, FT1);
            }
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
                    return self.emit_float_result(ty);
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
                    panic!("{operator:?} is not defined on floats")
                }
            };
            self.emit(Inst::Register(op, dst, l, r));
            return if dst == FT0 {
                self.emit_float_result(ty)
            } else {
                dst
            };
        }

        self.read(left, T0);
        self.read(right, T1);
        // a u32 is positive as a 64-bit signed number, so only u64 needs the unsigned instructions
        let (div, rem, shr, slt) = if let ResolvedType::Basic(BasicType::U64) = &*ty {
            (Op::Divu, Op::Remu, Op::Srl, Op::Sltu)
        } else {
            (Op::Div, Op::Rem, Op::Sra, Op::Slt)
        };
        let (op, l, r) = match operator {
            BinaryOperator::Add => (Op::Add, T0, T1),
            BinaryOperator::Sub => (Op::Sub, T0, T1),
            BinaryOperator::Mul => (Op::Mul, T0, T1),
            BinaryOperator::Div => (div, T0, T1),
            BinaryOperator::Rem => (rem, T0, T1),
            BinaryOperator::BitAnd => (Op::And, T0, T1),
            BinaryOperator::BitOr => (Op::Or, T0, T1),
            BinaryOperator::BitXor | BinaryOperator::Eq | BinaryOperator::Ne => (Op::Xor, T0, T1),
            BinaryOperator::Shl => (Op::Sll, T0, T1),
            BinaryOperator::Shr => (shr, T0, T1),
            BinaryOperator::Lt | BinaryOperator::Ge => (slt, T0, T1),
            BinaryOperator::Gt | BinaryOperator::Le => (slt, T1, T0),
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

    /// Puts the result of floating-point arithmetic where its type is kept. An f64 has more than twice the
    /// precision of an f32, so rounding to it first does not change the result.
    ///
    /// # Arguments
    /// - `ty`: the type of the operands. The result is in FT0.
    ///
    /// # Returns
    /// The register the result is in.
    ///
    /// # Examples
    /// ```ignore
    /// return self.emit_float_result(ty);
    /// ```
    fn emit_float_result(&mut self, ty: Ty) -> Reg {
        if Self::is_f32(ty) {
            self.emit_call_narrow();
            T0
        } else {
            FT0
        }
    }

    /// Converts the f32 in T0 to an f64, in FT0. Overwrites T1, ADDR and FT2.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(cast.operand, T0);
    /// self.emit_call_widen();
    /// self.define(cast.result, FT0);
    /// ```
    fn emit_call_widen(&mut self) {
        let widen = *self
            .widen
            .get_or_insert_with(|| self.asm.new_label("widen"));
        self.emit(Inst::Jal(RA, widen));
    }

    /// Converts the f64 in FT0 to the nearest f32, in T0. Overwrites T1, ADDR, FT0, FT2 and the scratch registers.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(cast.operand, FT0);
    /// self.emit_call_narrow();
    /// self.define(cast.result, T0);
    /// ```
    fn emit_call_narrow(&mut self) {
        let narrow = *self
            .narrow
            .get_or_insert_with(|| self.asm.new_label("narrow"));
        self.emit(Inst::Jal(RA, narrow));
    }

    /// Emits the routine that `emit_call_widen` calls.
    ///
    /// # Arguments
    /// - `label`: where it starts.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_widen(widen);
    /// ```
    fn emit_widen(&mut self, label: Label) {
        let finite = self.asm.new_label("widen_finite");
        let (magnitude, sign) = (T1, T0);

        self.emit_label(label);
        // the f32's fields, where an f64 has them
        self.emit(Inst::Immediate(Op::Slli, magnitude, T0, 33));
        self.emit(Inst::Immediate(Op::Srli, magnitude, magnitude, 4));
        self.emit(Inst::Immediate(Op::Srli, sign, T0, 31));
        self.emit(Inst::Immediate(Op::Slli, sign, sign, 63));

        // that is too small by the difference between the exponents' biases, even if it is subnormal
        self.emit(Inst::OneSource(Op::Fmvfx, FT0, magnitude));
        self.emit_constant(ADDR, 2f64.powi(1023 - 127).to_bits() as i64);
        self.emit(Inst::OneSource(Op::Fmvfx, FT2, ADDR));
        self.emit(Inst::Register(Op::Fmul, FT0, FT0, FT2));

        // infinity and NaN have the largest exponent in both
        self.emit_constant(ADDR, 0xff << 52);
        self.emit(Inst::Register(Op::Slt, ADDR, magnitude, ADDR));
        self.emit(Inst::Branch(Op::Bne, ADDR, ZERO, finite));
        self.emit_constant(ADDR, 0x7ff << 52);
        self.emit(Inst::Register(Op::Or, magnitude, magnitude, ADDR));
        self.emit(Inst::OneSource(Op::Fmvfx, FT0, magnitude));

        self.emit_label(finite);
        self.emit(Inst::OneSource(Op::Fmvxf, magnitude, FT0));
        self.emit(Inst::Register(Op::Or, magnitude, magnitude, sign));
        self.emit(Inst::OneSource(Op::Fmvfx, FT0, magnitude));
        self.emit_return();
    }

    /// Emits the routine that `emit_call_narrow` calls. It rounds to even if two are as near.
    ///
    /// # Arguments
    /// - `label`: where it starts.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_narrow(narrow);
    /// ```
    fn emit_narrow(&mut self, label: Label) {
        let subnormal = self.asm.new_label("narrow_subnormal");
        let infinite = self.asm.new_label("narrow_infinite");
        let nan = self.asm.new_label("narrow_nan");
        let done = self.asm.new_label("narrow_done");
        let (sign, magnitude) = (SCRATCH0, T1);

        self.emit_label(label);
        self.emit(Inst::OneSource(Op::Fmvxf, sign, FT0));
        self.emit(Inst::Immediate(Op::Srli, sign, sign, 63));
        self.emit(Inst::Immediate(Op::Slli, sign, sign, 31));
        self.emit(Inst::OneSource(Op::Fabs, FT0, FT0));
        self.emit(Inst::OneSource(Op::Fmvxf, magnitude, FT0));

        self.emit(Inst::Register(Op::Feq, T0, FT0, FT0));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, nan));
        // halfway between the largest f32 and 2^128, which would be the next one
        self.emit_constant(ADDR, (2f64.powi(128) - 2f64.powi(103)).to_bits() as i64);
        self.emit(Inst::Branch(Op::Bge, magnitude, ADDR, infinite));
        self.emit_constant(ADDR, 2f64.powi(-126).to_bits() as i64);
        self.emit(Inst::Register(Op::Slt, T0, magnitude, ADDR));
        self.emit(Inst::Branch(Op::Bne, T0, ZERO, subnormal));

        // add just under half of what the last bit that is kept is worth, or exactly half if that bit is set
        self.emit(Inst::Immediate(Op::Srli, T0, magnitude, 29));
        self.emit(Inst::Immediate(Op::Andi, T0, T0, 1));
        self.emit(Inst::Register(Op::Add, T0, T0, magnitude));
        self.emit_constant(ADDR, (1 << 28) - 1 - ((1023 - 127) << 52));
        self.emit(Inst::Register(Op::Add, T0, T0, ADDR));
        self.emit(Inst::Immediate(Op::Srli, T0, T0, 29));
        self.emit_jump(done);

        // the last bit of 2^-97 is worth 2^-149, as that of a subnormal f32 is, so the addition rounds to it
        self.emit_label(subnormal);
        self.emit_constant(ADDR, 2f64.powi(-97).to_bits() as i64);
        self.emit(Inst::OneSource(Op::Fmvfx, FT2, ADDR));
        self.emit(Inst::Register(Op::Fadd, FT0, FT0, FT2));
        self.emit(Inst::OneSource(Op::Fmvxf, T0, FT0));
        self.emit(Inst::Register(Op::Sub, T0, T0, ADDR));
        self.emit_jump(done);

        self.emit_label(infinite);
        self.emit_constant(T0, f32::INFINITY.to_bits() as i64);
        self.emit_jump(done);

        self.emit_label(nan);
        self.emit_constant(T0, f32::NAN.to_bits() as i64);

        self.emit_label(done);
        self.emit(Inst::Register(Op::Or, T0, T0, sign));
        self.emit_return();
    }

    /// Makes the integer in T0 fit in the 53 bits of an f64 without changing which f32 is nearest, so that
    /// converting it to an f64 on the way to an f32 does not round twice. If it needs more than 53 bits, its low 11
    /// are replaced by one that says whether any of them were set.
    ///
    /// # Arguments
    /// - `ty`: the integer's type.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_shorten(ty);
    /// self.emit_int_to_double(ty);
    /// self.emit_call_narrow();
    /// ```
    fn emit_shorten(&mut self, ty: Ty) {
        if Self::size_of(ty) < 8 {
            return;
        }
        let short = self.asm.new_label("shorten_done");

        // the high bits are all 0, or all 1 if it is negative
        if ty.is_unsigned() {
            self.emit(Inst::Immediate(Op::Srli, T1, T0, 53));
        } else {
            self.emit(Inst::Immediate(Op::Srai, T1, T0, 53));
            self.emit(Inst::Immediate(Op::Srai, ADDR, T0, 63));
            self.emit(Inst::Register(Op::Xor, T1, T1, ADDR));
        }
        self.emit(Inst::Branch(Op::Beq, T1, ZERO, short));

        // the sum carries into bit 11 if any of the low 11 are set
        self.emit_constant(ADDR, 0x7ff);
        self.emit(Inst::Register(Op::And, T1, T0, ADDR));
        self.emit(Inst::Register(Op::Add, T1, T1, ADDR));
        self.emit(Inst::Register(Op::Or, T0, T0, T1));
        self.emit_constant(ADDR, !0x7ff);
        self.emit(Inst::Register(Op::And, T0, T0, ADDR));
        self.emit_label(short);
    }

    /// Converts the integer in T0 to the nearest double, in FT0. It converts the halves of the integer
    /// separately, by making them the low bits of a large double, and then subtracts what that added.
    ///
    /// # Arguments
    /// - `ty`: the integer's type.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(cast.operand, T0);
    /// self.emit_int_to_double(ty);
    /// self.define(cast.result, FT0);
    /// ```
    fn emit_int_to_double(&mut self, ty: Ty) {
        let (two_52, two_84) = (2f64.powi(52), 2f64.powi(84));
        let is_unsigned = ty.is_unsigned();
        let two_63 = if is_unsigned { 0.0 } else { 2f64.powi(63) };

        // FT1 = 2^52 + the low half
        self.emit_constant(ADDR, u32::MAX as i64);
        self.emit(Inst::Register(Op::And, T1, T0, ADDR));
        self.emit_constant(ADDR, two_52.to_bits() as i64);
        self.emit(Inst::Register(Op::Or, T1, T1, ADDR));
        self.emit(Inst::OneSource(Op::Fmvfx, FT1, T1));

        // FT0 = 2^84 + 2^63 + the high half, whose sign the 2^63 removes. Unsigned ones do without it
        if is_unsigned {
            self.emit(Inst::Immediate(Op::Srli, T0, T0, 32));
        } else {
            self.emit(Inst::Immediate(Op::Srai, T0, T0, 32));
            self.emit_constant(ADDR, 1 << 31);
            self.emit(Inst::Register(Op::Add, T0, T0, ADDR));
        }
        self.emit_constant(ADDR, two_84.to_bits() as i64);
        self.emit(Inst::Register(Op::Or, T0, T0, ADDR));
        self.emit(Inst::OneSource(Op::Fmvfx, FT0, T0));

        // only the last addition rounds
        self.emit_constant(ADDR, (two_84 + two_63 + two_52).to_bits() as i64);
        self.emit(Inst::OneSource(Op::Fmvfx, FT2, ADDR));
        self.emit(Inst::Register(Op::Fsub, FT0, FT0, FT2));
        self.emit(Inst::Register(Op::Fadd, FT0, FT0, FT1));
    }

    /// Converts the double in FT0 to an integer type, in T0. It rounds toward zero, and gives the nearest
    /// integer if the double does not fit, or 0 for NaN.
    ///
    /// # Arguments
    /// - `ty`: the integer type.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(cast.operand, FT0);
    /// self.emit_double_to_integer(self.ty(cast.result));
    /// self.define(cast.result, T0);
    /// ```
    fn emit_double_to_integer(&mut self, ty: Ty) {
        match &*ty {
            ResolvedType::Basic(BasicType::I8) => {
                self.emit_double_to_int();
                self.emit_clamp(i8::MIN as i64, i8::MAX as i64);
            }
            ResolvedType::Basic(BasicType::U8) => {
                self.emit_double_to_int();
                self.emit_clamp(0, u8::MAX as i64);
            }
            ResolvedType::Basic(BasicType::I32) => {
                self.emit_double_to_int();
                self.emit_clamp(i32::MIN as i64, i32::MAX as i64);
            }
            ResolvedType::Basic(BasicType::U32) => {
                self.emit_double_to_int();
                self.emit_clamp(0, u32::MAX as i64);
            }
            ResolvedType::Basic(BasicType::U64) => {
                // 2^63 or more does not fit in an i64, so FT2 holds that bit while the rest is converted
                let small = self.asm.new_label("cast_small");
                self.emit(Inst::OneSource(Op::Fmvfx, FT2, ZERO));
                self.emit_constant(ADDR, 2f64.powi(63).to_bits() as i64);
                self.emit(Inst::OneSource(Op::Fmvfx, FT1, ADDR));
                self.emit(Inst::Register(Op::Fle, T0, FT1, FT0));
                self.emit(Inst::Branch(Op::Beq, T0, ZERO, small));
                self.emit(Inst::Register(Op::Fsub, FT0, FT0, FT1));
                self.emit_constant(ADDR, i64::MIN);
                self.emit(Inst::OneSource(Op::Fmvfx, FT2, ADDR));
                self.emit_label(small);

                self.emit_double_to_int();
                self.emit_clamp(0, i64::MAX);
                self.emit(Inst::OneSource(Op::Fmvxf, T1, FT2));
                self.emit(Inst::Register(Op::Or, T0, T0, T1));
            }
            _ => self.emit_double_to_int(),
        }
    }

    /// Replaces the i64 in T0 by the nearest one in a range.
    ///
    /// # Arguments
    /// - `min`: the smallest i64 in the range.
    /// - `max`: the largest one.
    ///
    /// # Examples
    /// ```ignore
    /// self.emit_clamp(0, u32::MAX as i64);
    /// ```
    fn emit_clamp(&mut self, min: i64, max: i64) {
        let above_min = self.asm.new_label("clamp_above_min");
        let below_max = self.asm.new_label("clamp_below_max");
        self.emit_constant(ADDR, min);
        self.emit(Inst::Branch(Op::Bge, T0, ADDR, above_min));
        self.emit(Inst::OneSource(Op::Mv, T0, ADDR));
        self.emit_label(above_min);
        self.emit_constant(ADDR, max);
        self.emit(Inst::Branch(Op::Bge, ADDR, T0, below_max));
        self.emit(Inst::OneSource(Op::Mv, T0, ADDR));
        self.emit_label(below_max);
    }

    /// Converts the double in FT0 to an i64, in T0. It rounds toward zero, and gives the nearest integer
    /// if the double does not fit, or 0 for NaN.
    ///
    /// # Examples
    /// ```ignore
    /// self.read(cast.operand, FT0);
    /// self.emit_double_to_int();
    /// self.define(cast.result, T0);
    /// ```
    fn emit_double_to_int(&mut self) {
        let (bits, shift, value) = (T1, SCRATCH0, SCRATCH1);
        let zero = self.asm.new_label("cast_zero");
        let too_large = self.asm.new_label("cast_too_large");
        let shift_left = self.asm.new_label("cast_shift_left");
        let sign = self.asm.new_label("cast_sign");
        let done = self.asm.new_label("cast_done");

        self.emit(Inst::OneSource(Op::Fmvxf, bits, FT0));
        self.emit(Inst::Register(Op::Feq, T0, FT0, FT0));
        self.emit(Inst::Branch(Op::Beq, T0, ZERO, zero));

        // the double is a 53-bit integer, times 2 to the power of the exponent minus 1075
        self.emit(Inst::Immediate(Op::Srai, shift, bits, 52));
        self.emit_constant(ADDR, 0x7ff);
        self.emit(Inst::Register(Op::And, shift, shift, ADDR));
        self.emit_constant(ADDR, -1075);
        self.emit(Inst::Register(Op::Add, shift, shift, ADDR));
        self.emit_constant(ADDR, (1 << 52) - 1);
        self.emit(Inst::Register(Op::And, value, bits, ADDR));
        self.emit_constant(ADDR, 1 << 52);
        self.emit(Inst::Register(Op::Or, value, value, ADDR));

        // 2^63 or more
        self.emit(Inst::Wide(Op::Li, ADDR, 11));
        self.emit(Inst::Branch(Op::Bge, shift, ADDR, too_large));
        self.emit(Inst::Branch(Op::Bge, shift, ZERO, shift_left));
        // less than 1
        self.emit(Inst::OneSource(Op::Neg, shift, shift));
        self.emit(Inst::Wide(Op::Li, ADDR, 53));
        self.emit(Inst::Branch(Op::Bge, shift, ADDR, zero));
        self.emit(Inst::Register(Op::Sra, T0, value, shift));
        self.emit_jump(sign);

        self.emit_label(shift_left);
        self.emit(Inst::Register(Op::Sll, T0, value, shift));
        self.emit_label(sign);
        self.emit(Inst::Branch(Op::Bge, bits, ZERO, done));
        self.emit(Inst::OneSource(Op::Neg, T0, T0));
        self.emit_jump(done);

        self.emit_label(too_large);
        self.emit_constant(T0, i64::MAX);
        self.emit(Inst::Branch(Op::Bge, bits, ZERO, done));
        self.emit_constant(T0, i64::MIN);
        self.emit_jump(done);

        self.emit_label(zero);
        self.emit(Inst::Wide(Op::Li, T0, 0));
        self.emit_label(done);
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
