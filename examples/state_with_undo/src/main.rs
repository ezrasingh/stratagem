use stratagem::*;

type Value = i32;

/// The context that commands operate on.
#[derive(Default, Commander)]
struct State(Value);

impl State {
    pub fn value(&self) -> Value {
        self.0
    }
}

/// Adds or subtracts an amount from the state.
struct Translate(Value);

impl Command<State> for Translate {
    fn execute(&mut self, ctx: &mut State) {
        ctx.0 = ctx.value().saturating_add(self.0);
    }

    fn undo(&mut self, ctx: &mut State) {
        ctx.0 = ctx.value().saturating_sub(self.0);
    }
}

/// Multiplies the state by a factor, preserving its previous value for undo.
struct Scale(Value, Option<Value>);

impl From<Value> for Scale {
    fn from(value: Value) -> Self {
        Self(value, None)
    }
}

impl Command<State> for Scale {
    fn execute(&mut self, ctx: &mut State) {
        self.1 = Some(ctx.value());
        ctx.0 = ctx.value().saturating_mul(self.0);
    }

    fn undo(&mut self, ctx: &mut State) {
        if let Some(previous) = self.1.take() {
            ctx.0 = previous;
        }
    }
}

fn main() {
    use stratagem::time_machine::TimeMachine;

    let mut machine: TimeMachine<State> = State::default().into();

    machine.execute(Translate(10));
    machine.execute(Scale::from(2));

    assert_eq!(machine.machine.value(), 20);

    machine.undo();

    assert_eq!(machine.machine.value(), 10);

    machine.undo();

    assert_eq!(machine.machine.value(), 0);
}
