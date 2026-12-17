use crate::{
    arch::relocator::{Instruction, Relocator},
    error::Error,
};

pub struct Amd64Relocator {}

impl Relocator for Amd64Relocator {
    fn rewrite(
        instruction: &Instruction,
        old_pc: u64,
        new_pc: u64,
    ) -> Result<Vec<Instruction>, Error> {
        let imm = instruction.get_imm_signed()?;

        // In bits
        let imm_size = instruction.immediate_range.len();

        let target = old_pc
            .saturating_add(instruction.size as u64)
            .checked_add_signed(imm)
            .ok_or(Error::MalformedInstruction)?;

        if imm_size == 4 * 8 {
            // Here we just reencode.
            let new_imm = target
                .checked_signed_diff(new_pc + instruction.size as u64)
                .ok_or(Error::MalformedInstruction)?;

            if i32::try_from(new_imm).is_err() {
                return Err(Error::RelocationTooFar);
            }

            let mut new_instruction = instruction.clone();

            new_instruction.set_imm_signed(new_imm)?;

            return Ok(vec![new_instruction]);
        }

        // Otherwise we need to actually expand
        match instruction.get_opcode()?.to_le_bytes().as_slice() {
            // Jmp
            [0xEB, ..] => todo!(),
            // Branches
            [a, ..] if *a >= 0x70 && *a <= 0x7F => {
                let new_opcode = u16::from_le_bytes([0x0F, a + 0x10]) as u64;

                todo!()
            }
            _ => Err(Error::MalformedInstruction),
        }
    }
}
