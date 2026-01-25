//! Python process management for MLX operations
//!
//! Manages the Python backend that handles:
//! - Model loading and inference
//! - Signal detection during generation
//! - Wave propagation and LoRA updates
//! - KV cache management

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::sync::mpsc;

/// Neurotransmitter signals from a generation step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeurotransmitterSignals {
    pub turn_idx: i32,
    pub token_idx: i32,

    // Raw scores
    pub gaba: f64,      // Clarity, calm
    pub dopamine: f64,  // Insight, improvement
    pub ne: f64,        // Focus, efficiency
    pub glutamate: f64, // Raw activation
    pub ach: f64,       // Retrieval, attention
    pub serotonin: f64, // Stability

    // Derived metrics
    pub entropy: f64,
    pub perplexity: f64,
    pub attention_sparsity: f64,
}

/// Layer distribution data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDistribution {
    pub percentages: Vec<f64>, // 80 layers
    pub top_10_layers: Vec<(i32, f64)>,
    pub total_delta: f64,
}

/// Response from a generation turn
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnResponse {
    pub turn_idx: i32,
    pub prompt: String,
    pub response: String,
    pub signals: Vec<NeurotransmitterSignals>, // Per-token signals
    pub aggregated: AggregatedSignals,
    pub layer_dist: LayerDistribution,
    pub delta: f64,
}

/// Aggregated signals for a turn
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedSignals {
    pub gaba_mean: f64,
    pub dopamine_peak: f64,
    pub ne_mean: f64,
    pub ach_peak: f64,
    pub glutamate_mean: f64,
    pub serotonin_score: f64,
    pub consolidation_weight: f64,
}

/// Python process state
#[derive(Debug, Clone, PartialEq)]
pub enum ProcessState {
    Stopped,
    Starting,
    Ready,
    Busy,
    Error(String),
}

/// Messages sent to Python
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum PythonCommand {
    Init {
        model_path: String,
        adapter_path: Option<String>,
    },
    Generate {
        prompt: String,
    },
    Save {
        path: String,
    },
    Load {
        path: String,
    },
    Status,
    Shutdown,
}

/// Messages received from Python
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum PythonResponse {
    Ready,
    TurnComplete {
        data: TurnResponse,
    },
    Saved {
        path: String,
    },
    Loaded {
        path: String,
    },
    Status {
        state: String,
        turn_count: i32,
        total_delta: f64,
    },
    Error {
        message: String,
    },
    Signal {
        signals: NeurotransmitterSignals,
    }, // Real-time signal stream
}

/// Python process manager
pub struct PythonManager {
    process: Option<Child>,
    state: Arc<Mutex<ProcessState>>,
    signal_tx: Option<mpsc::UnboundedSender<NeurotransmitterSignals>>,
}

impl Default for PythonManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PythonManager {
    pub fn new() -> Self {
        Self {
            process: None,
            state: Arc::new(Mutex::new(ProcessState::Stopped)),
            signal_tx: None,
        }
    }

    /// Set the signal sender for real-time signal streaming
    pub fn set_signal_sender(&mut self, tx: mpsc::UnboundedSender<NeurotransmitterSignals>) {
        self.signal_tx = Some(tx);
    }

    /// Get current process state
    pub fn get_state(&self) -> ProcessState {
        self.state.lock().map(|g| g.clone()).unwrap_or(ProcessState::Error("Lock failed".to_string()))
    }

    /// Start the Python process
    pub fn start(&mut self, python_path: &str, script_path: &str) -> Result<(), String> {
        if self.process.is_some() {
            return Err("Process already running".to_string());
        }

        if let Ok(mut guard) = self.state.lock() {
            *guard = ProcessState::Starting;
        }

        let mut child = Command::new(python_path)
            .arg(script_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start Python: {}", e))?;

        // Set up stdout reader in a separate thread
        let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
        let state_clone = Arc::clone(&self.state);
        let signal_tx = self.signal_tx.clone();

        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                // Try to parse as JSON response
                if let Ok(response) = serde_json::from_str::<PythonResponse>(&line) {
                    match response {
                        PythonResponse::Ready => {
                            if let Ok(mut guard) = state_clone.lock() {
                                *guard = ProcessState::Ready;
                            }
                        }
                        PythonResponse::Signal { signals } => {
                            if let Some(ref tx) = signal_tx {
                                let _ = tx.send(signals);
                            }
                        }
                        PythonResponse::Error { message } => {
                            if let Ok(mut guard) = state_clone.lock() {
                                *guard = ProcessState::Error(message);
                            }
                        }
                        _ => {}
                    }
                }
            }
        });

        self.process = Some(child);
        Ok(())
    }

    /// Send a command to the Python process
    pub fn send_command(&mut self, cmd: PythonCommand) -> Result<(), String> {
        let process = self.process.as_mut().ok_or("Process not running")?;

        let stdin = process.stdin.as_mut().ok_or("Failed to get stdin")?;

        let json = serde_json::to_string(&cmd)
            .map_err(|e| format!("Failed to serialize command: {}", e))?;

        writeln!(stdin, "{}", json).map_err(|e| format!("Failed to write to stdin: {}", e))?;

        Ok(())
    }

    /// Stop the Python process
    pub fn stop(&mut self) -> Result<(), String> {
        if let Some(mut process) = self.process.take() {
            let _ = self.send_command(PythonCommand::Shutdown);
            let _ = process.wait();
            if let Ok(mut guard) = self.state.lock() {
                *guard = ProcessState::Stopped;
            }
        }
        Ok(())
    }
}

impl Drop for PythonManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Generate mock signals for testing without Python backend
pub fn generate_mock_signals(turn_idx: i32, token_count: i32) -> Vec<NeurotransmitterSignals> {
    use std::f64::consts::PI;

    (0..token_count)
        .map(|t| {
            let phase = (t as f64 / token_count as f64) * PI;

            NeurotransmitterSignals {
                turn_idx,
                token_idx: t,
                gaba: 0.5 + 0.3 * (phase * 2.0).sin(),
                dopamine: if t == token_count / 2 {
                    0.8
                } else {
                    0.2 + 0.1 * phase.sin()
                },
                ne: 0.6 + 0.2 * (phase * 1.5).cos(),
                glutamate: 0.4 + 0.3 * (phase).sin(),
                ach: if turn_idx > 3 { 0.7 } else { 0.3 },
                serotonin: 0.5,
                entropy: 2.0 + 0.5 * (phase * 3.0).sin(),
                perplexity: 10.0 + 5.0 * (phase * 2.0).cos(),
                attention_sparsity: 0.4 + 0.2 * phase.sin(),
            }
        })
        .collect()
}

/// Generate mock layer distribution
pub fn generate_mock_layer_distribution() -> LayerDistribution {
    // Simulate late-layer concentration pattern from research
    let mut percentages = vec![0.0; 80];

    for (i, percentage) in percentages.iter_mut().enumerate() {
        let base = match i {
            0..=10 => 0.5 + (i as f64 * 0.05),
            11..=20 => 0.8 + (i as f64 * 0.02),
            21..=40 => 1.0 + (i as f64 * 0.01),
            41..=60 => 1.2 + (i as f64 * 0.015),
            61..=70 => 1.5 + ((i - 60) as f64 * 0.05),
            _ => 2.0 + ((i - 70) as f64 * 0.1),
        };
        *percentage = base + (rand_f64() * 0.2);
    }

    // Normalize
    let total: f64 = percentages.iter().sum();
    for p in &mut percentages {
        *p = *p / total * 100.0;
    }

    // Top 10
    let mut indexed: Vec<(i32, f64)> = percentages
        .iter()
        .enumerate()
        .map(|(i, &p)| (i as i32, p))
        .collect();
    indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top_10 = indexed.into_iter().take(10).collect();

    LayerDistribution {
        percentages,
        top_10_layers: top_10,
        total_delta: 0.001 + rand_f64() * 0.002,
    }
}

fn rand_f64() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    nanos as f64 / u32::MAX as f64
}
