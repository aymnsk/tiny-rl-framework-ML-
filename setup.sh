#!/bin/bash
cargo init --name tiny-rl --vcs none

# Create Cargo.toml
cat > Cargo.toml << 'TOML'
[package]
name = "tiny-rl"
version = "0.1.0"
edition = "2021"

[dependencies]
rand = "0.8"

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
TOML

# Create directory structure
mkdir -p src/agent src/env

# Create agent files
cat > src/agent/mod.rs << 'AGENTMOD'
pub mod q_learning;
AGENTMOD

cat > src/agent/q_learning.rs << 'QL'
use std::collections::HashMap;

pub struct QLearning {
    q_table: HashMap<(u8, u8), f32>,
}

impl QLearning {
    pub fn new() -> Self {
        Self { q_table: HashMap::new() }
    }
    
    pub fn get_q(&self, state: u8, action: u8) -> f32 {
        *self.q_table.get(&(state, action)).unwrap_or(&0.0)
    }
    
    pub fn update(&mut self, state: u8, action: u8, reward: f32, 
                  next_state: u8, learning_rate: f32, discount: f32) {
        let current_q = self.get_q(state, action);
        let mut max_next_q = 0.0;
        for a in 0..4 {
            let q = self.get_q(next_state, a);
            if q > max_next_q { max_next_q = q; }
        }
        let new_q = current_q + learning_rate * (reward + discount * max_next_q - current_q);
        self.q_table.insert((state, action), new_q);
    }
}
QL

# Create env files
cat > src/env/mod.rs << 'ENVMOD'
pub mod grid;
ENVMOD

cat > src/env/grid.rs << 'GRID'
pub struct GridWorld {
    pub position: u8,
}

impl GridWorld {
    pub fn new() -> Self { Self { position: 0 } }
    pub fn step(&mut self, action: u8) -> (f32, bool) {
        match action {
            0 if self.position > 0 => self.position -= 1,
            1 if self.position < 9 => self.position += 1,
            _ => {},
        }
        let reward = if self.position == 9 { 1.0 } else { -0.1 };
        let done = self.position == 9;
        (reward, done)
    }
    pub fn reset(&mut self) { self.position = 0; }
    pub fn get_state(&self) -> u8 { self.position }
}
GRID

# Create main.rs
cat > src/main.rs << 'MAIN'
mod agent;
mod env;
use agent::q_learning::QLearning;
use env::grid::GridWorld;
use rand::Rng;

fn main() {
    println!("🚀 Starting Tiny RL Agent...");
    let mut agent = QLearning::new();
    let mut env = GridWorld::new();
    let learning_rate = 0.1;
    let discount = 0.9;
    let episodes = 100;
    
    println!("Training for {} episodes...", episodes);
    for episode in 0..episodes {
        env.reset();
        let mut total_reward = 0.0;
        let mut steps = 0;
        loop {
            let state = env.get_state();
            let action = if rand::thread_rng().gen::<f32>() < 0.3 { 0 } else { 1 };
            let (reward, done) = env.step(action);
            let next_state = env.get_state();
            agent.update(state, action, reward, next_state, learning_rate, discount);
            total_reward += reward;
            steps += 1;
            if done || steps > 50 { break; }
        }
        if episode % 20 == 0 {
            println!("Episode {}: reward={:.2}, steps={}", episode, total_reward, steps);
        }
    }
    
    println!("\n🎯 Testing trained agent...");
    env.reset();
    let mut steps = 0;
    while steps < 20 {
        let state = env.get_state();
        let q_left = agent.get_q(state, 0);
        let q_right = agent.get_q(state, 1);
        let action = if q_left > q_right { 0 } else { 1 };
        let (reward, done) = env.step(action);
        println!("Step {}: Pos={}, Action={}, Reward={:.2}", steps, state, action, reward);
        if done { println!("✅ Reached goal!"); break; }
        steps += 1;
    }
    println!("\n✨ Phase 1 Complete! Working RL agent.");
}
MAIN

echo "Setup complete! Run: cargo build --release && ./target/release/tiny-rl"
