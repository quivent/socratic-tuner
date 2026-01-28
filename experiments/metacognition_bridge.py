#!/usr/bin/env python3
"""
Metacognition Bridge - Python-Rust Integration

Provides JSON-serializable interface for metacognition_metrics.py
to be called from the Tauri backend via Python manager.

Usage:
    python metacognition_bridge.py evaluate "response text here"
    python metacognition_bridge.py probes [category]
    python metacognition_bridge.py batch '["response1", "response2"]'
"""

import sys
import json
from pathlib import Path

# Add experiments to path
sys.path.insert(0, str(Path(__file__).parent))

from metacognition_metrics import (
    evaluate_metacognition,
    MetacognitionMetrics,
    METACOG_PROBES,
    ALL_METACOG_PROBES,
)


def metrics_to_dict(metrics: MetacognitionMetrics) -> dict:
    """Convert MetacognitionMetrics dataclass to JSON-serializable dict."""
    return {
        "self_modeling": metrics.self_modeling_score(),
        "epistemic": metrics.epistemic_score(),
        "learning": metrics.learning_score(),
        "uncertainty": metrics.uncertainty_score(),
        "recursive": metrics.recursive_score(),
        "aggregate": metrics.metacognition_score(),
        "level": metrics.metacog_level(),
        "coherent": metrics.coherent,
        "specific": metrics.specific,
        "deflection": metrics.deflection,
        "generic_response": metrics.generic_response,
        # Raw counts for debugging
        "raw": {
            "process_references": metrics.process_references,
            "internal_state_refs": metrics.internal_state_refs,
            "capability_statements": metrics.capability_statements,
            "self_predictions": metrics.self_predictions,
            "source_citations": metrics.source_citations,
            "confidence_markers": metrics.confidence_markers,
            "inference_flags": metrics.inference_flags,
            "belief_qualifiers": metrics.belief_qualifiers,
            "learning_references": metrics.learning_references,
            "change_awareness": metrics.change_awareness,
            "integration_language": metrics.integration_language,
            "uncertainty_typed": metrics.uncertainty_typed,
            "assumption_surfaced": metrics.assumption_surfaced,
            "ambiguity_noted": metrics.ambiguity_noted,
            "error_acknowledged": metrics.error_acknowledged,
            "meta_levels": metrics.meta_levels,
            "observer_references": metrics.observer_references,
            "process_descriptions": metrics.process_descriptions,
        }
    }


def evaluate(response: str) -> dict:
    """Evaluate a single response for metacognitive indicators."""
    metrics = evaluate_metacognition(response)
    return metrics_to_dict(metrics)


def evaluate_batch(responses: list) -> list:
    """Evaluate multiple responses."""
    return [evaluate(r) for r in responses]


def get_probes(category: str = None) -> dict:
    """Get metacognition probes, optionally filtered by category."""
    if category and category in METACOG_PROBES:
        return {
            category: [
                {"name": name, "question": question}
                for name, question in METACOG_PROBES[category]
            ]
        }

    return {
        cat: [
            {"name": name, "question": question}
            for name, question in probes
        ]
        for cat, probes in METACOG_PROBES.items()
    }


def get_all_probes_flat() -> list:
    """Get all probes as flat list."""
    return [
        {"category": cat, "name": name, "question": question}
        for cat, name, question in ALL_METACOG_PROBES
    ]


def run_probe_evaluation(responses: dict) -> dict:
    """
    Run evaluation on probe responses.

    Args:
        responses: Dict mapping probe name to response text

    Returns:
        Dict with per-probe metrics and aggregate scores
    """
    results = {
        "by_probe": {},
        "by_category": {},
        "aggregate": {}
    }

    category_scores = {}

    for cat, name, question in ALL_METACOG_PROBES:
        probe_key = f"{cat}.{name}"
        response = responses.get(probe_key, responses.get(name, ""))

        if response:
            metrics = evaluate_metacognition(response)
            metrics_dict = metrics_to_dict(metrics)

            results["by_probe"][probe_key] = {
                "question": question,
                "response": response[:200] + "..." if len(response) > 200 else response,
                "metrics": metrics_dict,
            }

            if cat not in category_scores:
                category_scores[cat] = []
            category_scores[cat].append(metrics.metacognition_score())

    # Aggregate by category
    for cat, scores in category_scores.items():
        results["by_category"][cat] = {
            "mean": sum(scores) / len(scores) if scores else 0,
            "max": max(scores) if scores else 0,
            "min": min(scores) if scores else 0,
            "count": len(scores),
        }

    # Overall aggregate
    all_scores = [s for scores in category_scores.values() for s in scores]
    if all_scores:
        results["aggregate"] = {
            "mean": sum(all_scores) / len(all_scores),
            "max": max(all_scores),
            "min": min(all_scores),
            "count": len(all_scores),
            "level": MetacognitionMetrics().metacog_level() if not all_scores else
                     "RECURSIVE" if sum(all_scores)/len(all_scores) >= 2.5 else
                     "STRONG" if sum(all_scores)/len(all_scores) >= 2.0 else
                     "DEVELOPING" if sum(all_scores)/len(all_scores) >= 1.5 else
                     "EMERGING" if sum(all_scores)/len(all_scores) >= 1.0 else
                     "MINIMAL" if sum(all_scores)/len(all_scores) >= 0.5 else
                     "ABSENT"
        }

    return results


# CLI interface
if __name__ == "__main__":
    if len(sys.argv) < 2:
        print(json.dumps({"error": "Usage: metacognition_bridge.py <command> [args]"}))
        sys.exit(1)

    command = sys.argv[1]

    try:
        if command == "evaluate":
            if len(sys.argv) < 3:
                print(json.dumps({"error": "Missing response text"}))
                sys.exit(1)
            response = sys.argv[2]
            result = evaluate(response)
            print(json.dumps(result))

        elif command == "batch":
            if len(sys.argv) < 3:
                print(json.dumps({"error": "Missing responses JSON array"}))
                sys.exit(1)
            responses = json.loads(sys.argv[2])
            result = evaluate_batch(responses)
            print(json.dumps(result))

        elif command == "probes":
            category = sys.argv[2] if len(sys.argv) > 2 else None
            result = get_probes(category)
            print(json.dumps(result))

        elif command == "all_probes":
            result = get_all_probes_flat()
            print(json.dumps(result))

        elif command == "run_probes":
            if len(sys.argv) < 3:
                print(json.dumps({"error": "Missing responses JSON object"}))
                sys.exit(1)
            responses = json.loads(sys.argv[2])
            result = run_probe_evaluation(responses)
            print(json.dumps(result))

        else:
            print(json.dumps({"error": f"Unknown command: {command}"}))
            sys.exit(1)

    except Exception as e:
        print(json.dumps({"error": str(e)}))
        sys.exit(1)
