use std::collections::HashMap;
use rand::Rng;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct QLearning {
    q_table: HashMap<(usize, usize), f32>,
    action_space: usize,
    state_space: usize,
}

impl QLearning {
    pub fn new(action_space: usize, state_space: usize) -> Self {
        Self {
            q_table: HashMap::new(),
            action_space,
            state_space,
        }
    }
    
    pub fn get_q(&self, state: usize, action: usize) -> f32 {
        *self.q_table.get(&(state, action)).unwrap_or(&0.0)
    }
    
    pub fn get_action(&self, state: usize, epsilon: f32) -> usize {
        if rand::thread_rng().gen::<f32>() < epsilon {
            // Random action (explore)
            rand::thread_rng().gen_range(0..self.action_space)
        } else {
            // Best action (exploit)
            self.best_action(state)
        }
    }
    
    pub fn best_action(&self, state: usize) -> usize {
        let mut best_action = 0;
        let mut best_q = f32::NEG_INFINITY;
        
        for action in 0..self.action_space {
            let q = self.get_q(state, action);
            if q > best_q {
                best_q = q;
                best_action = action;
            }
        }
        
        best_action
    }
    
    pub fn update(&mut self, state: usize, action: usize, reward: f32, 
                  next_state: usize, learning_rate: f32, discount: f32) {
        let current_q = self.get_q(state, action);
        let max_next_q = self.get_q(next_state, self.best_action(next_state));
        let new_q = current_q + learning_rate * (reward + discount * max_next_q - current_q);
        self.q_table.insert((state, action), new_q);
    }
    
    pub fn save(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let encoded = bincode::serialize(&self.q_table)?;
        std::fs::write(filename, &encoded)?;
        println!("💾 Saved model to: {} ({} bytes)", filename, encoded.len());
        Ok(())
    }
    
    pub fn load(filename: &str, action_space: usize, state_space: usize) -> Result<Self, Box<dyn std::error::Error>> {
        let data = std::fs::read(filename)?;
        let q_table: HashMap<(usize, usize), f32> = bincode::deserialize(&data)?;
        println!("📂 Loaded model from: {} ({} entries)", filename, q_table.len());
        Ok(Self { q_table, action_space, state_space })
    }
    
    pub fn size(&self) -> usize {
        self.q_table.len()
    }
}
