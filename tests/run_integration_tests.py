#!/usr/bin/env python3
"""
Integration test runner for Socratic Learning System.

This script verifies that all prerequisites are met before running tests,
provides helpful error messages, and offers flexible test execution options.

Usage:
    python tests/run_integration_tests.py [--mlx-url URL] [--verbose] [--skip-slow]

Prerequisites:
    - MLX server running with a loaded model
    - Python 3.8+ with pytest installed
    - Optional: socratic-tuner backend for Tauri tests

Examples:
    # Run all tests
    python tests/run_integration_tests.py

    # Run with custom MLX server URL
    python tests/run_integration_tests.py --mlx-url http://192.168.1.100:8080

    # Skip slow training tests
    python tests/run_integration_tests.py --skip-slow

    # Verbose output
    python tests/run_integration_tests.py -v

    # Run specific test file
    python tests/run_integration_tests.py --file test_mlx_endpoints.py

    # Run specific test
    python tests/run_integration_tests.py --test test_socratic_training_basic
"""

import sys
import os
import argparse
import subprocess
import time
from pathlib import Path


# Color codes for terminal output
class Colors:
    """ANSI color codes for terminal output."""
    HEADER = '\033[95m'
    OKBLUE = '\033[94m'
    OKCYAN = '\033[96m'
    OKGREEN = '\033[92m'
    WARNING = '\033[93m'
    FAIL = '\033[91m'
    ENDC = '\033[0m'
    BOLD = '\033[1m'
    UNDERLINE = '\033[4m'


def print_header(text: str):
    """Print colored header."""
    print(f"\n{Colors.HEADER}{Colors.BOLD}{'='*70}{Colors.ENDC}")
    print(f"{Colors.HEADER}{Colors.BOLD}{text.center(70)}{Colors.ENDC}")
    print(f"{Colors.HEADER}{Colors.BOLD}{'='*70}{Colors.ENDC}\n")


def print_success(text: str):
    """Print success message."""
    print(f"{Colors.OKGREEN}✓ {text}{Colors.ENDC}")


def print_error(text: str):
    """Print error message."""
    print(f"{Colors.FAIL}✗ {text}{Colors.ENDC}")


def print_warning(text: str):
    """Print warning message."""
    print(f"{Colors.WARNING}⚠ {text}{Colors.ENDC}")


def print_info(text: str):
    """Print info message."""
    print(f"{Colors.OKCYAN}ℹ {text}{Colors.ENDC}")


def check_python_version() -> bool:
    """Check if Python version is 3.8 or higher."""
    version = sys.version_info
    if version.major >= 3 and version.minor >= 8:
        print_success(f"Python version: {version.major}.{version.minor}.{version.micro}")
        return True
    else:
        print_error(f"Python 3.8+ required, found {version.major}.{version.minor}.{version.micro}")
        return False


def check_pytest_installed() -> bool:
    """Check if pytest is installed."""
    try:
        import pytest
        print_success(f"pytest installed: {pytest.__version__}")
        return True
    except ImportError:
        print_error("pytest not installed")
        print_info("Install with: pip install pytest pytest-timeout")
        return False


def check_requests_installed() -> bool:
    """Check if requests library is installed."""
    try:
        import requests
        print_success(f"requests installed: {requests.__version__}")
        return True
    except ImportError:
        print_error("requests library not installed")
        print_info("Install with: pip install requests")
        return False


def check_mlx_server(url: str, timeout: int = 5) -> tuple:
    """
    Check if MLX server is running and accessible.

    Args:
        url: MLX server URL
        timeout: Connection timeout in seconds

    Returns:
        Tuple of (is_running, model_name)
    """
    try:
        import requests

        response = requests.get(f"{url}/v1/models", timeout=timeout)

        if response.status_code != 200:
            print_error(f"MLX server returned status {response.status_code}")
            return False, None

        models = response.json()
        if not models.get("data"):
            print_error("MLX server has no models loaded")
            return False, None

        model_name = models["data"][0]["id"]
        print_success(f"MLX server running at {url}")
        print_success(f"Model loaded: {model_name}")

        return True, model_name

    except requests.exceptions.ConnectionError:
        print_error(f"MLX server not accessible at {url}")
        print_info("Start MLX server with:")
        print_info("  python3 ~/mlx-fork/mlx-lm/socratic_server.py --model <model>")
        return False, None

    except requests.exceptions.Timeout:
        print_error(f"MLX server connection timeout at {url}")
        return False, None

    except Exception as e:
        print_error(f"Error checking MLX server: {e}")
        return False, None


def check_test_directory() -> bool:
    """Check if test directory exists."""
    test_dir = Path(__file__).parent / "integration"

    if test_dir.exists():
        test_files = list(test_dir.glob("test_*.py"))
        print_success(f"Test directory found: {test_dir}")
        print_success(f"Test files: {len(test_files)}")
        return True
    else:
        print_error(f"Test directory not found: {test_dir}")
        return False


def run_pytest(args: argparse.Namespace) -> int:
    """
    Run pytest with specified arguments.

    Args:
        args: Parsed command-line arguments

    Returns:
        Exit code from pytest
    """
    # Build pytest command
    pytest_args = ["pytest"]

    # Test path
    if args.file:
        test_path = Path(__file__).parent / "integration" / args.file
        pytest_args.append(str(test_path))
    else:
        pytest_args.append(str(Path(__file__).parent / "integration"))

    # Verbosity
    if args.verbose:
        pytest_args.append("-v")
    else:
        pytest_args.append("-q")

    # Show output
    pytest_args.append("-s")

    # Skip markers
    skip_markers = []
    if args.skip_slow:
        skip_markers.append("not slow")

    if skip_markers:
        pytest_args.extend(["-k", " and ".join(skip_markers)])

    # Specific test
    if args.test:
        pytest_args.extend(["-k", args.test])

    # Timeout
    if args.timeout:
        pytest_args.append(f"--timeout={args.timeout}")

    # Stop on first failure
    if args.stop_on_fail:
        pytest_args.append("-x")

    # Show summary
    pytest_args.append("--tb=short")

    print_info(f"Running: {' '.join(pytest_args)}\n")

    # Set environment variable for MLX URL
    env = os.environ.copy()
    env["MLX_URL"] = args.mlx_url

    # Run pytest
    result = subprocess.run(pytest_args, env=env)
    return result.returncode


def main():
    """Main entry point."""
    parser = argparse.ArgumentParser(
        description="Run integration tests for Socratic Learning System",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  %(prog)s                              # Run all tests
  %(prog)s --skip-slow                  # Skip slow training tests
  %(prog)s --file test_mlx_endpoints.py # Run specific file
  %(prog)s --test test_steering_*       # Run tests matching pattern
  %(prog)s -v --stop-on-fail            # Verbose, stop on first failure
        """
    )

    parser.add_argument(
        "--mlx-url",
        default="http://localhost:8080",
        help="MLX server URL (default: http://localhost:8080)"
    )

    parser.add_argument(
        "-v", "--verbose",
        action="store_true",
        help="Verbose pytest output"
    )

    parser.add_argument(
        "--skip-slow",
        action="store_true",
        help="Skip slow tests (e.g., training tests)"
    )

    parser.add_argument(
        "--file",
        help="Run specific test file (e.g., test_mlx_endpoints.py)"
    )

    parser.add_argument(
        "--test",
        help="Run tests matching pattern (e.g., test_steering_*)"
    )

    parser.add_argument(
        "--timeout",
        type=int,
        default=300,
        help="Test timeout in seconds (default: 300)"
    )

    parser.add_argument(
        "--stop-on-fail",
        action="store_true",
        help="Stop on first test failure"
    )

    parser.add_argument(
        "--no-checks",
        action="store_true",
        help="Skip prerequisite checks (not recommended)"
    )

    args = parser.parse_args()

    # Print header
    print_header("SOCRATIC LEARNING SYSTEM - INTEGRATION TESTS")

    # Run prerequisite checks
    if not args.no_checks:
        print(f"{Colors.BOLD}Checking prerequisites...{Colors.ENDC}\n")

        checks = [
            ("Python version", check_python_version()),
            ("pytest installed", check_pytest_installed()),
            ("requests installed", check_requests_installed()),
            ("Test directory", check_test_directory()),
        ]

        # Check MLX server
        mlx_running, model = check_mlx_server(args.mlx_url)
        checks.append(("MLX server", mlx_running))

        # Print summary
        print()
        passed = sum(1 for _, result in checks if result)
        total = len(checks)

        if passed == total:
            print_success(f"All prerequisite checks passed ({passed}/{total})")
        else:
            print_error(f"Some prerequisite checks failed ({passed}/{total})")
            print_warning("Fix the issues above before running tests")
            return 1

    # Run tests
    print_header("RUNNING TESTS")

    if args.skip_slow:
        print_warning("Skipping slow tests (training, etc.)")

    start_time = time.time()
    exit_code = run_pytest(args)
    elapsed = time.time() - start_time

    # Print summary
    print_header("TEST SUMMARY")

    if exit_code == 0:
        print_success(f"All tests passed in {elapsed:.1f}s")
    else:
        print_error(f"Some tests failed (exit code: {exit_code})")

    return exit_code


if __name__ == "__main__":
    sys.exit(main())
