// SPDX-License-Identifier: GPL-3.0-only
//! Functions to assemble and disassemble GML code.

mod assembler;
mod disassembler;

pub use self::assembler::assemble_instruction;
pub use self::assembler::assemble_instructions;
pub use self::disassembler::disassemble_code;
pub use self::disassembler::disassemble_instruction;
pub use self::disassembler::disassemble_instructions;
