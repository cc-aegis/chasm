mod vars;

use crate::compilation::vars::Vars;
use crate::ir::{Instruction, Section, SingleOpOpcode};

impl Section {
    fn initial_vars(&self) -> Vars {
        let (reg_var_height, reg_storage_height) =
            self.reserved_stack_height_for_vars_and_storage();
        match &self.signature {
            Some((params, result)) => Vars::new(
                params.iter().map(|(name, _)| name.to_string()).collect(),
                reg_var_height,
                reg_var_height + reg_storage_height,
            ),
            None => Vars::empty(),
        }
    }

    pub fn compile(&self) -> String {
        let mut vars = self.initial_vars();

        format!(
            "{}:\n{}\n",
            self.name,
            Self::compile_subsection(&mut vars, &self.body)
        )
    }

    /// Determines the stack height needed for variables and storing registers of calling function
    ///
    /// If a function stores two words in registers and one on the stack, the result would be (2, 1)
    fn reserved_stack_height_for_vars_and_storage(&self) -> (usize, usize) {
        // TODO: implement
        (4, 7)
    }

    fn compile_subsection(vars: &mut Vars, subsection: &[Instruction]) -> String {
        let mut result = String::new();
        for instruction in subsection {
            result.push_str(&match instruction {
                Instruction::Sublabel(sublabel) => format!(".{sublabel}\n"),
                Instruction::Alloc(name, _words, subcode) => {
                    if var_is_referenced(subcode, name) {
                        vars.push_referencable_var(name.clone());
                    } else {
                        vars.push_var(name.clone());
                    }
                    let subcode = Self::compile_subsection(vars, subcode);
                    vars.pop();
                    subcode
                }
                Instruction::Param(name, _words, subcode) => {
                    vars.push_param(name.to_string());
                    let subcode = Self::compile_subsection(vars, subcode);
                    vars.pop();
                    subcode
                }
                Instruction::Result(_, _, _) => {
                    todo!()
                }
                Instruction::Reference(lhs, rhs) => {
                    let lhs = vars.find(lhs).unwrap();
                    let rhs = vars.stack_offset_of(rhs).unwrap();
                    format!("    mov {lhs} rb\n    add {lhs} {rhs}\n")
                }
                Instruction::TwoOp(opcode, lhs, rhs) => {
                    format!(
                        "    {opcode:?} {} {}\n",
                        vars.find(lhs).unwrap(),
                        vars.find(rhs).unwrap()
                    )
                }
                Instruction::SingleOp(opcode, op) => {
                    format!("    {opcode:?} {}\n", vars.find(op).unwrap())
                }
                Instruction::NoOp(opcode) => {
                    format!("    {opcode:?}\n")
                }
            });
        }
        result
    }
}

fn var_is_referenced(code: &[Instruction], var: &str) -> bool {
    code.iter().any(|inst| match inst {
        Instruction::Alloc(name, _, subcode)
        | Instruction::Param(name, _, subcode)
        | Instruction::Result(name, _, subcode) => {
            (name != var) && var_is_referenced(subcode, var)
        }
        Instruction::Reference(_, referenced_var) => referenced_var == var,
        _ => false,
    })
}

fn contains_function_call(code: &Instruction) -> bool {
    match code {
        Instruction::Alloc(_, _, subcode)
        | Instruction::Param(_, _, subcode)
        | Instruction::Result(_, _, subcode) => subcode.iter().any(contains_function_call),
        Instruction::SingleOp(SingleOpOpcode::Call, _) => true,
        _ => false,
    }
}
