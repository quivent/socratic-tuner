//! Memory Watchdog - Circuit Breaker for Runaway ML Processes
//!
//! Monitors system memory and automatically kills the largest ML process
//! when memory exceeds critical threshold. Runs as a background thread.

use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Memory thresholds (percentage of total RAM)
const WARN_THRESHOLD: f64 = 85.0;
const DANGER_THRESHOLD: f64 = 92.0;
const CRITICAL_THRESHOLD: f64 = 96.0;
const CHECK_INTERVAL_SECS: u64 = 5;
const KILL_COOLDOWN_SECS: u64 = 30;

/// ML process patterns to monitor
const ML_PATTERNS: &[&str] = &[
    "python", "python3", "mlx", "llama",
    "experiment", "train", "socratic",
    "ollama", "torch", "tensorflow"
];

/// Protected processes - never kill these
const PROTECTED: &[&str] = &[
    "kernel_task", "launchd", "WindowServer",
    "loginwindow", "Finder", "SystemUIServer",
    "memory_watchdog", "socratic-tuner"
];

/// Memory statistics
#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub total_mb: u64,
    pub free_mb: u64,
    pub inactive_mb: u64,
    pub wired_mb: u64,
    pub active_mb: u64,
}

impl MemoryStats {
    /// Effective used percentage (inactive is reclaimable)
    pub fn used_percent(&self) -> f64 {
        if self.total_mb == 0 {
            return 0.0;
        }
        let effective_used = self.total_mb - self.free_mb - self.inactive_mb;
        (effective_used as f64 / self.total_mb as f64) * 100.0
    }
}

/// ML process info
#[derive(Debug, Clone)]
pub struct MLProcess {
    pub pid: u32,
    pub name: String,
    pub memory_mb: u64,
}

/// Memory Watchdog state
pub struct MemoryWatchdog {
    running: Arc<AtomicBool>,
    thread_handle: Option<thread::JoinHandle<()>>,
    last_kill_time: Arc<Mutex<std::time::Instant>>,
    enabled: Arc<AtomicBool>,
}

impl MemoryWatchdog {
    /// Create a new watchdog (not yet started)
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            thread_handle: None,
            last_kill_time: Arc::new(Mutex::new(std::time::Instant::now() - Duration::from_secs(KILL_COOLDOWN_SECS + 1))),
            enabled: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Start the watchdog background thread
    pub fn start(&mut self) {
        if self.running.load(Ordering::SeqCst) {
            log::info!("Memory watchdog already running");
            return;
        }

        self.running.store(true, Ordering::SeqCst);
        let running = self.running.clone();
        let last_kill_time = self.last_kill_time.clone();
        let enabled = self.enabled.clone();

        let handle = thread::spawn(move || {
            log::info!("Memory watchdog started");
            log::info!("Thresholds: WARN={}% DANGER={}% CRITICAL={}%",
                WARN_THRESHOLD, DANGER_THRESHOLD, CRITICAL_THRESHOLD);

            let mut check_count = 0u64;

            while running.load(Ordering::SeqCst) {
                if enabled.load(Ordering::SeqCst) {
                    if let Err(e) = Self::check_and_act(&last_kill_time) {
                        log::error!("Watchdog check failed: {}", e);
                    }
                }

                check_count += 1;

                // Log periodic status every 60 checks (~5 minutes)
                if check_count % 60 == 0 {
                    if let Ok(stats) = Self::get_memory_stats() {
                        log::info!("Watchdog status: {:.1}% memory used", stats.used_percent());
                    }
                }

                thread::sleep(Duration::from_secs(CHECK_INTERVAL_SECS));
            }

            log::info!("Memory watchdog stopped");
        });

        self.thread_handle = Some(handle);
    }

    /// Stop the watchdog
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }

    /// Enable/disable auto-kill
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
        log::info!("Memory watchdog auto-kill: {}", if enabled { "enabled" } else { "disabled" });
    }

    /// Check memory and take action if needed
    fn check_and_act(last_kill_time: &Arc<Mutex<std::time::Instant>>) -> Result<(), String> {
        let stats = Self::get_memory_stats()?;
        let used_pct = stats.used_percent();

        // Determine alert level
        let level = if used_pct >= CRITICAL_THRESHOLD {
            "CRITICAL"
        } else if used_pct >= DANGER_THRESHOLD {
            "DANGER"
        } else if used_pct >= WARN_THRESHOLD {
            "WARN"
        } else {
            "OK"
        };

        // Get ML processes
        let ml_procs = Self::get_ml_processes()?;
        let ml_total_mb: u64 = ml_procs.iter().map(|p| p.memory_mb).sum();

        // Log based on level
        match level {
            "WARN" => {
                log::warn!("Memory at {:.1}% | Free: {}MB | ML processes: {} ({:.1}GB)",
                    used_pct, stats.free_mb, ml_procs.len(), ml_total_mb as f64 / 1024.0);
            }
            "DANGER" => {
                log::warn!("DANGER: Memory at {:.1}% | Free: {}MB | ML processes: {} ({:.1}GB)",
                    used_pct, stats.free_mb, ml_procs.len(), ml_total_mb as f64 / 1024.0);
            }
            "CRITICAL" => {
                log::error!("CRITICAL: Memory at {:.1}% | Free: {}MB | ML processes: {} ({:.1}GB)",
                    used_pct, stats.free_mb, ml_procs.len(), ml_total_mb as f64 / 1024.0);

                // Check kill cooldown
                let now = std::time::Instant::now();
                let mut last_kill = last_kill_time.lock().map_err(|e| e.to_string())?;

                if now.duration_since(*last_kill).as_secs() < KILL_COOLDOWN_SECS {
                    log::info!("Kill cooldown active");
                    return Ok(());
                }

                // Kill largest ML process
                if let Some(target) = ml_procs.first() {
                    log::error!("AUTO-KILL: {} (PID {}) using {:.1}GB",
                        target.name, target.pid, target.memory_mb as f64 / 1024.0);

                    if Self::kill_process(target.pid)? {
                        *last_kill = now;
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// Get system memory statistics
    fn get_memory_stats() -> Result<MemoryStats, String> {
        // Get total memory
        let output = Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .map_err(|e| format!("Failed to get total memory: {}", e))?;

        let total_bytes: u64 = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .map_err(|e| format!("Failed to parse total memory: {}", e))?;

        let total_mb = total_bytes / (1024 * 1024);

        // Get vm_stat output
        let output = Command::new("vm_stat")
            .output()
            .map_err(|e| format!("Failed to run vm_stat: {}", e))?;

        let vm_stat = String::from_utf8_lossy(&output.stdout);

        // Parse page size (usually 16384 on Apple Silicon)
        let page_size: u64 = vm_stat
            .lines()
            .next()
            .and_then(|line| {
                line.split("page size of ")
                    .nth(1)
                    .and_then(|s| s.split(' ').next())
                    .and_then(|s| s.parse().ok())
            })
            .unwrap_or(16384);

        let parse_pages = |key: &str| -> u64 {
            vm_stat
                .lines()
                .find(|line| line.starts_with(key))
                .and_then(|line| {
                    line.split(':')
                        .nth(1)
                        .map(|s| s.trim().trim_end_matches('.'))
                        .and_then(|s| s.parse::<u64>().ok())
                })
                .unwrap_or(0)
        };

        let pages_to_mb = |pages: u64| -> u64 {
            (pages * page_size) / (1024 * 1024)
        };

        Ok(MemoryStats {
            total_mb,
            free_mb: pages_to_mb(parse_pages("Pages free")),
            inactive_mb: pages_to_mb(parse_pages("Pages inactive")),
            wired_mb: pages_to_mb(parse_pages("Pages wired down")),
            active_mb: pages_to_mb(parse_pages("Pages active")),
        })
    }

    /// Get ML processes consuming significant memory
    fn get_ml_processes() -> Result<Vec<MLProcess>, String> {
        let output = Command::new("ps")
            .args(["-eo", "pid,rss,command"])
            .output()
            .map_err(|e| format!("Failed to run ps: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut processes = Vec::new();

        for line in stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                continue;
            }

            let pid: u32 = match parts[0].parse() {
                Ok(p) => p,
                Err(_) => continue,
            };

            let rss_kb: u64 = parts[1].parse().unwrap_or(0);
            let memory_mb = rss_kb / 1024;

            // Only track processes > 500MB
            if memory_mb < 500 {
                continue;
            }

            let command = parts[2..].join(" ");
            let cmd_lower = command.to_lowercase();

            // Check if it's an ML process
            let is_ml = ML_PATTERNS.iter().any(|p| cmd_lower.contains(p));
            if !is_ml {
                continue;
            }

            // Extract short name
            let name = command
                .split('/')
                .last()
                .unwrap_or(&command)
                .split_whitespace()
                .next()
                .unwrap_or("unknown")
                .to_string();

            // Skip protected processes
            if PROTECTED.iter().any(|p| name.contains(p)) {
                continue;
            }

            processes.push(MLProcess {
                pid,
                name,
                memory_mb,
            });
        }

        // Sort by memory descending
        processes.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb));

        Ok(processes)
    }

    /// Kill a process by PID
    fn kill_process(pid: u32) -> Result<bool, String> {
        // Safety check
        if pid <= 1 {
            return Err("Cannot kill system process".to_string());
        }

        // Send SIGTERM
        let output = Command::new("kill")
            .args(["-15", &pid.to_string()])
            .output()
            .map_err(|e| format!("Failed to execute kill: {}", e))?;

        if output.status.success() {
            log::info!("Sent SIGTERM to PID {}", pid);

            // Wait briefly and send SIGKILL if still alive
            thread::sleep(Duration::from_secs(2));

            let check = Command::new("kill")
                .args(["-0", &pid.to_string()])
                .output();

            if check.map(|o| o.status.success()).unwrap_or(false) {
                // Still alive, use SIGKILL
                let _ = Command::new("kill")
                    .args(["-9", &pid.to_string()])
                    .output();
                log::info!("Sent SIGKILL to PID {}", pid);
            }

            Ok(true)
        } else {
            let err = String::from_utf8_lossy(&output.stderr);
            Err(format!("Failed to kill PID {}: {}", pid, err))
        }
    }
}

impl Default for MemoryWatchdog {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MemoryWatchdog {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Global watchdog instance
static WATCHDOG: std::sync::OnceLock<Mutex<MemoryWatchdog>> = std::sync::OnceLock::new();

/// Start the global memory watchdog
pub fn start_global_watchdog() {
    let watchdog = WATCHDOG.get_or_init(|| Mutex::new(MemoryWatchdog::new()));
    if let Ok(mut guard) = watchdog.lock() {
        guard.start();
    }
}

/// Stop the global memory watchdog
pub fn stop_global_watchdog() {
    if let Some(watchdog) = WATCHDOG.get() {
        if let Ok(mut guard) = watchdog.lock() {
            guard.stop();
        }
    }
}

/// Enable/disable auto-kill on global watchdog
pub fn set_watchdog_enabled(enabled: bool) {
    if let Some(watchdog) = WATCHDOG.get() {
        if let Ok(guard) = watchdog.lock() {
            guard.set_enabled(enabled);
        }
    }
}
