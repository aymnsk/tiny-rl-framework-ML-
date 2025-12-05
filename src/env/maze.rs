use super::Environment;

pub struct Maze {
    grid: [[i8; 6]; 6],  // 0=empty, -1=wall, 1=goal
    position: (usize, usize),
    steps: usize,
}

impl Maze {
    pub fn new() -> Self {
        // Create a 6x6 maze
        let mut grid = [[0; 6]; 6];
        
        // Add walls (maze pattern)
        grid[1][2] = -1; grid[2][2] = -1; grid[3][2] = -1;
        grid[3][3] = -1; grid[3][4] = -1; grid[4][4] = -1;
        
        // Goal at bottom-right
        grid[5][5] = 1;
        
        Self {
            grid,
            position: (0, 0),  // Start at top-left
            steps: 0,
        }
    }
    
    fn is_valid_move(&self, new_pos: (usize, usize)) -> bool {
        new_pos.0 < 6 && new_pos.1 < 6 && self.grid[new_pos.0][new_pos.1] != -1
    }
}

impl Environment for Maze {
    fn reset(&mut self) {
        self.position = (0, 0);
        self.steps = 0;
    }
    
    fn step(&mut self, action: u8) -> (f32, bool) {
        self.steps += 1;
        let mut new_pos = self.position;
        
        // 0=Up, 1=Right, 2=Down, 3=Left
        match action {
            0 if self.position.0 > 0 => new_pos.0 -= 1,
            1 if self.position.1 < 5 => new_pos.1 += 1,
            2 if self.position.0 < 5 => new_pos.0 += 1,
            3 if self.position.1 > 0 => new_pos.1 -= 1,
            _ => {
                // Invalid move - small penalty
                return (-0.2, false);
            }
        }
        
        if !self.is_valid_move(new_pos) {
            // Hit a wall - moderate penalty
            return (-0.5, false);
        }
        
        self.position = new_pos;
        
        // Check if reached goal
        if self.grid[self.position.0][self.position.1] == 1 {
            (10.0, true) // Big reward for reaching goal
        } else {
            (-0.1, false) // Small penalty per step
        }
    }
    
    fn get_state(&self) -> usize {
        // Encode position as single number: row * 6 + col
        self.position.0 * 6 + self.position.1
    }
    
    fn action_space(&self) -> usize {
        4 // Up, Right, Down, Left
    }
    
    fn state_space(&self) -> usize {
        36 // 6x6 grid
    }
    
    fn max_steps(&self) -> usize {
        100
    }
    
    fn render(&self) {
        println!("Maze (6x6):");
        for i in 0..6 {
            for j in 0..6 {
                if (i, j) == self.position {
                    print!("🤖 ");
                } else if self.grid[i][j] == 1 {
                    print!("🎯 ");
                } else if self.grid[i][j] == -1 {
                    print!("██ ");
                } else {
                    print!("·· ");
                }
            }
            println!();
        }
    }
    
    fn name(&self) -> &'static str {
        "Maze"
    }
}
