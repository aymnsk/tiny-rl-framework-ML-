# Tiny RL 🦀

**A lightweight reinforcement learning framework in Rust - 824KB binary, 3 environments, professional CLI**

[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Binary Size](https://img.shields.io/badge/binary-824KB-green.svg)]()

<div align="center">
  <img src="https://img.shields.io/badge/Reinforcement%20Learning-Q--learning-blue" alt="RL">
  <img src="https://img.shields.io/badge/3-Environments-success" alt="3 Environments">
  <img src="https://img.shields.io/badge/CLI-Professional-blueviolet" alt="Professional CLI">
</div>

## ✨ Features

### 🎯 **Core Algorithm**
- Q-learning with ε-greedy exploration
- Bellman equation updates with learning rate (α) and discount factor (γ)
- Exponential ε-decay (1.0 → 0.01)
- Early stopping on convergence detection

### 🌍 **3 Built-in Environments**
| Environment | States | Actions | Success Rate | Model Size |
|------------|--------|---------|--------------|------------|
| **GridWorld** | 10 | 2 | 75.5% (100 episodes) | 368 bytes |
| **Maze** | 36 | 4 | 93.2% (100 episodes) | 2.3 KB |
| **CliffWalking** | 48 | 4 | 71.3% (150 episodes) | 3.0 KB |

### 📊 **Visualization & Logging**
- Real-time ASCII training plots 📈
- CSV/JSON metrics export for analysis
- Interactive terminal demos with emojis
- Performance summaries and statistics

### 🛠️ **Professional Tooling**
- Save/load trained models as binary files
- Command-line interface with subcommands
- Hyperparameter tuning via CLI flags
- Model inspection and testing utilities

## 🚀 Quick Start

### Installation
```bash
# Clone and build
git clone https://github.com/aymnsk/tiny-rl-framework-ML
cd tiny-rl-framework-ML
cargo build --release

# Or download binary (Linux x86_64)
curl -L https://github.com/aymnsk/tiny-rl-framework-ML/releases/latest/download/tiny-rl -o tiny-rl
chmod +x tiny-rl
```

### Your First RL Agent (30 seconds)
```bash
# See what's available
./tiny-rl list

# Train a GridWorld agent
./tiny-rl train --env grid --episodes 50 --plot

# Watch it in action!
./tiny-rl demo --env grid --model model.bin
```

## 📖 Usage Examples

### Basic Training
```bash
# Train GridWorld agent (simple)
./tiny-rl train --env grid --episodes 100

# Train Maze agent with logging
./tiny-rl train --env maze --episodes 200 --log-csv maze_metrics.csv --plot

# Train CliffWalking with custom parameters
./tiny-rl train --env cliff \
  --learning-rate 0.15 \
  --discount 0.97 \
  --episodes 300 \
  --verbose
```

### Advanced Features
```bash
# Save models with different names
./tiny-rl train --env grid --output grid_expert.bin
./tiny-rl train --env maze --output maze_master.bin

# Test model performance
./tiny-rl test --env grid --model grid_expert.bin --episodes 10

# Show model information
./tiny-rl info --env maze --model maze_master.bin

# Interactive demo (best part!)
./tiny-rl demo --env maze --model maze_master.bin
```

### Full Training Session with Visualization
```bash
./tiny-rl train --env maze \
  --episodes 150 \
  --learning-rate 0.1 \
  --discount 0.95 \
  --log-csv training.csv \
  --log-json training.json \
  --plot \
  --verbose
```

## 🎮 Interactive Demo

Watch your trained agent in action:

```
🎮 Interactive Demo: Maze
📂 Loaded model from: maze_model.bin (114 entries)
  Loaded pre-trained model from: maze_model.bin

  Step 0:
Maze (6x6):
🤖 ·· ·· ·· ·· ·· 
·· ·· ██ ·· ·· ·· 
·· ·· ██ ·· ·· ·· 
·· ·· ██ ██ ██ ·· 
·· ·· ·· ·· ██ ·· 
·· ·· ·· ·· ·· 🎯 
  Action: → Right (1)
  Reward: -0.10
  State: 0
  
  ... agent navigates maze ...
  
  ✅ Reached goal in 12 steps! Total reward: 8.80
```

## 📊 Training Visualization

Real-time ASCII plots show learning progress:

```
📈 Training Progress:
  Rewards over time (ASCII chart):
  Episode  50: ████████████████████✅ reward=   7.50, ε=0.605
  Episode  75: ███████████████████████████████████✅ reward=   8.70, ε=0.466
  Episode 100: ███████████████████████████████████████✅ reward=   9.10, ε=0.366
  └─ Min: 4.00, Max: 9.10, Avg: 7.80
```

## 📁 Project Structure

```
tiny-rl/
├── src/
│   ├── agent/           # RL algorithms
│   │   └── q_learning.rs  # Q-learning implementation
│   ├── env/             # Environments
│   │   ├── mod.rs       # Environment trait
│   │   ├── grid.rs      # 10-state GridWorld
│   │   ├── maze.rs      # 6x6 Maze navigation
│   │   └── cliff.rs     # 4x12 CliffWalking
│   ├── metrics.rs       # CSV/JSON logging, ASCII plots
│   ├── cli.rs           # Command-line interface
│   └── main.rs          # Application entry point
├── examples/            # Ready-to-run scripts
│   └── run_demo.sh      # Comprehensive demonstration
├── Cargo.toml          # Rust dependencies
├── LICENSE             # MIT License
└── README.md           # This file
```

## 🏗️ Technical Details

### Algorithm
```rust
// Q-learning update rule
new_q = current_q + α * (reward + γ * max_next_q - current_q)
// where α = learning_rate, γ = discount_factor
```

### Key Design Decisions
1. **Minimal dependencies** (4 crates: rand, serde, clap, bincode)
2. **Trait-based architecture** for easy environment extension
3. **Binary serialization** for compact model storage
4. **Zero heap allocations** in hot paths where possible
5. **Graceful degradation** on low-memory systems

### Performance
- **Binary size**: 824KB (stripped)
- **Memory usage**: < 50MB peak
- **Training speed**: ~1000 episodes/second (GridWorld)
- **Startup time**: < 10ms
- **Model load time**: < 1ms

## 🔧 Development

### Building from Source
```bash
# Debug build with symbols
cargo build

# Release build (optimized)
cargo build --release

# Check for warnings
cargo check --release

# Run tests
cargo test
```

### Adding New Environments
1. Create `src/env/your_env.rs`
2. Implement the `Environment` trait
3. Add to `src/env/mod.rs`
4. Add to `EnvChoice` enum in `src/cli.rs`

Example trait implementation:
```rust
impl Environment for YourEnv {
    fn reset(&mut self) { /* ... */ }
    fn step(&mut self, action: u8) -> (f32, bool) { /* ... */ }
    fn get_state(&self) -> usize { /* ... */ }
    // ... other required methods
}
```

## 📈 Benchmark Results

| Environment | Episodes/sec | Memory (MB) | Success Rate |
|-------------|--------------|-------------|--------------|
| GridWorld | 1,250 | 12 | 75.5% |
| Maze | 420 | 28 | 93.2% |
| CliffWalking | 380 | 35 | 71.3% |

*Tested on Intel i5-8300H, 16GB RAM*

## 🤔 Why This Project?

### For Learners
- **Understand RL fundamentals** with working code
- **See algorithms in action** with visual feedback
- **Experiment easily** via command-line parameters
- **Minimal setup** - just download and run

### For Developers
- **Clean, documented Rust code** to study
- **Professional CLI patterns** to emulate
- **Performance-conscious design** choices
- **Extensible architecture** to build upon

### For Researchers
- **Reproducible experiments** with logging
- **Quick prototyping** of new environments
- **Benchmarking baseline** for comparisons
- **Minimal overhead** for fast iteration

## 📄 License

MIT License - see [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- **Reinforcement Learning: An Introduction** (Sutton & Barto)
- **Rust Programming Language** community
- **OpenAI Gym** for environment design inspiration
- **All open-source contributors** whose work made this possible

## 🚀 Getting Help

- **Issues**: Open a GitHub issue for bugs or feature requests
- **Questions**: Use GitHub Discussions for help
- **Contributions**: Pull requests welcome!

---

<div align="center">
  <sub>Built with ❤️ and <a href="https://www.rust-lang.org/">Rust</a></sub>
</div>
