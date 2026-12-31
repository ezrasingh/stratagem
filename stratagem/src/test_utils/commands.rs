use crate::Command;

use super::state::State;

pub struct Add(pub i32, Option<i32>);

impl Add {
    pub fn new(value: i32) -> Self {
        Self(value, None)
    }
}

impl Command<State> for Add {
    fn execute(&mut self, ctx: &mut State) {
        self.1 = Some(ctx.value());
        ctx.0 += self.0;
    }

    fn undo(&mut self, ctx: &mut State) {
        if let Some(previous) = self.1.take() {
            ctx.0 = previous;
        }
    }
}

pub struct Multiply(pub i32, Option<i32>);

impl Multiply {
    pub fn new(value: i32) -> Self {
        Self(value, None)
    }
}

impl Command<State> for Multiply {
    fn execute(&mut self, ctx: &mut State) {
        self.1 = Some(ctx.value());
        ctx.0 *= self.0;
    }

    fn undo(&mut self, ctx: &mut State) {
        if let Some(previous) = self.1.take() {
            ctx.0 = previous;
        }
    }
}
