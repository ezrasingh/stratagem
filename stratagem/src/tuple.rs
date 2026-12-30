use crate::Command;

/// Implements `Command` for tuples containing multiple commands.
///
/// Commands are executed in tuple order and undone in reverse order,
/// ensuring that each command is undone before its dependencies.
///
/// Since Rust does not support variadic generics, implementations
/// are generated for a finite number of tuple arities.
macro_rules! impl_command_for_tuple {
    (
        ($($C:ident:$idx:tt),+);
        ($($rev_idx:tt),+)
    ) => {
        impl<T, $($C),+> Command<T> for ($($C,)+)
        where
            $($C: Command<T>,)+
        {
            /// Executes each command in tuple order.
            fn execute(&mut self, ctx: &mut T) {
                $(
                    self.$idx.execute(ctx);
                )+
            }

            /// Undoes each command in reverse tuple order.
            fn undo(&mut self, ctx: &mut T) {
                $(
                    self.$rev_idx.undo(ctx);
                )+
            }
        }
    };
}

// generate implementations for tuples of 2 through 12 commands
impl_command_for_tuple!((A:0, B:1); (1, 0));

impl_command_for_tuple!((A:0, B:1, C:2); (2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3); (3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4); (4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5); (5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6); (6, 5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7); (7, 6, 5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8); (8, 7, 6, 5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8, J:9); (9, 8, 7, 6, 5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8, J:9, K:10); (10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0));

impl_command_for_tuple!((A:0, B:1, C:2, D:3, E:4, F:5, G:6, H:7, I:8, J:9, K:10, L:11); (11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0));

#[cfg(test)]
mod test {
    use crate::Command;

    #[derive(Default)]
    struct State(i32);

    struct Add(i32, Option<i32>);

    impl Add {
        fn new(value: i32) -> Self {
            Self(value, None)
        }
    }

    impl Command<State> for Add {
        fn execute(&mut self, ctx: &mut State) {
            self.1 = Some(ctx.0);
            ctx.0 += self.0;
        }

        fn undo(&mut self, ctx: &mut State) {
            if let Some(previous) = self.1.take() {
                ctx.0 = previous;
            }
        }
    }

    struct Multiply(i32, Option<i32>);

    impl Multiply {
        fn new(value: i32) -> Self {
            Self(value, None)
        }
    }

    impl Command<State> for Multiply {
        fn execute(&mut self, ctx: &mut State) {
            self.1 = Some(ctx.0);
            ctx.0 *= self.0;
        }

        fn undo(&mut self, ctx: &mut State) {
            if let Some(previous) = self.1.take() {
                ctx.0 = previous;
            }
        }
    }

    #[test]
    fn can_execute_composite_command() {
        let mut state = State::default();

        let mut command = (Add::new(5), Multiply::new(2), Add::new(10));

        command.execute(&mut state);

        // 0 + 5 = 5
        // 5 * 2 = 10
        // 10 + 10 = 20
        assert_eq!(state.0, 20);
    }

    #[test]
    fn can_undo_composite_command() {
        let mut state = State::default();

        let mut command = (Add::new(5), Multiply::new(2), Add::new(10));

        command.execute(&mut state);
        assert_eq!(state.0, 20);

        command.undo(&mut state);
        assert_eq!(state.0, 0);
    }

    #[test]
    fn can_execute_and_undo_twelve_commands() {
        let mut state = State::default();

        let mut command = (
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
            Add::new(1),
        );

        command.execute(&mut state);
        assert_eq!(state.0, 12);

        command.undo(&mut state);
        assert_eq!(state.0, 0);
    }

    #[test]
    fn can_execute_nested_composite_commands() {
        let mut state = State::default();

        let mut command = (Add::new(5), (Multiply::new(2), Add::new(10)));

        command.execute(&mut state);
        assert_eq!(state.0, 20);

        command.undo(&mut state);
        assert_eq!(state.0, 0);
    }

    #[test]
    fn can_reexecute_composite_command() {
        let mut state = State::default();

        let mut command = (Add::new(5), Multiply::new(2), Add::new(10));

        command.execute(&mut state);
        assert_eq!(state.0, 20);

        command.undo(&mut state);
        assert_eq!(state.0, 0);

        command.execute(&mut state);
        assert_eq!(state.0, 20);

        command.undo(&mut state);
        assert_eq!(state.0, 0);
    }
}
