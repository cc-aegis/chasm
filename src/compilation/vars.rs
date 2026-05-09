use crate::ir::Operand;
use std::fmt::Display;

#[derive(Debug)]
enum Address {
    StackVar(usize),
    StackParam(usize),
    Register(usize),
}

impl Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Address::StackVar(idx) => write!(f, "[#{idx}]"),
            Address::StackParam(idx) => write!(f, "[#{idx}]"),
            Address::Register(idx) => write!(f, "r{idx}"),
        }
    }
}

pub struct Vars {
    outer_params: Vec<String>,
    vars: Vec<(String, Address)>,
    used_registers: usize,
    var_stack_height: usize,
    param_stack_height: usize,
    result_used: bool,
}

impl Vars {
    pub fn empty() -> Self {
        Vars {
            outer_params: Vec::new(),
            vars: Vec::new(),
            var_stack_height: 0,
            param_stack_height: 0,
            used_registers: 0,
            result_used: false,
        }
    }

    pub fn new(
        outer_params: Vec<String>,
        var_stack_offset: usize,
        param_stack_offset: usize,
    ) -> Self {
        Vars {
            outer_params,
            var_stack_height: var_stack_offset,
            param_stack_height: param_stack_offset,
            ..Vars::empty()
        }
    }

    pub fn push_referencable_var(&mut self, name: String) {
        self.vars
            .push((name, Address::StackVar(self.var_stack_height)));
        self.var_stack_height += 1;
    }

    pub fn push_var(&mut self, name: String) {
        self.used_registers += 1;
        self.vars
            .push((name, Address::Register(self.used_registers)));
    }

    pub fn push_param(&mut self, name: String) {
        self.vars
            .push((name, Address::StackParam(self.param_stack_height)));
        self.param_stack_height += 1;
    }

    pub fn pop(&mut self) {
        match self.vars.pop() {
            Some((_, Address::Register(_))) => self.used_registers -= 1,
            Some((_, Address::StackVar(_))) => self.var_stack_height -= 1,
            Some((_, Address::StackParam(_))) => self.param_stack_height -= 1,
            _ => {}
        }
    }

    pub fn find(&self, operand: &Operand) -> Option<String> {
        match operand {
            Operand::Constant(constant) => Some(constant.to_string()),
            Operand::Variable(variable) => self
                .vars
                .iter()
                .rev()
                .find(|(name, _)| name == variable)
                .map(|(_, addr)| addr.to_string())
                .or_else(|| {
                    self.outer_params
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, name)| *name == variable)
                        .map(|(idx, _)| format!("[#-{}]", idx + 3))
                        .or_else(|| Some(variable.to_string())) // TODO: look up var in globals instead
                }),
        }
    }

    pub fn stack_offset_of(&self, variable: &str) -> Option<isize> {
        dbg!((&variable, &self.vars, &self.outer_params));
        self.vars
            .iter()
            .rev()
            .find(|(name, _)| name == variable)
            .map(|(_, addr)| match addr {
                Address::StackVar(idx) => Some(*idx as isize),
                _ => None,
            })
            .or_else(|| {
                Some(
                    self.outer_params
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, name)| *name == variable)
                        .map(|(idx, _)| -3 - idx as isize),
                )
            })
            .flatten()
        // TODO: rename to reference() or sth and make it work for globals (`const X: ...; let y = &X;`) -> or should it (globals are already references ig)
    }
}
