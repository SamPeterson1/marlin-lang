// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// VisionVX instructions and image format.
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

use std::fmt;
use std::fmt::Display;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// The opcodes the backend uses (Appendix C). The mnemonic is the name in lower case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Op {
    Break = 0x02,
    Syscall = 0x03,
    Add = 0x10,
    Sub = 0x11,
    Mul = 0x12,
    Div = 0x13,
    Divu = 0x14,
    Rem = 0x15,
    Remu = 0x16,
    Neg = 0x17,
    Addi = 0x18,
    And = 0x20,
    Or = 0x21,
    Xor = 0x22,
    Not = 0x23,
    Andi = 0x24,
    Xori = 0x26,
    Sll = 0x30,
    Srl = 0x31,
    Sra = 0x32,
    Slli = 0x38,
    Srli = 0x39,
    Srai = 0x3A,
    Lb = 0x40,
    Lbu = 0x41,
    Lw = 0x44,
    Lwu = 0x45,
    Ld = 0x46,
    Li = 0x48,
    Lsi = 0x49,
    Sb = 0x50,
    Sw = 0x52,
    Sd = 0x53,
    Slt = 0x60,
    Sltu = 0x61,
    Sltiu = 0x63,
    Beq = 0x70,
    Bne = 0x71,
    Bge = 0x73,
    Jal = 0x80,
    Jalr = 0x81,
    Mv = 0x88,
    Fadd = 0xA0,
    Fsub = 0xA1,
    Fmul = 0xA2,
    Fdiv = 0xA3,
    Fneg = 0xA5,
    Fabs = 0xA6,
    Feq = 0xB0,
    Flt = 0xB1,
    Fle = 0xB2,
    Fld = 0xC0,
    Fsd = 0xC1,
    Fmv = 0xD0,
    Fmvxf = 0xD1,
    Fmvfx = 0xD2,
}

/// An integer (r0 to r31) or floating-point (f0 to f31) register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reg {
    R(u8),
    F(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label(usize);

/// Something outside the text, whose address is only known once the text is complete.
#[derive(Clone, Copy, Debug)]
pub enum Symbol {
    /// An index into the assembler's rodata.
    Rodata(usize),
    /// The start of the bss, which is page-aligned.
    Bss,
}

/// The operand forms of Section 3.1.
#[derive(Clone, Copy, Debug)]
pub enum Inst {
    /// Not an instruction: marks where a label is.
    Label(Label),
    System(Op),
    /// op dst, src1, src2
    Register(Op, Reg, Reg, Reg),
    /// op dst, src1
    OneSource(Op, Reg, Reg),
    /// op dst, src1, imm8
    Immediate(Op, Reg, Reg, i8),
    /// op dst, [src1, imm8]; a store writes the value of dst
    Memory(Op, Reg, Reg, i8),
    /// op dst, imm16
    Wide(Op, Reg, i16),
    /// op dst, src1, label
    Branch(Op, Reg, Reg, Label),
    Jal(Reg, Label),
    /// Two instructions: li dst, high half; lsi dst, low half
    La(Reg, Symbol),
}

pub struct Assembler {
    pub insts: Vec<Inst>,
    label_names: Vec<String>,
    rodata: Vec<Vec<u8>>,
    pub bss_size: u32,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// log2 of the page size. Must match the port's page size, which is 4 KiB on the reference port (Appendix E).
const PAGE_SHIFT: u32 = 12;
pub const PAGE_SIZE: u32 = 1 << PAGE_SHIFT;

const IMAGE_MAGIC: u32 = 0x56584243;
const ABI_VERSION: u32 = 1;
const STACK_PAGES: u32 = 16;

impl Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&format!("{self:?}").to_lowercase())
    }
}

impl Reg {
    fn number(self) -> u8 {
        match self {
            Reg::R(number) | Reg::F(number) => number,
        }
    }
}

impl Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Reg::R(number) => write!(f, "r{number}"),
            Reg::F(number) => write!(f, "f{number}"),
        }
    }
}

impl Inst {
    fn size(&self) -> u32 {
        match self {
            Inst::Label(_) => 0,
            Inst::La(..) => 8,
            _ => 4,
        }
    }
}

fn align_to_page(size: u32) -> u32 {
    size.next_multiple_of(PAGE_SIZE)
}

impl Assembler {
    pub fn new() -> Self {
        Self {
            insts: vec![],
            label_names: vec![],
            rodata: vec![],
            bss_size: 0,
        }
    }

    pub fn new_label(&mut self, name: &str) -> Label {
        let id = self.label_names.len();
        // the number keeps labels unique, and apart from the mnemonics
        self.label_names
            .push(format!("{name}_{id}"));
        Label(id)
    }

    pub fn add_rodata(&mut self, bytes: Vec<u8>) -> Symbol {
        self.rodata.push(bytes);
        Symbol::Rodata(self.rodata.len() - 1)
    }

    /// The image a thread is created from (Chapter 6): header, text and rodata, with no padding.
    pub fn image(&self, entry: Label) -> Vec<u8> {
        let mut label_offsets = vec![None; self.label_names.len()];
        let mut text_size = 0;
        for inst in &self.insts {
            if let Inst::Label(label) = inst {
                label_offsets[label.0] = Some(text_size);
            }
            text_size += inst.size();
        }
        let offset_of = |label: Label| {
            label_offsets[label.0]
                .unwrap_or_else(|| panic!("label {} is never placed", self.label_names[label.0]))
        };

        let rodata = self.rodata.concat();
        let rodata_size = rodata.len() as u32;

        // page 0 is a guard; text, rodata and bss follow it, each starting on a page boundary (Section 22.4)
        let rodata_start = PAGE_SIZE + align_to_page(text_size);
        let address_of = |symbol: Symbol| match symbol {
            Symbol::Rodata(index) => {
                rodata_start
                    + self.rodata[..index]
                        .iter()
                        .map(|bytes| bytes.len() as u32)
                        .sum::<u32>()
            }
            Symbol::Bss => rodata_start + align_to_page(rodata_size),
        };

        let header = [
            IMAGE_MAGIC,
            ABI_VERSION,
            PAGE_SHIFT,
            offset_of(entry),
            text_size,
            rodata_size,
            0, /* data_size */
            self.bss_size,
            STACK_PAGES,
            0, /* flags */
            0,
            0, /* reserved */
        ];
        let mut image: Vec<u8> = header
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();

        let mut pc = 0;
        for inst in &self.insts {
            // offsets count instructions, from the branch or jump itself (Section 3.5)
            let distance = |label: Label| (offset_of(label) as i64 - pc as i64) / 4;
            let bytes = |op: Op, dst: Reg, src1: Reg, byte3: u8| {
                [op as u8, dst.number(), src1.number(), byte3]
            };
            let wide = |op: Op, dst: Reg, imm16: i16| {
                let [low, high] = imm16.to_le_bytes();
                [op as u8, dst.number(), low, high]
            };

            match *inst {
                Inst::Label(_) => {}
                Inst::System(op) => image.extend([op as u8, 0, 0, 0]),
                Inst::Register(op, dst, src1, src2) => {
                    image.extend(bytes(op, dst, src1, src2.number()))
                }
                Inst::OneSource(op, dst, src1) => image.extend(bytes(op, dst, src1, 0)),
                Inst::Immediate(op, dst, src1, imm8) | Inst::Memory(op, dst, src1, imm8) => {
                    image.extend(bytes(op, dst, src1, imm8 as u8))
                }
                Inst::Wide(op, dst, imm16) => image.extend(wide(op, dst, imm16)),
                Inst::Branch(op, left, right, label) => {
                    let offset = i8::try_from(distance(label)).expect("branch target out of range");
                    image.extend(bytes(op, left, right, offset as u8));
                }
                Inst::Jal(dst, label) => {
                    let offset = i16::try_from(distance(label))
                        .expect("jump target out of range: more than 128 KiB of code between them");
                    image.extend(wide(Op::Jal, dst, offset));
                }
                Inst::La(dst, symbol) => {
                    let address = address_of(symbol);
                    image.extend(wide(Op::Li, dst, (address >> 16) as i16));
                    image.extend(wide(Op::Lsi, dst, address as i16));
                }
            }
            pc += inst.size();
        }

        image.extend(rodata);
        image
    }

    /// The same program as text, for reading. The specification leaves the assembly syntax to the SDK.
    pub fn listing(&self, entry: Label) -> String {
        let name = |label: Label| &self.label_names[label.0];
        let mut lines = vec![
            "    .section .text".to_string(),
            format!("    .entry {}", name(entry)),
        ];

        for inst in &self.insts {
            lines.push(match *inst {
                Inst::Label(label) => format!("{}:", name(label)),
                Inst::System(op) => format!("    {op}"),
                Inst::Register(op, dst, src1, src2) => format!("    {op} {dst}, {src1}, {src2}"),
                Inst::OneSource(op, dst, src1) => format!("    {op} {dst}, {src1}"),
                Inst::Immediate(op, dst, src1, imm8) => format!("    {op} {dst}, {src1}, {imm8}"),
                Inst::Memory(op, dst, src1, imm8) => format!("    {op} {dst}, [{src1}, {imm8}]"),
                Inst::Wide(Op::Lsi, dst, imm16) => format!("    lsi {dst}, {:#x}", imm16 as u16),
                Inst::Wide(op, dst, imm16) => format!("    {op} {dst}, {imm16}"),
                Inst::Branch(op, left, right, label) => {
                    format!("    {op} {left}, {right}, {}", name(label))
                }
                Inst::Jal(dst, label) => format!("    jal {dst}, {}", name(label)),
                Inst::La(dst, Symbol::Rodata(index)) => format!("    la {dst}, rodata_{index}"),
                Inst::La(dst, Symbol::Bss) => format!("    la {dst}, bss"),
            });
        }

        if !self.rodata.is_empty() {
            lines.push("    .section .rodata".to_string());
        }
        for (index, bytes) in self.rodata.iter().enumerate() {
            let bytes: Vec<String> = bytes
                .iter()
                .map(|byte| byte.to_string())
                .collect();
            lines.push(format!("rodata_{index}:\n    .byte {}", bytes.join(", ")));
        }
        if self.bss_size > 0 {
            lines.push(format!(
                "    .section .bss\nbss:\n    .space {}",
                self.bss_size
            ));
        }
        lines.join("\n") + "\n"
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
