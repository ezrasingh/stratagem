#![no_std]
mod tuple;

pub use stratagem_macros::*;

#[cfg(feature = "time-machine")]
extern crate alloc;

#[cfg(feature = "time-machine")]
pub mod time_machine;

#[cfg(test)]
mod test_utils;

/// A trait that represents a command that can be applied to a context.
///
/// Commands are actions that can be executed on a context of type `T`.
/// They can also be undone, allowing the system to revert to its previous state.
pub trait Command<T: Sized> {
    /// Applies the command to the given context.
    ///
    /// This method executes the logic defined by the command, modifying
    /// the state of the context `T`.
    ///
    /// # Parameters
    /// - `ctx`: A mutable reference to the context of type `T` that the command will affect.
    fn execute(&mut self, ctx: &mut T);

    /// Reverts the command's effect on the context.
    ///
    /// This method undoes the changes made by the `execute` method, restoring
    /// the context `T` to its previous state.
    ///
    /// # Parameters
    /// - `ctx`: A mutable reference to the context of type `T` that will be reverted.
    fn undo(&mut self, ctx: &mut T);
}

/// A trait representing a command whose execution or undo may fail.
pub trait TryCommand<T: Sized> {
    /// The value returned after successful execution.
    type Output;

    /// The error returned when execution fails.
    type ExecuteError;

    /// The error returned when undo fails.
    type UndoError;

    /// Attempts to execute the command.
    fn try_execute(&mut self, ctx: &mut T) -> Result<Self::Output, Self::ExecuteError>;

    /// Attempts to undo the command.
    fn try_undo(&mut self, ctx: &mut T) -> Result<(), Self::UndoError>;
}

/// A trait for types that can manage the execution and undoing of commands.
///
/// Types that implement `Commander` are responsible for executing and potentially
/// undoing commands of type `Command<T>`. A `Commander` may represent a system
/// or an entity that can manipulate its state through a series of commands.
pub trait Commander<T = Self>: Sized {
    /// Executes a given command on the commander.
    ///
    /// This method delegates the execution of a command to the `Command` trait,
    /// applying the command to the state of the `Commander` (or the context `T`).
    ///
    /// # Parameters
    /// - `cmd`: The command to be executed. The `Command<T>` trait ensures that
    ///   the command can modify the context `T`.
    fn execute<C>(&mut self, cmd: C)
    where
        C: Command<T> + 'static;

    /// Attempts to execute a fallible command.
    fn try_execute<C>(&mut self, cmd: C) -> Result<C::Output, C::ExecuteError>
    where
        C: TryCommand<T> + 'static;

    /// Optionally undoes the effect of the previously executed command.
    ///
    /// This method is provided as a default implementation and can be overridden
    /// by types that need custom undo behavior. By default, this method does nothing.
    fn undo(&mut self) {}
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::test_utils::{Add, Multiply, State};

    #[test]
    fn can_execute() {
        let mut state: State = State::default();
        assert_eq!(state.value(), 0);

        state.execute(Add::new(7));
        assert_eq!(state.value(), 7);

        state.execute(Multiply::new(2));
        assert_eq!(state.value(), 14);
    }

    #[test]
    fn can_undo() {
        let mut state = State(0);
        let mut cmds = (Add::new(5), Add::new(10), Multiply::new(0));

        cmds.0.execute(&mut state);
        assert_eq!(state.value(), 5);

        cmds.1.execute(&mut state);
        assert_eq!(state.value(), 15);

        cmds.2.execute(&mut state);
        assert_eq!(state.value(), 0);

        cmds.2.undo(&mut state);
        assert_eq!(state.value(), 15);

        cmds.1.undo(&mut state);
        assert_eq!(state.value(), 5);

        cmds.0.undo(&mut state);
        assert_eq!(state.value(), 0);
    }
}
