#!/usr/bin/env python3
"""
Quick verification script for integration test setup.

This script checks that all test files are in place, dependencies are
installed, and the test suite is ready to run.

Usage:
    python tests/verify_setup.py
"""

import sys
from pathlib import Path


def check_file_exists(filepath: str) -> bool:
    """Check if a file exists and print result."""
    path = Path(filepath)
    exists = path.exists()

    symbol = "✓" if exists else "✗"
    status = "exists" if exists else "MISSING"

    print(f"  {symbol} {path.name:40s} {status}")

    return exists


def check_directory_exists(dirpath: str) -> bool:
    """Check if a directory exists and print result."""
    path = Path(dirpath)
    exists = path.exists() and path.is_dir()

    symbol = "✓" if exists else "✗"
    status = "exists" if exists else "MISSING"

    print(f"  {symbol} {path.name + '/' :40s} {status}")

    return exists


def count_tests_in_file(filepath: str) -> int:
    """Count test functions in a Python file."""
    try:
        with open(filepath, 'r') as f:
            content = f.read()
            return content.count('def test_')
    except:
        return 0


def main():
    """Main verification routine."""
    print("\n" + "="*70)
    print("INTEGRATION TEST SUITE - SETUP VERIFICATION")
    print("="*70)

    all_ok = True

    # Check directory structure
    print("\n[1/5] Checking directory structure...")
    dirs = [
        "tests",
        "tests/integration",
    ]

    for d in dirs:
        if not check_directory_exists(d):
            all_ok = False

    # Check test files
    print("\n[2/5] Checking test files...")
    test_files = [
        "tests/__init__.py",
        "tests/integration/__init__.py",
        "tests/integration/conftest.py",
        "tests/integration/generators.py",
        "tests/integration/test_mlx_endpoints.py",
        "tests/integration/test_full_pipeline.py",
    ]

    for f in test_files:
        if not check_file_exists(f):
            all_ok = False

    # Check infrastructure files
    print("\n[3/5] Checking infrastructure files...")
    infra_files = [
        "tests/run_integration_tests.py",
        "tests/requirements.txt",
        "tests/README.md",
        "pytest.ini",
    ]

    for f in infra_files:
        if not check_file_exists(f):
            all_ok = False

    # Count tests
    print("\n[4/5] Counting test functions...")

    test_counts = {
        "test_mlx_endpoints.py": count_tests_in_file("tests/integration/test_mlx_endpoints.py"),
        "test_full_pipeline.py": count_tests_in_file("tests/integration/test_full_pipeline.py"),
    }

    total_tests = sum(test_counts.values())

    for filename, count in test_counts.items():
        print(f"  ✓ {filename:40s} {count} tests")

    print(f"\n  Total test functions: {total_tests}")

    # Check dependencies
    print("\n[5/5] Checking dependencies...")

    try:
        import pytest
        print(f"  ✓ pytest                                  {pytest.__version__}")
    except ImportError:
        print(f"  ✗ pytest                                  NOT INSTALLED")
        all_ok = False

    try:
        import requests
        print(f"  ✓ requests                                {requests.__version__}")
    except ImportError:
        print(f"  ✗ requests                                NOT INSTALLED")
        all_ok = False

    # Print summary
    print("\n" + "="*70)

    if all_ok:
        print("✓ ALL CHECKS PASSED - Test suite is ready")
        print("="*70)
        print("\nQuick start:")
        print("  1. Start MLX server:")
        print("     cd ~/mlx-fork/mlx-lm")
        print("     python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit")
        print("\n  2. Run tests:")
        print("     python tests/run_integration_tests.py")
        print("\n  3. Or skip slow tests:")
        print("     python tests/run_integration_tests.py --skip-slow")
        return 0
    else:
        print("✗ SOME CHECKS FAILED - See details above")
        print("="*70)
        print("\nTo fix:")
        print("  - Install missing dependencies: pip install -r tests/requirements.txt")
        print("  - Check that all files were created correctly")
        return 1


if __name__ == "__main__":
    sys.exit(main())
