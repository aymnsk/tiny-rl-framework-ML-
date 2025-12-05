use clap::{Parser, Subcommand, ValueEnum};

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum EnvChoice {
    Grid,
    Maze,
    Cliff,
}

#[derive(Parser)]
#[command(name = "tiny-rl")]
#[command(about = "Tiny Reinforcement Learning Agent", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Train a new model
    Train {
        /// Environment to train on
        #[arg(short, long, value_enum, default_value_t = EnvChoice::Grid)]
        env: EnvChoice,
        
        /// Number of training episodes
        #[arg(short = 'e', long, default_value_t = 200)]
        episodes: usize,
        
        /// Learning rate (alpha)
        #[arg(short = 'r', long, default_value_t = 0.1)]
        learning_rate: f32,
        
        /// Discount factor (gamma)
        #[arg(short = 'd', long, default_value_t = 0.95)]
        discount: f32,
        
        /// Output model file
        #[arg(short = 'o', long, default_value = "model.bin")]
        output: String,
        
        /// Show learning progress
        #[arg(short = 'v', long, default_value_t = false)]
        verbose: bool,
        
        /// Render environment during training (slower)
        #[arg(long, default_value_t = false)]
        render: bool,
        
        /// Save metrics to CSV file
        #[arg(long)]
        log_csv: Option<String>,
        
        /// Save metrics to JSON file
        #[arg(long)]
        log_json: Option<String>,
        
        /// Show ASCII plot after training
        #[arg(long, default_value_t = false)]
        plot: bool,
    },
    
    /// Test a trained model
    Test {
        /// Model file to load
        #[arg(short, long, default_value = "model.bin")]
        model: String,
        
        /// Environment to test on
        #[arg(short, long, value_enum, default_value_t = EnvChoice::Grid)]
        env: EnvChoice,
        
        /// Number of test episodes
        #[arg(short = 'e', long, default_value_t = 5)]
        episodes: usize,
    },
    
    /// Run interactive demo
    Demo {
        /// Environment to demo
        #[arg(short, long, value_enum, default_value_t = EnvChoice::Grid)]
        env: EnvChoice,
        
        /// Model file to load (optional)
        #[arg(short, long)]
        model: Option<String>,
    },
    
    /// Show model info
    Info {
        /// Model file to inspect
        #[arg(default_value = "model.bin")]
        model: String,
        
        /// Environment the model was trained on
        #[arg(short, long, value_enum, default_value_t = EnvChoice::Grid)]
        env: EnvChoice,
    },
    
    /// List available environments
    List,
}
