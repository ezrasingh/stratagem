#[derive(Default)]
pub struct State(pub i32);

impl State {
    pub fn value(&self) -> i32 {
        self.0
    }
}
