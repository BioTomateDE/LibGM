// SPDX-License-Identifier: GPL-3.0-only
//! Deltarune: Chapter 3 & 4
//! Chapter 3:
//! 2025-06-05 to now [2026-01-04]

use crate::actions::toggle_debug::create_event;
use crate::elem::variable::Variable;
use crate::gml::Code;
use crate::gml::assembly::assemble_instructions;
use crate::gml::instruction::InstanceType;
use crate::gml::instruction::Instruction;
use crate::log;
use crate::prelude::*;

// === Instruction Layout - Before ===
// pushim 0
// pop.v.i global.debug
//
// === Instruction Layout - After ===
// pushim 1
// pop.v.i global.debug
// pushim 0
// pop.v.i global.chemg_show_room
// pushim 0
// pop.v.i global.chemg_show_val

pub fn toggle(data: &mut GMData, enable: bool) -> Result<()> {
    log::debug!("Detected Deltarune Chapter 3");
    let obj = data.game_objects.by_name("obj_initializer2", &data.strings)?;
    let code_ref = create_event(obj)?;
    let (push_instr_index, is_enabled) =
        super::find_debug(data, Some(code_ref), InstanceType::Global)?;

    if enable == is_enabled {
        // Debug mode already in correct state
        return Ok(());
    }

    // Enable/disable debug mode.
    let code: &mut Code = data.codes.by_ref_mut(code_ref)?;
    let integer = i16::from(enable);
    code.instructions[push_instr_index] = Instruction::PushImmediate { integer };

    // If enabling, add some more global variable declarations
    if !enable {
        return Ok(());
    }

    if let Some(Instruction::Pop { variable, .. }) = code.instructions.get(push_instr_index + 3) {
        let gm_variable: &Variable = data.variables.by_ref(variable.variable)?;
        let var_name = data.strings.by_ref(gm_variable.name)?;
        if var_name == "chemg_show_room" {
            // Debug had been enabled here before.
            // Return instead of bloating the code with duplicate assignments.
            return Ok(());
        }
    }

    let assembly = "
         pushim 0
         pop.v.i global.chemg_show_room
         pushim 0
         pop.v.i global.chemg_show_val
    ";

    let instructions = assemble_instructions(assembly, data)?;
    let code: &mut Code = data.codes.by_ref_mut(code_ref)?;
    let idx = push_instr_index + 2;
    code.instructions.splice(idx..idx, instructions);

    Ok(())
}
