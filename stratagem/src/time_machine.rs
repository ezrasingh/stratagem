extern crate std;
use std::{boxed::Box, vec::Vec};

use crate::{Command, Commander};

/// A type alias for a vector of commands, representing the history of commands executed.
///
/// The `History<T>` type is a container that holds all previously executed commands
/// of type `Command<T>` in a dynamic form (`Box<dyn Command<T>>`). This allows the
/// `TimeMachine` to track and store commands for potential undo actions.
pub type History<T> = Vec<Box<dyn Command<T>>>;

/// A structure that represents a time machine capable of executing and undoing commands from a linear history.
///
/// The `TimeMachine` holds a `Commander` (of type `T`), which is the context where commands are
/// applied, along with a history of all executed commands. This allows the time machine to replay
/// commands (via `execute`) and revert actions (via `undo`).
///
/// The `TimeMachine` itself acts as a `Commander`, meaning it can execute and undo commands directly
/// and also manage a history of past commands for future undos.
pub struct TimeMachine<T>
where
    T: Sized + Commander, // T must implement Commander to be able to execute/undo commands.
{
    /// The machine or context that the time machine operates on.
    pub machine: T,

    /// Keeps track of current position in the history
    cursor: usize,

    /// The history of commands that have been executed, stored for potential undo actions.
    history: History<T>,
}

impl<T> From<T> for TimeMachine<T>
where
    T: Sized + Commander, // T must implement Commander to be used in TimeMachine.
{
    /// Creates a new `TimeMachine` from an existing context (`T`).
    ///
    /// This converts an instance of `T` into a `TimeMachine<T>`. The `TimeMachine` starts with an
    /// empty history of commands and operates on the provided `T` as the context (or "machine").
    ///
    /// # Parameters
    /// - `machine`: The context of type `T` that will be managed by the `TimeMachine`.
    ///
    /// # Returns
    /// - A `TimeMachine` that wraps the provided context and initializes an empty history.
    fn from(machine: T) -> Self {
        Self {
            machine,
            cursor: 0,
            history: Vec::default(),
        }
    }
}

impl<T> Default for TimeMachine<T>
where
    T: Default + Sized + Commander,
{
    /// Creates an empty `TimeMachine` from a default context (`T`).
    ///
    /// This creates a default instance of `T` inside a `TimeMachine<T>`. The `TimeMachine` starts with an
    /// empty history of commands and operates on the provided `T` as the context (or "machine").
    ///
    /// # Returns
    /// - A `TimeMachine` that wraps the default context and initializes an empty history.
    fn default() -> Self {
        Self {
            cursor: 0,
            machine: T::default(),
            history: Vec::default(),
        }
    }
}

impl<T> TimeMachine<T>
where
    T: Sized + Commander, // T must implement Commander to be used in TimeMachine.
{
    /// Returns a reference to the history of commands executed in the time machine.
    pub fn history(&self) -> &History<T> {
        &self.history
    }

    /// Returns the current position in history.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns whether an undo is available.
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    /// Returns whether a redo is available.
    pub fn can_redo(&self) -> bool {
        self.cursor < self.history.len()
    }

    /// Reapplies the next undone command in history.
    pub fn redo(&mut self) {
        if self.can_redo() {
            self.history[self.cursor].execute(&mut self.machine);
            self.cursor += 1;
        }
    }
}

impl<T> Commander<T> for TimeMachine<T>
where
    T: Sized + Commander, // T must implement Commander to be used as the context.
{
    /// Executes a command and pushes it onto the history stack.
    ///
    /// This method delegates the execution of the command to the context (`machine`),
    /// and then adds the executed command to the history for potential future undos.
    ///
    /// # Parameters
    /// - `cmd`: The command to be executed on the `machine`.
    ///
    /// The command is wrapped in a `Box` and stored in the history to keep track of it.
    fn execute(&mut self, mut cmd: impl Command<T> + 'static) {
        cmd.execute(&mut self.machine); // Executes the command on the `machine`
        self.history.truncate(self.cursor); // Discard any commands beyond the current position
        self.history.push(Box::new(cmd)); // Adds the executed command to history
        self.cursor = self.history.len(); // Set cursor to latest command
    }

    /// Undoes the most recently executed command.
    ///
    /// The command remains in history and can be reapplied using `redo`.
    fn undo(&mut self) {
        if self.can_undo() {
            self.history[self.cursor - 1].undo(&mut self.machine);
            self.cursor -= 1;
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[derive(Default, Commander)]
    struct State(i32);

    impl State {
        pub fn value(&self) -> i32 {
            self.0
        }
    }

    struct Translate(i32);

    impl Command<State> for Translate {
        fn execute(&mut self, ctx: &mut State) {
            ctx.0 = ctx.value().saturating_add(self.0);
        }

        fn undo(&mut self, ctx: &mut State) {
            ctx.0 = ctx.value().saturating_sub(self.0);
        }
    }

    struct Scale(i32, Option<i32>);

    impl From<i32> for Scale {
        fn from(value: i32) -> Self {
            Self(value, None)
        }
    }

    impl Command<State> for Scale {
        fn execute(&mut self, ctx: &mut State) {
            self.1 = Some(ctx.value());
            ctx.0 = ctx.value().saturating_mul(self.0);
        }

        fn undo(&mut self, ctx: &mut State) {
            if let Some(prev_state) = self.1.take() {
                ctx.0 = prev_state;
            };
        }
    }

    #[test]
    fn can_time_travel() {
        let mut state = TimeMachine::<State>::default();
        assert_eq!(state.machine.value(), State::default().value());

        state.execute(Translate(5));
        assert_eq!(state.machine.value(), 5);

        state.execute(Translate(10));
        assert_eq!(state.machine.value(), 15);

        state.execute(Scale::from(0));
        assert_eq!(state.machine.value(), 0);

        state.undo();
        assert_eq!(state.machine.value(), 15);

        state.undo();
        assert_eq!(state.machine.value(), 5);

        state.undo();
        assert_eq!(state.machine.value(), 0);

        state.undo();
        state.undo();
        assert_eq!(state.machine.value(), 0);
        assert_eq!(state.history().len(), 3);
    }

    #[test]
    fn can_redo() {
        let mut state = TimeMachine::<State>::default();

        assert_eq!(state.cursor(), 0);
        assert!(!state.can_undo());
        assert!(!state.can_redo());

        // Execute two commands
        state.execute(Translate(5));
        state.execute(Translate(10));

        assert_eq!(state.machine.value(), 15);
        assert_eq!(state.cursor(), 2);
        assert!(state.can_undo());
        assert!(!state.can_redo());

        // Undo both commands
        state.undo();

        assert_eq!(state.machine.value(), 5);
        assert_eq!(state.cursor(), 1);
        assert!(state.can_redo());

        state.undo();

        assert_eq!(state.machine.value(), 0);
        assert_eq!(state.cursor(), 0);
        assert!(!state.can_undo());
        assert!(state.can_redo());

        // Redo both commands
        state.redo();

        assert_eq!(state.machine.value(), 5);
        assert_eq!(state.cursor(), 1);

        state.redo();

        assert_eq!(state.machine.value(), 15);
        assert_eq!(state.cursor(), 2);
        assert!(!state.can_redo());

        // Redo should do nothing at the end of history
        state.redo();

        assert_eq!(state.machine.value(), 15);
        assert_eq!(state.cursor(), 2);
    }

    #[test]
    fn can_redo_stateful_command() {
        let mut state = TimeMachine::<State>::default();

        state.execute(Translate(10));
        state.execute(Scale::from(2));

        assert_eq!(state.machine.value(), 20);

        state.undo();
        assert_eq!(state.machine.value(), 10);

        state.redo();
        assert_eq!(state.machine.value(), 20);

        state.undo();
        assert_eq!(state.machine.value(), 10);
    }

    #[test]
    fn executing_after_undo_discards_redo_history() {
        let mut state = TimeMachine::<State>::default();

        state.execute(Translate(5));
        state.execute(Translate(10));

        assert_eq!(state.machine.value(), 15);

        state.undo();
        assert_eq!(state.machine.value(), 5);

        // New command replaces the undone command
        state.execute(Translate(20));

        assert_eq!(state.machine.value(), 25);
        assert_eq!(state.history().len(), 2);

        // The old command should no longer be redoable
        state.redo();

        assert_eq!(state.machine.value(), 25);
    }

    #[test]
    fn executing_after_multiple_undos_discards_redo_history() {
        let mut state = TimeMachine::<State>::default();

        state.execute(Translate(5));
        state.execute(Translate(10));
        state.execute(Translate(20));

        assert_eq!(state.machine.value(), 35);

        state.undo();
        state.undo();

        assert_eq!(state.machine.value(), 5);

        state.execute(Translate(100));

        assert_eq!(state.machine.value(), 105);
        assert_eq!(state.cursor(), 2);
        assert_eq!(state.history().len(), 2);
        assert!(!state.can_redo());
    }

    #[test]
    fn executing_after_redo_preserves_history() {
        let mut state = TimeMachine::<State>::default();

        state.execute(Translate(5));
        state.execute(Translate(10));

        state.undo();
        state.redo();

        assert_eq!(state.machine.value(), 15);
        assert_eq!(state.cursor(), 2);

        state.execute(Translate(20));

        assert_eq!(state.machine.value(), 35);
        assert_eq!(state.history().len(), 3);
        assert_eq!(state.cursor(), 3);
        assert!(!state.can_redo());
    }
}
