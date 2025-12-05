use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::Write;

#[derive(Serialize, Deserialize, Clone)]
pub struct TrainingMetrics {
    pub episode: usize,
    pub reward: f32,
    pub steps: usize,
    pub epsilon: f32,
    pub entries: usize,
    pub success: bool,
}

pub struct MetricsLogger {
    metrics: Vec<TrainingMetrics>,
    csv_file: Option<String>,
    json_file: Option<String>,
}

impl MetricsLogger {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
            csv_file: None,
            json_file: None,
        }
    }
    
    pub fn with_csv(mut self, filename: &str) -> Self {
        self.csv_file = Some(filename.to_string());
        self
    }
    
    pub fn with_json(mut self, filename: &str) -> Self {
        self.json_file = Some(filename.to_string());
        self
    }
    
    pub fn record(&mut self, metrics: TrainingMetrics) {
        self.metrics.push(metrics);
    }
    
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(csv_file) = &self.csv_file {
            self.save_csv(csv_file)?;
            println!("  📄 Saved metrics to CSV: {}", csv_file);
        }
        
        if let Some(json_file) = &self.json_file {
            self.save_json(json_file)?;
            println!("  📄 Saved metrics to JSON: {}", json_file);
        }
        
        Ok(())
    }
    
    fn save_csv(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = File::create(filename)?;
        writeln!(file, "episode,reward,steps,epsilon,entries,success")?;
        
        for m in &self.metrics {
            writeln!(file, "{},{:.4},{},{:.4},{},{}", 
                    m.episode, m.reward, m.steps, m.epsilon, m.entries, m.success)?;
        }
        
        Ok(())
    }
    
    fn save_json(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.metrics)?;
        std::fs::write(filename, json)?;
        Ok(())
    }
    
    pub fn plot_ascii(&self) {
        if self.metrics.is_empty() {
            println!("  📈 No metrics to plot");
            return;
        }
        
        println!("\n📈 Training Progress:");
        println!("  Rewards over time (ASCII chart):");
        
        // Get last 50 episodes or all if less
        let start_idx = if self.metrics.len() > 50 {
            self.metrics.len() - 50
        } else {
            0
        };
        
        let plot_metrics = &self.metrics[start_idx..];
        
        // Find min and max rewards for scaling
        let min_reward = plot_metrics.iter().map(|m| m.reward).fold(f32::INFINITY, f32::min);
        let max_reward = plot_metrics.iter().map(|m| m.reward).fold(f32::NEG_INFINITY, f32::max);
        let range = max_reward - min_reward;
        
        if range <= 0.0 {
            println!("  (Not enough variation to plot)");
            return;
        }
        
        // Show about 20 data points
        let step = std::cmp::max(1, plot_metrics.len() / 20);
        
        for i in (0..plot_metrics.len()).step_by(step) {
            let m = &plot_metrics[i];
            let normalized = if range > 0.0 { (m.reward - min_reward) / range } else { 0.5 };
            let bar_length = (normalized * 40.0) as usize;
            
            let bar = "█".repeat(bar_length);
            let success_marker = if m.success { "✅" } else { "  " };
            let episode_num = m.episode;
            
            println!("  Episode {:3}: {}{} reward={:7.2}, ε={:.3}", 
                    episode_num, bar, success_marker, m.reward, m.epsilon);
        }
        
        println!("  └─ Min: {:.2}, Max: {:.2}, Avg: {:.2}", 
                min_reward, max_reward,
                plot_metrics.iter().map(|m| m.reward).sum::<f32>() / plot_metrics.len() as f32);
    }
    
    pub fn summary(&self) {
        if self.metrics.is_empty() {
            return;
        }
        
        let total_episodes = self.metrics.len();
        let successes = self.metrics.iter().filter(|m| m.success).count();
        let success_rate = (successes as f32 / total_episodes as f32) * 100.0;
        
        // Last 10 episodes performance
        let recent_start = if total_episodes > 10 { total_episodes - 10 } else { 0 };
        let recent_successes = self.metrics[recent_start..].iter().filter(|m| m.success).count();
        let recent_success_rate = (recent_successes as f32 / (total_episodes - recent_start) as f32) * 100.0;
        
        let avg_reward = self.metrics.iter().map(|m| m.reward).sum::<f32>() / total_episodes as f32;
        let avg_steps = self.metrics.iter().map(|m| m.steps as f32).sum::<f32>() / total_episodes as f32;
        let avg_entries = self.metrics.iter().map(|m| m.entries as f32).sum::<f32>() / total_episodes as f32;
        
        println!("\n📊 Training Summary:");
        println!("  Total episodes: {}", total_episodes);
        println!("  Success rate: {:.1}% ({}/{})", success_rate, successes, total_episodes);
        println!("  Recent success rate (last 10): {:.1}%", recent_success_rate);
        println!("  Average reward: {:.2}", avg_reward);
        println!("  Average steps: {:.1}", avg_steps);
        println!("  Average Q-table entries: {:.1}", avg_entries);
        
        // Show best episode
        if let Some(best) = self.metrics.iter().max_by(|a, b| a.reward.partial_cmp(&b.reward).unwrap()) {
            println!("  Best episode: {} (reward: {:.2}, steps: {}, ε: {:.3})",
                    best.episode, best.reward, best.steps, best.epsilon);
        }
    }
}
