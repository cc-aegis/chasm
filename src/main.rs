use crate::ir::{Instruction, NoOpOpcode, Operand, Section, SingleOpOpcode, TwoOpOpcode};

mod compilation;
mod ir;

fn main() {
    use Instruction as I;
    use NoOpOpcode as NOO;
    use Operand as O;
    use SingleOpOpcode as SOO;
    use TwoOpOpcode as TOO;

    let code = vec![
        ir::Section {
            name: String::from("inc_ptr"),
            signature: Some((vec![(String::from("x"), 1)], None)),
            body: vec![
                I::Alloc(
                    String::from("temp"),
                    1,
                    vec![
                        I::TwoOp(TOO::Read, O::variable("temp"), O::variable("x")),
                        I::TwoOp(TOO::Add, O::variable("temp"), O::constant(1)),
                        I::TwoOp(TOO::Write, O::variable("x"), O::variable("temp")),
                    ],
                ),
                I::NoOp(NOO::Ret),
            ],
        },
        ir::Section {
            name: String::from("create_pointer"),
            signature: Some((vec![], None)),
            body: vec![
                I::Alloc(
                    String::from("x"),
                    1,
                    vec![
                        I::TwoOp(TOO::Mov, O::variable("x"), O::constant(0)),
                        I::Param(
                            String::from("x_ptr"),
                            1,
                            vec![
                                I::Reference(O::variable("x_ptr"), String::from("x")),
                                I::SingleOp(SOO::Call, O::variable("inc_ptr")),
                            ],
                        ),
                    ],
                ),
                I::NoOp(NOO::Ret),
            ],
        },
    ];

    let asm = code.iter().map(Section::compile).collect::<Vec<_>>();

    println!("{}", asm.join("\n"));
}
