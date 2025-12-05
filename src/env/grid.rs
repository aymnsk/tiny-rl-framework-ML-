use super::Environment;

pub struct GridWorld {
    position: u8,
}

impl GridWorld {
    pub fn new() -> Self {
        Self { position: 0 }
    }
}

impl Environment for GridWorld {
    fn reset(&mut self) {
        self.position = 0;
    }
    
    fn step(&mut self, action: u8) -> (f32, bool) {
        match action {
            0 if self.position > 0 => self.position -= 1, // Left
            1 if self.position < 9 => self.position += 1, // Right
            _ => return (-0.5, false), // Invalid move penalty
        }
        
        let reward = if self.position == 9 { 
            1.0  // Big reward for reaching goal
        } else { 
            -0.1 // Small penalty per step
        };
        
        let done = self.position == 9;
        
        (reward, done)
    }
    
    fn get_state(&self) -> usize {
        self.position as usize
    }
    
    fn action_space(&self) -> usize {
        2 // Left (0), Right (1)
    }
    
    fn state_space(&self) -> usize {
        10 // Positions 0-9
    }
    
    fn max_steps(&self) -> usize {
        30
    }
    
    fn render(&self) {
        let mut display = String::from("[");
        for i in 0..10 {
            if i == self.position as usize {
                display.push('🤖');
            } else if i == 9 {
                display.push('🎯');
            } else {
                display.push('·');
            }
            display.push(' ');
        }
        display.pop();
        display.push(']');
        println!("{}", display);
    }
    
    fn name(&self) -> &'static str {
        "GridWorld"
    }
}
