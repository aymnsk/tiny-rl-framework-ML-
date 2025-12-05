pub mod grid;
pub mod maze;
pub mod cliff;

// Environment trait that all environments must implement
pub trait Environment: Send + Sync {
    fn reset(&mut self);
    fn step(&mut self, action: u8) -> (f32, bool);
    fn get_state(&self) -> usize;
    fn action_space(&self) -> usize;
    fn state_space(&self) -> usize;
    fn max_steps(&self) -> usize;
    fn render(&self);  // ASCII visualization
    fn name(&self) -> &'static str;
}