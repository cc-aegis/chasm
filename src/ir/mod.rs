pub type Words = usize;

pub struct Section {
    pub name: String,
    pub signature: Option<(Vec<(String, Words)>, Option<Words>)>,
    pub body: Vec<Instruction>,
}

pub enum OperandType {
    Input,
    Output,
    Parameter,
    Result,
    Variable,
}

#[derive(Debug)]
pub enum Operand {
    Constant(u16),
    Variable(String),
}

impl Operand {
    pub fn constant(value: u16) -> Self {
        Operand::Constant(value)
    }

    pub fn variable(value: impl Into<String>) -> Self {
        Operand::Variable(value.into())
    }
}

pub enum Instruction {
    Sublabel(String),
    Alloc(String, Words, Vec<Instruction>),
    Param(String, Words, Vec<Instruction>),
    Result(String, Words, Vec<Instruction>),
    Reference(Operand, String),
    TwoOp(TwoOpOpcode, Operand, Operand),
    SingleOp(SingleOpOpcode, Operand),
    NoOp(NoOpOpcode),
}

#[derive(Debug)]
pub enum TwoOpOpcode {
    Mov,
    Read,
    Write,
    Add,
}

#[derive(Debug)]
pub enum SingleOpOpcode {
    Call,
}

#[derive(Debug)]
pub enum NoOpOpcode {
    Ret,
}
