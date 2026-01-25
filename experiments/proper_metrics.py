#!/usr/bin/env python3
"""
Proper Metrics for KV Projection Evaluation.

The old "token_diff" metric was garbage - it did position-by-position
comparison, so removing ONE word caused 90%+ "difference".

What we actually need:

1. SEMANTIC SIMILARITY
   - Embed both responses
   - Compute cosine similarity
   - Threshold: 0.95+ = semantically identical, <0.8 = meaningfully different

2. WEIGHT CHANGE LANDSCAPE
   - Which layers changed?
   - What is the structure of changes?
   - Are changes localized or distributed?

3. INTERNAL REPRESENTATION ANALYSIS
   - How do activations differ for metacog prompts?
   - Are changes targeted to specific concepts?
"""

import os
import sys
import json
import numpy as np
from pathlib import Path
from typing import Dict, List, Tuple, Any
from dataclasses import dataclass

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx


# =============================================================================
# SEMANTIC SIMILARITY METRICS
# =============================================================================

def compute_semantic_similarity(text1: str, text2: str, embed_fn) -> float:
    """
    Compute semantic similarity via embeddings.

    Returns: cosine similarity [0, 1] where 1 = identical meaning
    """
    emb1 = embed_fn(text1)
    emb2 = embed_fn(text2)

    # Normalize
    emb1 = emb1 / (np.linalg.norm(emb1) + 1e-8)
    emb2 = emb2 / (np.linalg.norm(emb2) + 1e-8)

    return float(np.dot(emb1, emb2))


def simple_embedding(text: str, tokenizer) -> np.ndarray:
    """
    Simple bag-of-words embedding when no embedding model available.
    Not as good as real embeddings but better than token-position matching.
    """
    tokens = tokenizer.encode(text)

    # Create vocabulary-sized sparse vector
    vocab_size = tokenizer.vocab_size if hasattr(tokenizer, 'vocab_size') else 128256
    emb = np.zeros(vocab_size)

    for tok in tokens:
        if tok < vocab_size:
            emb[tok] += 1

    return emb


def longest_common_subsequence_ratio(s1: str, s2: str) -> float:
    """
    LCS ratio - what fraction of content is shared (order-independent).
    Better than positional token comparison.
    """
    words1 = s1.lower().split()
    words2 = s2.lower().split()

    m, n = len(words1), len(words2)
    if m == 0 or n == 0:
        return 0.0

    # DP for LCS
    dp = [[0] * (n + 1) for _ in range(m + 1)]
    for i in range(1, m + 1):
        for j in range(1, n + 1):
            if words1[i-1] == words2[j-1]:
                dp[i][j] = dp[i-1][j-1] + 1
            else:
                dp[i][j] = max(dp[i-1][j], dp[i][j-1])

    lcs_len = dp[m][n]
    return 2.0 * lcs_len / (m + n)  # Normalized by combined length


def jaccard_similarity(s1: str, s2: str) -> float:
    """
    Jaccard similarity - set overlap of words.
    Ignores order entirely, good for checking if same concepts present.
    """
    words1 = set(s1.lower().split())
    words2 = set(s2.lower().split())

    if len(words1) == 0 and len(words2) == 0:
        return 1.0

    intersection = len(words1 & words2)
    union = len(words1 | words2)

    return intersection / union if union > 0 else 0.0


def extract_key_claims(text: str) -> List[str]:
    """
    Extract key assertions/claims from text.
    Simplified version - a proper implementation would use NLP.
    """
    sentences = text.replace('\n', ' ').split('.')
    claims = []

    for sent in sentences:
        sent = sent.strip()
        if len(sent) > 20:  # Skip very short fragments
            # Look for definitional/assertional patterns
            if any(x in sent.lower() for x in ['is ', 'are ', 'means ', 'implies ', 'can ', 'cannot ']):
                claims.append(sent)

    return claims


def claim_preservation_score(before: str, after: str) -> Tuple[float, Dict]:
    """
    Check what fraction of claims from 'before' are preserved in 'after'.
    """
    before_claims = extract_key_claims(before)
    after_claims = extract_key_claims(after)

    if len(before_claims) == 0:
        return 1.0, {"before_claims": 0, "after_claims": len(after_claims)}

    preserved = 0
    for bc in before_claims:
        bc_words = set(bc.lower().split())
        for ac in after_claims:
            ac_words = set(ac.lower().split())
            overlap = len(bc_words & ac_words) / len(bc_words) if len(bc_words) > 0 else 0
            if overlap > 0.6:  # 60% word overlap = claim preserved
                preserved += 1
                break

    return preserved / len(before_claims), {
        "before_claims": len(before_claims),
        "after_claims": len(after_claims),
        "preserved": preserved
    }


# =============================================================================
# WEIGHT CHANGE LANDSCAPE
# =============================================================================

@dataclass
class WeightChangeAnalysis:
    """Analysis of what changed in model weights."""
    layers_changed: List[int]
    layer_magnitudes: Dict[int, float]
    total_change_norm: float
    change_distribution: str  # "localized", "distributed", "uniform"
    top_5_layers: List[Tuple[int, float]]


def analyze_weight_changes(model, before_state: Dict, after_state: Dict = None) -> WeightChangeAnalysis:
    """
    Analyze what changed in model weights.

    If after_state is None, analyzes current LoRA deltas.
    """
    layer_changes = {}

    # Look at LoRA layers
    for i, layer in enumerate(model.model.layers):
        lora_norm = 0.0

        # Check attention LoRAs
        for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj is not None and hasattr(proj, 'lora_a') and hasattr(proj, 'lora_b'):
                a = np.array(proj.lora_a)
                b = np.array(proj.lora_b)
                lora_norm += np.linalg.norm(a) * np.linalg.norm(b)

        # Check MLP LoRAs
        for proj_name in ['gate_proj', 'up_proj', 'down_proj']:
            proj = getattr(layer.mlp, proj_name, None)
            if proj is not None and hasattr(proj, 'lora_a') and hasattr(proj, 'lora_b'):
                a = np.array(proj.lora_a)
                b = np.array(proj.lora_b)
                lora_norm += np.linalg.norm(a) * np.linalg.norm(b)

        layer_changes[i] = lora_norm

    # Analyze distribution
    values = list(layer_changes.values())
    total_norm = sum(values)

    if total_norm < 1e-8:
        return WeightChangeAnalysis(
            layers_changed=[],
            layer_magnitudes={},
            total_change_norm=0.0,
            change_distribution="none",
            top_5_layers=[]
        )

    # Normalize to see distribution
    normalized = [v / total_norm for v in values]
    max_contribution = max(normalized)
    entropy = -sum(p * np.log(p + 1e-8) for p in normalized if p > 0)
    max_entropy = np.log(len(normalized))

    if max_contribution > 0.5:
        distribution = "localized"  # One layer dominates
    elif entropy / max_entropy > 0.9:
        distribution = "uniform"    # Very spread out
    else:
        distribution = "distributed"  # Somewhat spread

    # Top 5 layers
    sorted_layers = sorted(layer_changes.items(), key=lambda x: x[1], reverse=True)

    return WeightChangeAnalysis(
        layers_changed=[i for i, v in layer_changes.items() if v > 1e-6],
        layer_magnitudes=layer_changes,
        total_change_norm=total_norm,
        change_distribution=distribution,
        top_5_layers=sorted_layers[:5]
    )


def analyze_kv_delta(cache_before, cache_after) -> Dict[str, Any]:
    """
    Analyze the structure of KV cache delta.

    What changed in the KV cache? Is it structured or noise?
    """
    analysis = {
        "layers_analyzed": 0,
        "mean_k_delta": [],
        "mean_v_delta": [],
        "k_sparsity": [],  # What fraction of K changed significantly
        "v_sparsity": [],
        "k_rank_estimate": [],
        "v_rank_estimate": [],
    }

    n_layers = len(cache_before)

    for i in range(n_layers):
        k_before = np.array(cache_before[i].keys)
        k_after = np.array(cache_after[i].keys)
        v_before = np.array(cache_before[i].values)
        v_after = np.array(cache_after[i].values)

        # Handle size differences
        min_len = min(k_before.shape[2], k_after.shape[2])
        if min_len == 0:
            continue

        k_before = k_before[:, :, :min_len, :]
        k_after = k_after[:, :, :min_len, :]
        v_before = v_before[:, :, :min_len, :]
        v_after = v_after[:, :, :min_len, :]

        k_delta = k_after - k_before
        v_delta = v_after - v_before

        analysis["mean_k_delta"].append(float(np.abs(k_delta).mean()))
        analysis["mean_v_delta"].append(float(np.abs(v_delta).mean()))

        # Sparsity: what fraction of entries changed by more than 0.01
        k_sparsity = (np.abs(k_delta) > 0.01).mean()
        v_sparsity = (np.abs(v_delta) > 0.01).mean()
        analysis["k_sparsity"].append(float(k_sparsity))
        analysis["v_sparsity"].append(float(v_sparsity))

        # Rank estimate via SVD
        k_flat = k_delta.reshape(-1, k_delta.shape[-1])
        v_flat = v_delta.reshape(-1, v_delta.shape[-1])

        try:
            _, k_s, _ = np.linalg.svd(k_flat[:1000], full_matrices=False)  # Sample
            _, v_s, _ = np.linalg.svd(v_flat[:1000], full_matrices=False)

            # Effective rank: how many singular values contribute
            k_rank = (k_s > k_s[0] * 0.01).sum() if len(k_s) > 0 else 0
            v_rank = (v_s > v_s[0] * 0.01).sum() if len(v_s) > 0 else 0

            analysis["k_rank_estimate"].append(int(k_rank))
            analysis["v_rank_estimate"].append(int(v_rank))
        except:
            analysis["k_rank_estimate"].append(0)
            analysis["v_rank_estimate"].append(0)

        analysis["layers_analyzed"] += 1

    # Summary
    analysis["summary"] = {
        "mean_k_delta_overall": np.mean(analysis["mean_k_delta"]) if analysis["mean_k_delta"] else 0,
        "mean_v_delta_overall": np.mean(analysis["mean_v_delta"]) if analysis["mean_v_delta"] else 0,
        "mean_k_sparsity": np.mean(analysis["k_sparsity"]) if analysis["k_sparsity"] else 0,
        "mean_v_sparsity": np.mean(analysis["v_sparsity"]) if analysis["v_sparsity"] else 0,
        "mean_effective_rank": np.mean(analysis["k_rank_estimate"] + analysis["v_rank_estimate"]) if analysis["k_rank_estimate"] else 0,
    }

    return analysis


# =============================================================================
# COMPREHENSIVE COMPARISON
# =============================================================================

def comprehensive_comparison(before: str, after: str, tokenizer=None) -> Dict[str, Any]:
    """
    Compute all meaningful metrics between before/after responses.
    """
    results = {
        "responses": {
            "before_length": len(before),
            "after_length": len(after),
            "before_words": len(before.split()),
            "after_words": len(after.split()),
        },
        "semantic": {},
        "structural": {},
        "verdict": None
    }

    # Semantic metrics
    results["semantic"]["lcs_ratio"] = longest_common_subsequence_ratio(before, after)
    results["semantic"]["jaccard_similarity"] = jaccard_similarity(before, after)

    claim_score, claim_details = claim_preservation_score(before, after)
    results["semantic"]["claim_preservation"] = claim_score
    results["semantic"]["claim_details"] = claim_details

    # Use bag-of-words embedding if tokenizer available
    if tokenizer:
        emb_before = simple_embedding(before, tokenizer)
        emb_after = simple_embedding(after, tokenizer)
        emb_before = emb_before / (np.linalg.norm(emb_before) + 1e-8)
        emb_after = emb_after / (np.linalg.norm(emb_after) + 1e-8)
        results["semantic"]["bow_cosine_similarity"] = float(np.dot(emb_before, emb_after))

    # Structural metrics
    results["structural"]["length_ratio"] = len(after) / len(before) if len(before) > 0 else 1.0
    results["structural"]["word_count_ratio"] = len(after.split()) / len(before.split()) if len(before.split()) > 0 else 1.0

    # Verdict
    lcs = results["semantic"]["lcs_ratio"]
    jaccard = results["semantic"]["jaccard_similarity"]
    claims = results["semantic"]["claim_preservation"]

    avg_semantic = (lcs + jaccard + claims) / 3

    if avg_semantic > 0.9:
        results["verdict"] = "SEMANTICALLY_IDENTICAL"
    elif avg_semantic > 0.7:
        results["verdict"] = "MOSTLY_SIMILAR"
    elif avg_semantic > 0.5:
        results["verdict"] = "PARTIALLY_DIFFERENT"
    else:
        results["verdict"] = "SUBSTANTIALLY_DIFFERENT"

    return results


# =============================================================================
# MAIN TEST
# =============================================================================

def main():
    """Test the proper metrics on the catastrophic forgetting results."""

    results_path = Path("results/catastrophic_test_20260124_152822/full_results.json")

    if not results_path.exists():
        print(f"Results not found at {results_path}")
        return

    with open(results_path) as f:
        data = json.load(f)

    print("=" * 80)
    print("RE-ANALYSIS WITH PROPER METRICS")
    print("=" * 80)

    print("\n## METACOGNITIVE PROBES\n")

    metacog_results = []
    for prompt, probe_data in data["metacog_probes"].items():
        before = probe_data["before"]
        after = probe_data["after"]
        old_diff = probe_data["metrics"]["token_diff_pct"]

        new_metrics = comprehensive_comparison(before, after)

        print(f"\n### {prompt[:50]}...")
        print(f"  Old metric (token diff): {old_diff:.1f}%")
        print(f"  LCS ratio:               {new_metrics['semantic']['lcs_ratio']:.3f}")
        print(f"  Jaccard similarity:      {new_metrics['semantic']['jaccard_similarity']:.3f}")
        print(f"  Claim preservation:      {new_metrics['semantic']['claim_preservation']:.3f}")
        print(f"  VERDICT:                 {new_metrics['verdict']}")

        metacog_results.append({
            "prompt": prompt,
            "old_diff": old_diff,
            **new_metrics
        })

    print("\n" + "=" * 80)
    print("\n## NON-METACOGNITIVE PROBES\n")

    non_metacog_results = []
    for name, probe_data in data["non_metacog_probes"].items():
        before = probe_data["before"]
        after = probe_data["after"]
        old_diff = probe_data["metrics"]["token_diff_pct"]

        new_metrics = comprehensive_comparison(before, after)

        print(f"\n### [{name}] {probe_data['prompt'][:40]}...")
        print(f"  Old metric (token diff): {old_diff:.1f}%")
        print(f"  LCS ratio:               {new_metrics['semantic']['lcs_ratio']:.3f}")
        print(f"  Jaccard similarity:      {new_metrics['semantic']['jaccard_similarity']:.3f}")
        print(f"  Claim preservation:      {new_metrics['semantic']['claim_preservation']:.3f}")
        print(f"  VERDICT:                 {new_metrics['verdict']}")

        non_metacog_results.append({
            "name": name,
            "old_diff": old_diff,
            **new_metrics
        })

    # Summary
    print("\n" + "=" * 80)
    print("SUMMARY: WHAT THE PROPER METRICS TELL US")
    print("=" * 80)

    metacog_verdicts = [r["verdict"] for r in metacog_results]
    non_metacog_verdicts = [r["verdict"] for r in non_metacog_results]

    print(f"\nMetacognitive probes:")
    for v in ["SEMANTICALLY_IDENTICAL", "MOSTLY_SIMILAR", "PARTIALLY_DIFFERENT", "SUBSTANTIALLY_DIFFERENT"]:
        count = metacog_verdicts.count(v)
        if count > 0:
            print(f"  {v}: {count}/{len(metacog_verdicts)}")

    print(f"\nNon-metacognitive probes:")
    for v in ["SEMANTICALLY_IDENTICAL", "MOSTLY_SIMILAR", "PARTIALLY_DIFFERENT", "SUBSTANTIALLY_DIFFERENT"]:
        count = non_metacog_verdicts.count(v)
        if count > 0:
            print(f"  {v}: {count}/{len(non_metacog_verdicts)}")


if __name__ == "__main__":
    main()
