#!/usr/bin/env python3
"""
Memory Watchdog - Circuit Breaker for Runaway ML Processes

Monitors system memory and automatically kills the largest ML process
when memory exceeds critical threshold. Runs as a daemon.

Usage:
    python memory_watchdog.py              # Run in foreground
    python memory_watchdog.py --daemon     # Run in background
    python memory_watchdog.py --kill-now   # Kill largest ML process immediately
    python memory_watchdog.py --status     # Show current memory status

Thresholds:
    85% - Warning (logged)
    92% - Danger (logged + optional notification)
    96% - Critical (auto-kill largest ML process)
"""

import os
import sys
import time
import signal
import argparse
import subprocess
from pathlib import Path
from datetime import datetime
from dataclasses import dataclass
from typing import List, Optional, Tuple

# === CONFIGURATION ===
WARN_THRESHOLD = 85      # Percentage
DANGER_THRESHOLD = 92
CRITICAL_THRESHOLD = 96
CHECK_INTERVAL = 5       # Seconds between checks
KILL_COOLDOWN = 30       # Seconds between auto-kills
LOG_FILE = Path.home() / ".cache" / "memory_watchdog.log"

# ML process patterns to monitor
ML_PATTERNS = [
    "python", "python3",
    "mlx", "llama",
    "experiment", "train",
    "socratic", "ollama",
    "torch", "tensorflow"
]

# Protected processes - never kill these
PROTECTED = [
    "kernel_task", "launchd", "WindowServer",
    "loginwindow", "Finder", "SystemUIServer",
    "memory_watchdog"  # Don't kill ourselves
]


@dataclass
class MemoryStats:
    total_gb: float
    used_gb: float
    free_gb: float
    wired_gb: float
    active_gb: float
    inactive_gb: float
    compressed_gb: float

    @property
    def used_percent(self) -> float:
        """Effective used = total - free - inactive (inactive is reclaimable)"""
        effective_used = self.total_gb - self.free_gb - self.inactive_gb
        return (effective_used / self.total_gb) * 100 if self.total_gb > 0 else 0


@dataclass
class MLProcess:
    pid: int
    name: str
    memory_mb: float
    cpu_percent: float
    runtime: str
    command: str


class MemoryWatchdog:
    def __init__(self, dry_run: bool = False):
        self.dry_run = dry_run
        self.last_kill_time = 0
        self.running = True
        self.log_file = LOG_FILE

        # Ensure log directory exists
        self.log_file.parent.mkdir(parents=True, exist_ok=True)

        # Setup signal handlers
        signal.signal(signal.SIGINT, self._handle_signal)
        signal.signal(signal.SIGTERM, self._handle_signal)

    def _handle_signal(self, signum, frame):
        self.log(f"Received signal {signum}, shutting down")
        self.running = False

    def log(self, message: str, level: str = "INFO"):
        """Log to file and stdout"""
        timestamp = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
        line = f"[{timestamp}] [{level}] {message}"
        print(line)

        try:
            with open(self.log_file, "a") as f:
                f.write(line + "\n")
        except Exception:
            pass

    def get_memory_stats(self) -> MemoryStats:
        """Get system memory statistics using vm_stat (macOS)"""
        try:
            # Get total memory
            result = subprocess.run(
                ["sysctl", "-n", "hw.memsize"],
                capture_output=True, text=True
            )
            total_bytes = int(result.stdout.strip())
            total_gb = total_bytes / (1024 ** 3)

            # Get vm_stat output
            result = subprocess.run(["vm_stat"], capture_output=True, text=True)
            vm_stat = result.stdout

            # Parse page size (usually 16384 on Apple Silicon)
            page_size = 16384
            for line in vm_stat.split("\n"):
                if "page size of" in line:
                    page_size = int(line.split()[-2])
                    break

            def parse_pages(key: str) -> int:
                for line in vm_stat.split("\n"):
                    if line.startswith(key):
                        return int(line.split(":")[1].strip().rstrip("."))
                return 0

            def pages_to_gb(pages: int) -> float:
                return (pages * page_size) / (1024 ** 3)

            wired = pages_to_gb(parse_pages("Pages wired down"))
            active = pages_to_gb(parse_pages("Pages active"))
            inactive = pages_to_gb(parse_pages("Pages inactive"))
            free = pages_to_gb(parse_pages("Pages free"))
            compressed = pages_to_gb(parse_pages("Pages occupied by compressor"))

            # Calculate used (approximate)
            used = total_gb - free

            return MemoryStats(
                total_gb=total_gb,
                used_gb=used,
                free_gb=free,
                wired_gb=wired,
                active_gb=active,
                inactive_gb=inactive,
                compressed_gb=compressed
            )

        except Exception as e:
            self.log(f"Failed to get memory stats: {e}", "ERROR")
            return MemoryStats(0, 0, 0, 0, 0, 0, 0)

    def get_ml_processes(self) -> List[MLProcess]:
        """Detect ML processes consuming significant memory"""
        processes = []

        try:
            result = subprocess.run(
                ["ps", "-eo", "pid,rss,pcpu,etime,command"],
                capture_output=True, text=True
            )

            for line in result.stdout.strip().split("\n")[1:]:
                parts = line.split(None, 4)
                if len(parts) < 5:
                    continue

                pid = int(parts[0])
                rss_kb = int(parts[1])
                memory_mb = rss_kb / 1024

                # Only track processes > 500MB
                if memory_mb < 500:
                    continue

                cpu_percent = float(parts[2])
                runtime = parts[3]
                command = parts[4]

                # Check if it's an ML process
                cmd_lower = command.lower()
                is_ml = any(pattern in cmd_lower for pattern in ML_PATTERNS)

                if not is_ml:
                    continue

                # Extract short name
                name = command.split("/")[-1].split()[0]
                if name.endswith(".py"):
                    name = command.split()[-1].split("/")[-1]

                # Skip protected processes
                if any(p in name for p in PROTECTED):
                    continue

                processes.append(MLProcess(
                    pid=pid,
                    name=name,
                    memory_mb=memory_mb,
                    cpu_percent=cpu_percent,
                    runtime=runtime,
                    command=command[:100]
                ))

            # Sort by memory descending
            processes.sort(key=lambda p: p.memory_mb, reverse=True)

        except Exception as e:
            self.log(f"Failed to get process list: {e}", "ERROR")

        return processes

    def kill_process(self, proc: MLProcess) -> bool:
        """Kill a process by PID"""
        if self.dry_run:
            self.log(f"[DRY RUN] Would kill {proc.name} (PID {proc.pid}) using {proc.memory_mb/1024:.1f}GB", "KILL")
            return True

        try:
            # Try SIGTERM first
            os.kill(proc.pid, signal.SIGTERM)
            self.log(f"Sent SIGTERM to {proc.name} (PID {proc.pid}) using {proc.memory_mb/1024:.1f}GB", "KILL")

            # Wait briefly and check if still running
            time.sleep(2)

            try:
                os.kill(proc.pid, 0)  # Check if still alive
                # Still alive, use SIGKILL
                os.kill(proc.pid, signal.SIGKILL)
                self.log(f"Sent SIGKILL to {proc.name} (PID {proc.pid})", "KILL")
            except ProcessLookupError:
                pass  # Process already dead

            return True

        except ProcessLookupError:
            self.log(f"Process {proc.pid} already dead", "WARN")
            return True
        except PermissionError:
            self.log(f"Permission denied killing PID {proc.pid}", "ERROR")
            return False
        except Exception as e:
            self.log(f"Failed to kill PID {proc.pid}: {e}", "ERROR")
            return False

    def check_and_act(self) -> Tuple[str, Optional[MLProcess]]:
        """Check memory and take action if needed. Returns (level, killed_process)"""
        stats = self.get_memory_stats()
        used_pct = stats.used_percent

        # Determine alert level
        if used_pct >= CRITICAL_THRESHOLD:
            level = "CRITICAL"
        elif used_pct >= DANGER_THRESHOLD:
            level = "DANGER"
        elif used_pct >= WARN_THRESHOLD:
            level = "WARN"
        else:
            level = "OK"

        # Get ML processes
        ml_procs = self.get_ml_processes()
        ml_total_gb = sum(p.memory_mb for p in ml_procs) / 1024

        # Log status
        status_msg = (
            f"Memory: {used_pct:.1f}% used | "
            f"Free: {stats.free_gb:.1f}GB | "
            f"ML processes: {len(ml_procs)} ({ml_total_gb:.1f}GB)"
        )

        if level == "OK":
            # Only log occasionally when OK
            pass
        elif level == "WARN":
            self.log(f"[WARNING] {status_msg}", "WARN")
        elif level == "DANGER":
            self.log(f"[DANGER] {status_msg}", "DANGER")
        elif level == "CRITICAL":
            self.log(f"[CRITICAL] {status_msg}", "CRITICAL")

            # Check kill cooldown
            now = time.time()
            if now - self.last_kill_time < KILL_COOLDOWN:
                self.log(f"Kill cooldown active ({KILL_COOLDOWN - (now - self.last_kill_time):.0f}s remaining)", "INFO")
                return level, None

            # Kill largest ML process
            if ml_procs:
                target = ml_procs[0]
                self.log(f"AUTO-KILL: Targeting {target.name} (PID {target.pid}) - {target.memory_mb/1024:.1f}GB", "CRITICAL")

                if self.kill_process(target):
                    self.last_kill_time = now
                    return level, target

        return level, None

    def status(self):
        """Print current status and exit"""
        stats = self.get_memory_stats()
        ml_procs = self.get_ml_processes()

        print("\n" + "=" * 60)
        print("MEMORY WATCHDOG STATUS")
        print("=" * 60)

        print(f"\nSystem Memory:")
        print(f"  Total:      {stats.total_gb:.1f} GB")
        print(f"  Used:       {stats.used_gb:.1f} GB ({stats.used_percent:.1f}%)")
        print(f"  Free:       {stats.free_gb:.1f} GB")
        print(f"  Wired:      {stats.wired_gb:.1f} GB")
        print(f"  Active:     {stats.active_gb:.1f} GB")
        print(f"  Inactive:   {stats.inactive_gb:.1f} GB (reclaimable)")
        print(f"  Compressed: {stats.compressed_gb:.1f} GB")

        print(f"\nThresholds:")
        print(f"  Warning:  {WARN_THRESHOLD}%")
        print(f"  Danger:   {DANGER_THRESHOLD}%")
        print(f"  Critical: {CRITICAL_THRESHOLD}% (auto-kill)")

        level = "OK"
        if stats.used_percent >= CRITICAL_THRESHOLD:
            level = "CRITICAL"
        elif stats.used_percent >= DANGER_THRESHOLD:
            level = "DANGER"
        elif stats.used_percent >= WARN_THRESHOLD:
            level = "WARNING"

        print(f"\n  Current Level: {level}")

        if ml_procs:
            print(f"\nML Processes ({len(ml_procs)}):")
            for p in ml_procs[:10]:
                print(f"  [{p.pid:>6}] {p.name:<30} {p.memory_mb/1024:>6.1f}GB  {p.cpu_percent:>5.1f}%  {p.runtime}")
        else:
            print("\nNo ML processes detected (>500MB)")

        print("\n" + "=" * 60)

    def kill_largest(self):
        """Kill the largest ML process immediately"""
        ml_procs = self.get_ml_processes()

        if not ml_procs:
            print("No ML processes found to kill")
            return

        target = ml_procs[0]
        print(f"Killing largest ML process: {target.name} (PID {target.pid}) - {target.memory_mb/1024:.1f}GB")

        if self.kill_process(target):
            print("Process terminated")
        else:
            print("Failed to terminate process")

    def run(self):
        """Main daemon loop"""
        self.log("Memory Watchdog started", "INFO")
        self.log(f"Thresholds: WARN={WARN_THRESHOLD}% DANGER={DANGER_THRESHOLD}% CRITICAL={CRITICAL_THRESHOLD}%", "INFO")
        self.log(f"Check interval: {CHECK_INTERVAL}s | Kill cooldown: {KILL_COOLDOWN}s", "INFO")
        self.log(f"Log file: {self.log_file}", "INFO")

        check_count = 0

        while self.running:
            try:
                level, killed = self.check_and_act()
                check_count += 1

                # Log periodic status every 60 checks (~5 minutes)
                if check_count % 60 == 0:
                    stats = self.get_memory_stats()
                    self.log(f"Periodic status: {stats.used_percent:.1f}% memory used", "INFO")

                time.sleep(CHECK_INTERVAL)

            except Exception as e:
                self.log(f"Error in main loop: {e}", "ERROR")
                time.sleep(CHECK_INTERVAL)

        self.log("Memory Watchdog stopped", "INFO")


def daemonize():
    """Fork into background daemon"""
    # First fork
    pid = os.fork()
    if pid > 0:
        print(f"Memory Watchdog started in background (PID {pid})")
        print(f"Log file: {LOG_FILE}")
        sys.exit(0)

    # Decouple from parent
    os.chdir("/")
    os.setsid()
    os.umask(0)

    # Second fork
    pid = os.fork()
    if pid > 0:
        sys.exit(0)

    # Redirect std file descriptors
    sys.stdout.flush()
    sys.stderr.flush()

    with open("/dev/null", "r") as devnull:
        os.dup2(devnull.fileno(), sys.stdin.fileno())

    # Keep stdout/stderr for logging initially
    # They'll go to the log file via our logger


def main():
    parser = argparse.ArgumentParser(description="Memory Watchdog - Circuit Breaker for ML Processes")
    parser.add_argument("--daemon", "-d", action="store_true", help="Run in background")
    parser.add_argument("--status", "-s", action="store_true", help="Show current status and exit")
    parser.add_argument("--kill-now", "-k", action="store_true", help="Kill largest ML process immediately")
    parser.add_argument("--dry-run", action="store_true", help="Don't actually kill processes")
    args = parser.parse_args()

    watchdog = MemoryWatchdog(dry_run=args.dry_run)

    if args.status:
        watchdog.status()
    elif args.kill_now:
        watchdog.kill_largest()
    elif args.daemon:
        daemonize()
        watchdog.run()
    else:
        # Run in foreground
        watchdog.run()


if __name__ == "__main__":
    main()
