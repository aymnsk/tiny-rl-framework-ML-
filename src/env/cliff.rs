use super::Environment;

pub struct CliffWorld {
    position: (usize, usize),  // (row, col)
    start: (usize, usize),
    goal: (usize, usize),
    steps: usize,
}

impl CliffWorld {
    pub fn new() -> Self {
        // Classic CliffWalking: 4x12 grid
        // Row 0: safe, Row 1-2: cliff, Row 3: safe
        Self {
            position: (3, 0),  // Start bottom-left
            start: (3, 0),
            goal: (3, 11),     // Goal bottom-right
            steps: 0,
        }
    }
    
    fn is_cliff(&self, pos: (usize, usize)) -> bool {
        pos.0 == 3 && pos.1 > 0 && pos.1 < 11
    }
}

impl Environment for CliffWorld {
    fn reset(&mut self) {
        self.position = self.start;
        self.steps = 0;
    }
    
    fn step(&mut self, action: u8) -> (f32, bool) {
        self.steps += 1;
        let mut new_pos = self.position;
        
        // 0=Up, 1=Right, 2=Down, 3=Left
        match action {
            0 if self.position.0 > 0 => new_pos.0 -= 1,
            1 if self.position.1 < 11 => new_pos.1 += 1,
            2 if self.position.0 < 3 => new_pos.0 += 1,
            3 if self.position.1 > 0 => new_pos.1 -= 1,
            _ => return (-1.0, false), // Invalid move
        }
        
        self.position = new_pos;
        
        // Check if fell off cliff
        if self.is_cliff(self.position) {
            self.position = self.start; // Reset to start
            return (-100.0, false); // Big penalty for falling
        }
        
        // Check if reached goal
        if self.position == self.goal {
            (0.0, true) // Goal reached (no additional reward needed)
        } else {
            (-1.0, false) // Penalty for each step
        }
    }
    
    fn get_state(&self) -> usize {
        // Encode position as single number
        self.position.0 * 12 + self.position.1
    }
    
    fn action_space(&self) -> usize {
        4
    }
    
    fn state_space(&self) -> usize {
        48 // 4x12 grid
    }
    
    fn max_steps(&self) -> usize {
        200
    }
    
    fn render(&self) {
        println!("CliffWalking (4x12):");
        println!("S=Start, G=Goal, C=Cliff, A=Agent");
        for i in 0..4 {
            for j in 0..12 {
                let pos = (i, j);
                if pos == self.position {
                    print!("A ");
                } else if pos == self.start {
                    print!("S ");
                } else if pos == self.goal {
                    print!("G ");
                } else if self.is_cliff(pos) {
                    print!("C ");
                } else {
                    print!(". ");
                }
            }
            println!();
        }
    }
    
    fn name(&self) -> &'static str {
        "CliffWalking"
    }
}
