use std::ops::Range;

use crate::{arch::NativeRelocator, bits::Bits, error::Error};

pub trait Relocator {
    fn rewrite(
        instruction: &Instruction,
        old_pc: u64,
        new_pc: u64,
    ) -> Result<Vec<Instruction>, Error>;
}

#[derive(Debug, Copy, Clone)]
pub enum RelType {
    Rel32,
    Rel16,
    Rel8,
}

#[derive(Debug, Clone)]
pub struct Instruction {
    pub size: usize,
    pub data: Bits,
    pub opcode_range: Range<usize>,
    pub immediate_range: Range<usize>,
    pub immediate_signed: bool,
}

impl Instruction {
    pub fn relocate(&self, old_pc: u64, new_pc: u64) -> Result<Vec<Instruction>, Error> {
        NativeRelocator::rewrite(&self, old_pc, new_pc)
    }

    pub fn get_opcode(&self) -> Result<u64, Error> {
        // self.data
        // .get(self.opcode_range.clone())
        // .ok_or(Error::MalformedInstruction)
        todo!()
    }

    pub fn set_opcode(&mut self, opcode: u64) -> Result<(), Error> {
        // self.data
        // .set(self.opcode_range.clone(), opcode)
        // .ok_or(Error::MalformedInstruction)
        todo!()
    }

    pub fn get_imm_signed(&self) -> Result<i64, Error> {
        // self.data
        // .get_signed(self.immediate_range.clone())
        // .ok_or(Error::MalformedInstruction)
        todo!()
    }

    pub fn set_imm_signed(&mut self, imm: i64) -> Result<(), Error> {
        // self.data
        // .set_signed(self.immediate_range.clone(), imm)
        // .ok_or(Error::MalformedInstruction)
        todo!()
    }
}
