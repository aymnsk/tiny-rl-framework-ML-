mod agent;
mod env;
mod cli;
mod metrics;

use agent::q_learning::QLearning;
use clap::Parser;
use cli::{Cli, Commands, EnvChoice};
use metrics::{MetricsLogger, TrainingMetrics};

// Helper to create environment based on choice
fn create_env(env_type: EnvChoice) -> Box<dyn env::Environment> {
    match env_type {
        EnvChoice::Grid => Box::new(env::grid::GridWorld::new()),
        EnvChoice::Maze => Box::new(env::maze::Maze::new()),
        EnvChoice::Cliff => Box::new(env::cliff::CliffWorld::new()),
    }
}

fn train_model(
    env_type: EnvChoice,
    episodes: usize,
    learning_rate: f32,
    discount: f32,
    output: &str,
    verbose: bool,
    render: bool,
    log_csv: Option<String>,
    log_json: Option<String>,
    plot: bool,
) {
    let mut env = create_env(env_type);
    let action_space = env.action_space();
    let state_space = env.state_space();
    
    println!("🤖 Training {} Agent...", env.name());
    println!("  Episodes: {}, LR: {}, Discount: {}, Actions: {}, States: {}", 
             episodes, learning_rate, discount, action_space, state_space);
    
    // Initialize metrics logger
    let mut logger = MetricsLogger::new();
    if let Some(csv_file) = &log_csv {
        logger = logger.with_csv(csv_file);
    }
    if let Some(json_file) = &log_json {
        logger = logger.with_json(json_file);
    }
    
    let mut agent = QLearning::new(action_space, state_space);
    let mut epsilon = 1.0;
    
    let mut best_reward = f32::NEG_INFINITY;
    let mut convergence_count = 0;
    
    for episode in 0..episodes {
        env.reset();
        let mut total_reward = 0.0;
        let mut steps = 0;
        let mut success = false;
        
        loop {
            let state = env.get_state();
            let action = agent.get_action(state, epsilon);
            let (reward, done) = env.step(action as u8);
            let next_state = env.get_state();
            
            agent.update(state, action, reward, next_state, learning_rate, discount);
            
            total_reward += reward;
            steps += 1;
            
            if render && steps % 5 == 0 {
                env.render();
                println!("  Step {}, Action: {}, Reward: {:.2}", steps, action, reward);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            
            if done {
                success = true;
                break;
            }
            
            if steps > env.max_steps() {
                break;
            }
        }
        
        // Record metrics for this episode
        logger.record(TrainingMetrics {
            episode,
            reward: total_reward,
            steps,
            epsilon,
            entries: agent.size(),
            success,
        });
        
        // Track best performance
        if total_reward > best_reward {
            best_reward = total_reward;
            convergence_count = 0;
        } else {
            convergence_count += 1;
        }
        
        // Decay epsilon
        epsilon = (0.99 * epsilon).max(0.01);
        
        if verbose && episode % 20 == 0 {
            println!("  Episode {}: ε={:.3}, reward={:.2}, steps={}, entries={}", 
                    episode, epsilon, total_reward, steps, agent.size());
        }
        
        // Early stopping if converged
        if convergence_count > 50 && episode > 100 {
            println!("  🎯 Early stopping at episode {} (converged)", episode);
            break;
        }
    }
    
    // Save metrics
    if let Err(e) = logger.save() {
        eprintln!("  ❌ Failed to save metrics: {}", e);
    }
    
    // Show ASCII plot if requested
    if plot {
        logger.plot_ascii();
    }
    
    // Show summary
    logger.summary();
    
    // Save the model
    if let Err(e) = agent.save(output) {
        eprintln!("❌ Failed to save model: {}", e);
    } else {
        println!("✅ Training complete! Model saved to: {}", output);
        
        // Show learned policy (for simple environments)
        if verbose && state_space <= 50 {
            println!("\n📊 Learned Policy (sample):");
            for state in 0..std::cmp::min(10, state_space) {
                let action = agent.best_action(state);
                let mut q_values = String::new();
                for a in 0..std::cmp::min(3, action_space) {
                    q_values.push_str(&format!("{}:{:.3} ", a, agent.get_q(state, a)));
                }
                println!("  State {}: Action {} [{}]", state, action, q_values);
            }
        }
    }
}

fn test_model(
    model_file: &str,
    env_type: EnvChoice,
    test_episodes: usize,
) {
    println!("🧪 Testing model: {} on {:?}", model_file, env_type);
    
    let mut env = create_env(env_type);
    let action_space = env.action_space();
    let state_space = env.state_space();
    
    let agent = match QLearning::load(model_file, action_space, state_space) {
        Ok(agent) => agent,
        Err(e) => {
            eprintln!("❌ Failed to load model: {}", e);
            return;
        }
    };
    
    println!("  Loaded {} Q-values", agent.size());
    
    let mut total_test_reward = 0.0;
    let mut successes = 0;
    let mut total_steps = 0;
    
    for test in 0..test_episodes {
        env.reset();
        let mut episode_reward = 0.0;
        let mut steps = 0;
        
        while steps < env.max_steps() {
            let state = env.get_state();
            let action = agent.best_action(state);
            let (reward, done) = env.step(action as u8);
            
            episode_reward += reward;
            steps += 1;
            
            if done {
                successes += 1;
                break;
            }
        }
        
        total_test_reward += episode_reward;
        total_steps += steps;
        println!("  Test {}: reward={:.2}, steps={}", test + 1, episode_reward, steps);
    }
    
    let success_rate = (successes as f32 / test_episodes as f32) * 100.0;
    let avg_reward = total_test_reward / test_episodes as f32;
    let avg_steps = total_steps as f32 / test_episodes as f32;
    
    println!("✅ Test Results:");
    println!("  Success rate: {:.1}% ({}/{})", success_rate, successes, test_episodes);
    println!("  Average reward: {:.2}", avg_reward);
    println!("  Average steps: {:.1}", avg_steps);
}

fn run_demo(
    env_type: EnvChoice,
    model_file: Option<&str>,
) {
    println!("🎮 Interactive Demo: {:?}", env_type);
    
    let mut env = create_env(env_type);
    let action_space = env.action_space();
    let state_space = env.state_space();
    
    let agent = if let Some(file) = model_file {
        match QLearning::load(file, action_space, state_space) {
            Ok(agent) => {
                println!("  Loaded pre-trained model from: {}", file);
                agent
            }
            Err(e) => {
                eprintln!("  ❌ Couldn't load {}: {}. Using fresh agent.", file, e);
                QLearning::new(action_space, state_space)
            }
        }
    } else {
        println!("  Using fresh (untrained) agent");
        QLearning::new(action_space, state_space)
    };
    
    env.reset();
    let mut steps = 0;
    let mut total_reward = 0.0;
    
    println!("\n  Starting demo (press Ctrl+C to stop)...");
    std::thread::sleep(std::time::Duration::from_millis(1000));
    
    while steps < env.max_steps() {
        println!("\n  Step {}:", steps);
        env.render();
        
        let state = env.get_state();
        let action = agent.best_action(state);
        let (reward, done) = env.step(action as u8);
        
        let action_names = match env_type {
            EnvChoice::Grid => vec!["← Left", "→ Right"],
            _ => vec!["↑ Up", "→ Right", "↓ Down", "← Left"],
        };
        
        let action_name = if action < action_names.len() {
            action_names[action]
        } else {
            "Unknown"
        };
        
        println!("  Action: {} ({})", action_name, action);
        println!("  Reward: {:.2}", reward);
        println!("  State: {}", state);
        
        total_reward += reward;
        steps += 1;
        
        if done {
            println!("\n  ✅ Reached goal in {} steps! Total reward: {:.2}", steps, total_reward);
            return;
        }
        
        // Pause between steps
        std::thread::sleep(std::time::Duration::from_millis(800));
    }
    
    println!("\n  ❌ Didn't reach goal in {} steps. Final reward: {:.2}", steps, total_reward);
}

fn show_model_info(
    model_file: &str,
    env_type: EnvChoice,
) {
    println!("📋 Model Info: {} trained on {:?}", model_file, env_type);
    
    let env = create_env(env_type);
    let action_space = env.action_space();
    let state_space = env.state_space();
    
    match QLearning::load(model_file, action_space, state_space) {
        Ok(agent) => {
            println!("  Entries: {}", agent.size());
            println!("  Action space: {}, State space: {}", action_space, state_space);
            
            // Show a sample of learned Q-values
            if state_space <= 20 {
                println!("  Sample Q-values:");
                for state in 0..std::cmp::min(5, state_space) {
                    print!("    State {}: ", state);
                    for action in 0..std::cmp::min(3, action_space) {
                        print!("{}:{:.3} ", action, agent.get_q(state, action));
                    }
                    println!("→ Best action: {}", agent.best_action(state));
                }
            } else {
                println!("  (Environment too large to display all Q-values)");
            }
        }
        Err(e) => {
            eprintln!("  ❌ Failed to load model: {}", e);
        }
    }
}

fn list_environments() {
    println!("🌍 Available Environments:");
    println!("  grid   - Simple 10-position grid world (2 actions)");
    println!("  maze   - 6x6 maze with walls (4 actions)");
    println!("  cliff  - 4x12 cliff walking (dangerous!) (4 actions)");
    println!("\nUsage: tiny-rl train --env <name>");
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Train { env, episodes, learning_rate, discount, output, verbose, render, log_csv, log_json, plot } => {
            train_model(env, episodes, learning_rate, discount, &output, verbose, render, log_csv, log_json, plot);
        }
        Commands::Test { model, env, episodes } => {
            test_model(&model, env, episodes);
        }
        Commands::Demo { env, model } => {
            run_demo(env, model.as_deref());
        }
        Commands::Info { model, env } => {
            show_model_info(&model, env);
        }
        Commands::List => {
            list_environments();
        }
    }
}
