use crate::ir::{Instruction, NoOpOpcode, Operand, Section, SingleOpOpcode, TwoOpOpcode};

mod compilation;
mod ir;

macro_rules! inst {
    (ref, $op1:expr, $op2:expr) => {
        Instruction::Reference(Operand::Variable($op1.to_string()), $op2.to_string())
    };
    ($opcode:ident, $op1:expr, $op2:expr) => {
        Instruction::TwoOp(TwoOpOpcode::$opcode, Operand::Variable($op1.to_string()), Operand::Variable($op2.to_string()))
    };
    ($opcode:ident, $op1:expr, val $op2:expr) => {
        Instruction::TwoOp(TwoOpOpcode::$opcode, Operand::Variable($op1.to_string()), Operand::Constant($op2))
    };
    ($opcode:ident, val $op1:expr, val $op2:expr) => {
        Instruction::TwoOp(TwoOpOpcode::$opcode, Operand::Constant($op1), Operand::Constant($op2))
    };
    ($opcode:ident, val $op1:expr, $op2:expr) => {
        Instruction::TwoOp(TwoOpOpcode::$opcode, Operand::Constant($op1), Operand::Variable($op2.to_string()))
    };
    ($opcode:ident, $op:expr) => {
        Instruction::SingleOp(SingleOpOpcode::$opcode, Operand::Variable($op.to_string()))
    };
    ($opcode:ident, val $op:expr) => {
        Instruction::SingleOp(SingleOpOpcode::$opcode, Operand::Constant($op))
    };
    ($opcode:ident) => {
        Instruction::NoOp(NoOpOpcode::$opcode)
    };
}

fn main() {
    let code = vec![
        Section {
            name: String::from("inc_ptr"),
            signature: Some((vec![(String::from("x"), 1)], None)),
            body: vec![
                Instruction::Alloc(
                    String::from("temp"),
                    1,
                    vec![
                        inst!(Read, "temp", "x"),
                        inst!(Add, "temp", val 1),
                        inst!(Write, "x", "temp"),
                    ],
                ),
                inst!(Ret),
            ],
        },
        Section {
            name: String::from("create_pointer"),
            signature: Some((vec![], None)),
            body: vec![
                Instruction::Alloc(
                    String::from("x"),
                    1,
                    vec![
                        inst!(Mov, "x", val 0),
                        Instruction::Param(
                            String::from("x_ptr"),
                            1,
                            vec![
                                inst!(ref, "x_ptr", "x"),
                                inst!(Call, "inc_ptr"),
                            ],
                        ),
                    ],
                ),
                inst!(Ret),
            ],
        },
    ];

    let asm = code.iter().map(Section::compile).collect::<Vec<_>>();

    println!("{}", asm.join("\n"));
}
