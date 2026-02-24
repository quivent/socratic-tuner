#!/usr/bin/env python3
"""Interactive Socratic tuning session.

You ask questions, Llama 70B answers, signals are captured across
all 80 transformer layers, and accumulated turns drive LoRA fine-tuning.

Usage:
    python3 scripts/socratic_session.py [--port 8741] [--threshold 0.6]
"""

import argparse
import json
import os
import readline  # noqa: F401 — enables arrow-key editing in input()
import sys
import time
import uuid
from collections import defaultdict
from datetime import datetime

import requests

# ── defaults ──────────────────────────────────────────────────────────
DEFAULT_PORT = 8741
DEFAULT_THRESHOLD = 0.6
SERVER_HOST = "127.0.0.1"
NUM_LAYERS = 80

# ── V8 zone mapping (80-layer models) ────────────────────────────────
# (name, start, end, ansi_color, full_name_in_server_response)
ZONES = [
    ("GLU",  0,  10, "32", "glutamate"),       # green
    ("GABA", 10, 20, "34", "gaba"),             # blue
    ("ACh",  20, 50, "33", "acetylcholine"),    # yellow
    ("NE",   50, 70, "35", "norepinephrine"),   # magenta
    ("DA",   70, 80, "31", "dopamine"),         # red
]

ZONE_LOOKUP = {}  # layer_idx -> (short_name, color)
for name, start, end, color, _ in ZONES:
    for i in range(start, end):
        ZONE_LOOKUP[i] = (name, color)

# ── colors ────────────────────────────────────────────────────────────
BOLD = "\033[1m"
DIM = "\033[2m"
GREEN = "\033[32m"
YELLOW = "\033[33m"
RED = "\033[31m"
CYAN = "\033[36m"
MAGENTA = "\033[35m"
RESET = "\033[0m"


def bar(value, width=10):
    filled = int(round(max(0, min(1, value)) * width))
    return "\u2588" * filled + "\u2591" * (width - filled)


def sparkline(values, width=40):
    """Render a sparkline using block characters."""
    if not values:
        return ""
    blocks = " \u2581\u2582\u2583\u2584\u2585\u2586\u2587\u2588"
    mn, mx = min(values), max(values)
    span = mx - mn if mx > mn else 1.0
    # bin into `width` buckets if needed
    if len(values) > width:
        bucket = len(values) / width
        binned = []
        for i in range(width):
            s = int(i * bucket)
            e = int((i + 1) * bucket)
            binned.append(sum(values[s:e]) / max(1, e - s))
        values = binned
    out = []
    for v in values:
        idx = int((v - mn) / span * (len(blocks) - 1))
        out.append(blocks[idx])
    return "".join(out)


def colored_sparkline(layer_means):
    """Sparkline with zone-colored segments."""
    if not layer_means:
        return ""
    blocks = " \u2581\u2582\u2583\u2584\u2585\u2586\u2587\u2588"
    mn = min(layer_means)
    mx = max(layer_means)
    span = mx - mn if mx > mn else 1.0
    out = []
    prev_color = None
    for i, v in enumerate(layer_means):
        _, color = ZONE_LOOKUP.get(i, ("?", "0"))
        idx = int((v - mn) / span * (len(blocks) - 1))
        if color != prev_color:
            if prev_color is not None:
                out.append(RESET)
            out.append(f"\033[{color}m")
            prev_color = color
        out.append(blocks[idx])
    out.append(RESET)
    return "".join(out)


def quality_label(da):
    if da >= 0.6:
        return f"{GREEN}HIGH{RESET}"
    elif da >= 0.3:
        return f"{YELLOW}MEDIUM{RESET}"
    else:
        return f"{RED}LOW{RESET}"


def aggregate_head_signals(tokens_data):
    """Aggregate head_signals across all tokens → per-layer mean/max.

    Returns dict: layer_idx -> {mean, max, zone, head_count}
    """
    # accumulate across all tokens
    layer_accum = defaultdict(list)  # layer_idx -> list of mean_activation values
    layer_max = defaultdict(float)
    layer_zone = {}

    for tok in tokens_data:
        enh = tok.get("enhanced", {})
        for hs in enh.get("head_signals", []):
            li = hs.get("layer_idx", -1)
            if li < 0:
                continue
            layer_accum[li].append(hs.get("mean_activation", 0.0))
            layer_max[li] = max(layer_max[li], hs.get("max_activation", 0.0))
            if li not in layer_zone:
                layer_zone[li] = hs.get("zone", "?")

    result = {}
    for li, vals in layer_accum.items():
        result[li] = {
            "mean": sum(vals) / len(vals),
            "max": layer_max[li],
            "zone": layer_zone.get(li, "?"),
            "head_count": len(vals),
        }
    return result


def format_layer_report(layer_stats, prev_layer_stats=None):
    """Render all 80 layers with zone coloring, values, and deltas."""
    lines = []
    lines.append(
        f"  {'Layer':>5}  {'Zone':>4}  "
        f"{'Mean':>9}  {'Max':>9}  "
        f"{'Delta':>8}  Bar"
    )
    lines.append(f"  {'─'*5}  {'─'*4}  {'─'*9}  {'─'*9}  {'─'*8}  {'─'*14}")

    # find global max for bar scaling
    all_means = [layer_stats.get(i, {}).get("mean", 0) for i in range(NUM_LAYERS)]
    global_max = max(all_means) if all_means else 1.0
    if global_max < 1e-10:
        global_max = 1.0

    for i in range(NUM_LAYERS):
        ls = layer_stats.get(i, {})
        mean_v = ls.get("mean", 0.0)
        max_v = ls.get("max", 0.0)

        # delta from previous turn
        delta_str = ""
        if prev_layer_stats is not None:
            prev = prev_layer_stats.get(i, {})
            prev_mean = prev.get("mean", 0.0)
            if prev_mean > 1e-8:
                pct = (mean_v - prev_mean) / prev_mean * 100
                if abs(pct) > 0.5:
                    sign = "+" if pct > 0 else ""
                    delta_str = f"{sign}{pct:.1f}%"

        short, color = ZONE_LOOKUP.get(i, ("?", "0"))
        bar_val = mean_v / global_max
        minibar = bar(bar_val, 14)

        lines.append(
            f"  \033[{color}m{i:>5}\033[0m  \033[{color}m{short:>4}\033[0m"
            f"  {mean_v:>9.6f}  {max_v:>9.6f}"
            f"  {delta_str:>8}  \033[{color}m{minibar}\033[0m"
        )

    # zone summary
    lines.append("")
    for name, start, end, color, _ in ZONES:
        zone_means = [layer_stats.get(i, {}).get("mean", 0.0) for i in range(start, end)]
        zone_maxes = [layer_stats.get(i, {}).get("max", 0.0) for i in range(start, end)]
        z_mean = sum(zone_means) / len(zone_means) if zone_means else 0
        z_max = max(zone_maxes) if zone_maxes else 0
        spark = sparkline(zone_means, 20)
        lines.append(
            f"  \033[{color}m{name:>4}\033[0m [{start:>2}-{end:>2}]  "
            f"mean={z_mean:.6f}  max={z_max:.6f}  {spark}"
        )

    return "\n".join(lines)


class SocraticSession:
    def __init__(self, port, threshold):
        self.base_url = f"http://{SERVER_HOST}:{port}"
        self.threshold = threshold
        self.session_id = f"socratic-{uuid.uuid4().hex[:12]}"
        self.turns = []
        self.model_name = None
        self.trained = False
        self.messages = []

    # ── HTTP helpers ──────────────────────────────────────────────────
    def _post(self, path, body=None, timeout=120):
        r = requests.post(f"{self.base_url}{path}", json=body or {}, timeout=timeout)
        r.raise_for_status()
        return r.json()

    def _get(self, path, timeout=10):
        r = requests.get(f"{self.base_url}{path}", timeout=timeout)
        r.raise_for_status()
        return r.json()

    # ── lifecycle ─────────────────────────────────────────────────────
    def connect(self):
        try:
            health = self._get("/health")
        except requests.ConnectionError:
            print(f"{RED}Cannot connect to Socratic server at {self.base_url}{RESET}")
            print("Start it first, then retry.")
            sys.exit(1)

        self.model_name = health.get("model", "unknown")
        draft = health.get("draft_model")
        spec = health.get("speculative_enabled", False)
        adapter = health.get("adapter_path")

        print(f"\n{BOLD}Socratic Tuning Session{RESET}")
        print(f"  Model    : {CYAN}{self.model_name}{RESET}")
        if draft and spec:
            print(f"  Draft    : {DIM}{draft}{RESET} (speculative decoding)")
        if adapter:
            print(f"  Adapter  : {DIM}{adapter}{RESET}")
        print(f"  Session  : {DIM}{self.session_id}{RESET}")
        print(f"  Threshold: DA > {self.threshold}")
        print(f"  Layers   : {NUM_LAYERS} (V8 zones: GLU/GABA/ACh/NE/DA)")
        print(f"\n{DIM}Type a Socratic question, or /help for commands.{RESET}\n")

    def ask(self, question):
        self.messages.append({"role": "user", "content": question})

        body = {
            "messages": self.messages,
            "max_tokens": 2048,
            "temperature": 0.7,
            "return_kv_cache": True,
            "session_id": self.session_id,
        }

        t0 = time.time()
        try:
            resp = self._post("/v1/chat/completions", body, timeout=300)
        except requests.Timeout:
            print(f"{RED}Request timed out (300s). The model may be overloaded.{RESET}")
            self.messages.pop()
            return
        except requests.HTTPError as e:
            print(f"{RED}Server error: {e}{RESET}")
            self.messages.pop()
            return
        elapsed = time.time() - t0

        choice = resp["choices"][0]
        text = choice["message"]["content"]
        self.messages.append({"role": "assistant", "content": text})

        # extract signals from internals.tokens[].enhanced
        internals = resp.get("internals", {})
        tokens_data = internals.get("tokens", [])

        # zone summary from enhanced.zone_signals (full zone names)
        zone_summary = {}
        if tokens_data:
            # average zone_signals across all tokens
            zone_accum = defaultdict(list)
            for tok in tokens_data:
                zs = tok.get("enhanced", {}).get("zone_signals", {})
                for zname, zval in zs.items():
                    zone_accum[zname].append(zval)
            for zname, vals in zone_accum.items():
                zone_summary[zname] = sum(vals) / len(vals)

        # also accept top-level zone_summary as fallback
        if not zone_summary:
            zone_summary = internals.get("zone_summary", {})

        # aggregate per-layer stats (80 layers x 256 heads → per-layer mean/max)
        layer_stats = aggregate_head_signals(tokens_data)

        # DA aggregate (client-side, matches Rust formula)
        quality = zone_summary.get("dopamine", zone_summary.get("da", 0.0))
        novelty = self._compute_novelty(tokens_data)
        coherence = zone_summary.get("acetylcholine", zone_summary.get("ach", 0.0))
        da = max(0.0, min(1.0, 0.5 * quality + 0.25 * novelty + 0.25 * coherence))

        # per-turn token metrics
        avg_entropy = 0.0
        avg_confidence = 0.0
        if tokens_data:
            avg_entropy = sum(t.get("entropy", 0) for t in tokens_data) / len(tokens_data)
            avg_confidence = sum(t.get("confidence", 0) for t in tokens_data) / len(tokens_data)

        # speed
        spec_info = resp.get("speculative", {})
        tps = spec_info.get("tokens_per_second", 0)
        if not tps:
            usage = resp.get("usage", {})
            comp_tokens = usage.get("completion_tokens", 0)
            tps = comp_tokens / elapsed if elapsed > 0 else 0

        signals = {
            "zone_summary": zone_summary,
            "quality": quality,
            "novelty": novelty,
            "coherence": coherence,
            "entropy": avg_entropy,
            "confidence": avg_confidence,
        }

        turn = {
            "turn_idx": len(self.turns),
            "prompt": question,
            "response": text,
            "signals": signals,
            "layer_stats": layer_stats,
            "da": da,
            "timestamp": datetime.now().isoformat(),
            "elapsed": round(elapsed, 2),
            "tokens_per_second": round(tps, 1),
        }
        self.turns.append(turn)

        # ── display response + compact signal line ────────────────
        print(f"\n{BOLD}Llama:{RESET} {text}\n")
        print(
            f"  DA: {da:.2f} {bar(da)}  |  "
            f"Entropy: {avg_entropy:.2f}  |  "
            f"Confidence: {avg_confidence:.2f}  |  "
            f"Quality: {quality_label(da)}  |  "
            f"{DIM}{tps:.0f} tok/s  {elapsed:.1f}s{RESET}"
        )

        # colored sparkline across all 80 layers
        layer_means = [layer_stats.get(i, {}).get("mean", 0.0) for i in range(NUM_LAYERS)]
        if any(v > 0 for v in layer_means):
            print(f"  Layers: {colored_sparkline(layer_means)}")
        print()

    def _compute_novelty(self, tokens_data):
        if not tokens_data or len(tokens_data) < 2:
            return 0.0
        entropies = [t.get("entropy", 0) for t in tokens_data]
        mean_e = sum(entropies) / len(entropies)
        variance = sum((e - mean_e) ** 2 for e in entropies) / len(entropies)
        if mean_e < 1e-8:
            return 0.0
        cv = variance**0.5 / mean_e
        return max(0.0, min(1.0, cv))

    # ── commands ──────────────────────────────────────────────────────
    def cmd_layers(self, args=""):
        """Show all 80 layers for a turn (default: latest). Deltas vs previous turn."""
        if not self.turns:
            print(f"{DIM}No turns yet.{RESET}")
            return

        parts = args.strip().split()
        if parts and parts[0].isdigit():
            idx = int(parts[0])
            if idx >= len(self.turns):
                print(f"{RED}Turn {idx} doesn't exist (have {len(self.turns)}).{RESET}")
                return
        else:
            idx = len(self.turns) - 1

        turn = self.turns[idx]
        prev_stats = self.turns[idx - 1].get("layer_stats") if idx > 0 else None

        print(f"\n{BOLD}Layer Report — Turn {idx}{RESET}")
        print(f"  Q: {DIM}{turn['prompt'][:80]}{RESET}")
        print(f"  DA: {turn['da']:.3f}  |  Quality: {quality_label(turn['da'])}\n")

        ls = turn.get("layer_stats", {})
        if not ls:
            print(f"  {DIM}No per-layer data for this turn.{RESET}")
            return

        print(format_layer_report(ls, prev_stats))
        print()

    def cmd_signals(self):
        if not self.turns:
            print(f"{DIM}No turns yet.{RESET}")
            return
        print(f"\n{BOLD}Signal History ({len(self.turns)} turns){RESET}")
        print(f"  {'#':>3}  {'DA':>5}  {'Qual':>5}  {'Nov':>5}  {'Coh':>5}  {'Ent':>5}  {'Conf':>5}  "
              f"Layers 0{' '*33}79")
        print(f"  {'─'*3}  {'─'*5}  {'─'*5}  {'─'*5}  {'─'*5}  {'─'*5}  {'─'*5}  {'─'*40}")
        for t in self.turns:
            s = t["signals"]
            layer_means = [t.get("layer_stats", {}).get(i, {}).get("mean", 0.0) for i in range(NUM_LAYERS)]
            if any(v > 0 for v in layer_means):
                spark = colored_sparkline(layer_means)
            else:
                spark = f"{DIM}(no layer data){RESET}"
            print(
                f"  {t['turn_idx']:>3}  {t['da']:>5.2f}  {s['quality']:>5.3f}  "
                f"{s['novelty']:>5.3f}  {s['coherence']:>5.3f}  {s['entropy']:>5.2f}  "
                f"{s['confidence']:>5.2f}  {spark}"
            )
        avg_da = sum(t["da"] for t in self.turns) / len(self.turns)
        high = sum(1 for t in self.turns if t["da"] >= self.threshold)
        print(f"\n  Avg DA: {avg_da:.3f}  |  High-quality: {high}/{len(self.turns)}")
        print()

    def cmd_status(self):
        n = len(self.turns)
        if n == 0:
            print(f"{DIM}No turns yet.{RESET}")
            return
        avg_da = sum(t["da"] for t in self.turns) / n
        high = sum(1 for t in self.turns if t["da"] >= self.threshold)
        avg_tps = sum(t.get("tokens_per_second", 0) for t in self.turns) / n
        total_time = sum(t.get("elapsed", 0) for t in self.turns)

        trend = ""
        if n >= 4:
            half = n // 2
            first_half = sum(t["da"] for t in self.turns[:half]) / half
            second_half = sum(t["da"] for t in self.turns[half:]) / (n - half)
            delta = second_half - first_half
            if delta > 0.05:
                trend = f"{GREEN}trending up (+{delta:.3f}){RESET}"
            elif delta < -0.05:
                trend = f"{RED}trending down ({delta:.3f}){RESET}"
            else:
                trend = f"{DIM}stable ({delta:+.3f}){RESET}"

        # zone evolution across turns
        zone_trends = []
        if n >= 2:
            for name, start, end, color, full_name in ZONES:
                first_vals = []
                last_vals = []
                for t in self.turns[:max(1, n // 2)]:
                    ls = t.get("layer_stats", {})
                    first_vals.extend(ls.get(i, {}).get("mean", 0.0) for i in range(start, end))
                for t in self.turns[n // 2:]:
                    ls = t.get("layer_stats", {})
                    last_vals.extend(ls.get(i, {}).get("mean", 0.0) for i in range(start, end))
                fm = sum(first_vals) / max(1, len(first_vals))
                lm = sum(last_vals) / max(1, len(last_vals))
                if fm > 1e-8:
                    pct = (lm - fm) / fm * 100
                    zone_trends.append((name, color, pct))

        print(f"\n{BOLD}Session Status{RESET}")
        print(f"  Session ID : {self.session_id}")
        print(f"  Turns      : {n}")
        print(f"  Avg DA     : {avg_da:.3f}  {bar(avg_da)}")
        print(f"  High-qual  : {high}/{n} (threshold: {self.threshold})")
        if trend:
            print(f"  DA trend   : {trend}")
        print(f"  Avg speed  : {avg_tps:.1f} tok/s")
        print(f"  Total time : {total_time:.1f}s")
        print(f"  Trained    : {'yes' if self.trained else 'no'}")
        if zone_trends:
            print(f"\n  {BOLD}Zone Evolution (1st half \u2192 2nd half){RESET}")
            for name, color, pct in zone_trends:
                sign = "+" if pct > 0 else ""
                print(f"    \033[{color}m{name:>4}\033[0m: {sign}{pct:.1f}%")
        print()

    def cmd_train(self):
        high_turns = [t for t in self.turns if t["da"] >= self.threshold]
        if not high_turns:
            print(f"{YELLOW}No turns above DA threshold ({self.threshold}).{RESET}")
            if self.turns:
                print(f"  Best DA so far: {max(t['da'] for t in self.turns):.3f}")
            return

        print(f"\n{BOLD}Training LoRA adapter from {len(high_turns)} high-quality turns...{RESET}")

        train_turns = []
        for t in high_turns:
            s = t["signals"]
            zs = s.get("zone_summary", {})
            train_turns.append({
                "prompt": t["prompt"],
                "response": t["response"],
                "signals": {
                    "dopamine_peak": s["quality"],
                    "gaba_mean": zs.get("gaba", zs.get("GABA", 0.0)),
                    "ne_mean": zs.get("norepinephrine", zs.get("ne", 0.0)),
                    "ach_peak": s["coherence"],
                    "glutamate_mean": zs.get("glutamate", zs.get("glu", 0.0)),
                    "serotonin_score": zs.get("serotonin", zs.get("5ht", 0.0)),
                    "consolidation_weight": t["da"],
                },
            })

        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        output_path = f"adapters/socratic_{timestamp}"

        body = {
            "turns": train_turns,
            "output_path": output_path,
            "config": {
                "learning_rate": 1e-4,
                "iterations": 100,
                "batch_size": 4,
                "lora_rank": 16,
                "lora_alpha": 32.0,
                "lora_dropout": 0.0,
                "lora_layers": 16,
                "max_seq_length": 2048,
                "weight_decay": 0.9,
            },
        }

        try:
            result = self._post("/v1/train/socratic", body, timeout=600)
        except requests.Timeout:
            print(f"{RED}Training timed out (10 min).{RESET}")
            return
        except requests.HTTPError as e:
            print(f"{RED}Training failed: {e}{RESET}")
            return

        if not result.get("success"):
            print(f"{RED}Training failed: {result.get('error', 'unknown')}{RESET}")
            return

        before_ppl = result.get("before_perplexity", 0)
        after_ppl = result.get("after_perplexity", 0)
        improvement = result.get("improvement", 0)
        adapter_path = result.get("adapter_path", output_path)
        train_time = result.get("training_time_seconds", 0)

        print(f"\n  {GREEN}Training complete!{RESET}")
        print(f"  Adapter      : {adapter_path}")
        print(f"  Turns used   : {result.get('turns_used', len(high_turns))}")
        print(f"  Perplexity   : {before_ppl:.2f} -> {after_ppl:.2f} ({improvement*100:.1f}% improvement)")
        print(f"  Final loss   : {result.get('final_train_loss', 0):.4f}")
        print(f"  Training time: {train_time:.1f}s")
        self.trained = True

        try:
            answer = input(f"\n  Load this adapter now? [Y/n] ").strip().lower()
        except EOFError:
            return
        if answer in ("", "y", "yes"):
            self._load_adapter(adapter_path)

    def cmd_steer(self):
        high_turns = [t for t in self.turns if t["da"] >= self.threshold]
        if not high_turns:
            print(f"{YELLOW}No turns above DA threshold ({self.threshold}).{RESET}")
            return

        print(f"{BOLD}Extracting steering vector from {len(high_turns)} turns...{RESET}")

        steer_turns = []
        for t in high_turns:
            s = t["signals"]
            steer_turns.append({
                "response": t["response"],
                "signals": {
                    "dopamine_peak": s["quality"],
                    "ach_peak": s["coherence"],
                    "consolidation_weight": t["da"],
                },
            })

        body = {"turns": steer_turns, "quality_threshold": self.threshold}

        try:
            result = self._post("/v1/steering/extract", body, timeout=120)
        except (requests.HTTPError, requests.Timeout) as e:
            print(f"{RED}Steering extraction failed: {e}{RESET}")
            return

        vector_path = result.get("vector_path", "unknown")
        print(f"\n  {GREEN}Steering vector extracted!{RESET}")
        print(f"  Path       : {vector_path}")
        print(f"  Source turns: {result.get('source_turns', len(high_turns))}")
        print(f"  Layers     : {result.get('num_layers', 0)}")

        try:
            answer = input(f"\n  Apply steering vector? [Y/n] ").strip().lower()
        except EOFError:
            return
        if answer in ("", "y", "yes"):
            try:
                scale_str = input(f"  Scale (0.3=subtle, 1.0=standard, 3.0=aggressive) [1.0]: ").strip()
                scale = float(scale_str) if scale_str else 1.0
            except (ValueError, EOFError):
                scale = 1.0
            try:
                r = self._post("/v1/steering/apply", {"vector_path": vector_path, "scale": scale})
                if r.get("active"):
                    print(f"  {GREEN}Steering active at scale {scale}{RESET}")
                else:
                    print(f"  {RED}Steering not active{RESET}")
            except (requests.HTTPError, requests.Timeout) as e:
                print(f"{RED}Failed to apply steering: {e}{RESET}")

    def cmd_load(self):
        try:
            path = input(f"  Adapter path: ").strip()
        except EOFError:
            return
        if not path:
            print(f"{DIM}Cancelled.{RESET}")
            return
        self._load_adapter(path)

    def _load_adapter(self, path):
        try:
            result = self._post("/v1/adapters/load", {"adapter_path": path})
            if result.get("status") == "loaded":
                info = result.get("adapter", {})
                print(f"  {GREEN}Adapter loaded{RESET}: rank={info.get('rank', '?')}, "
                      f"layers={info.get('num_layers', '?')}")
            else:
                print(f"  {RED}Load failed: {result.get('status')}{RESET}")
        except (requests.HTTPError, requests.Timeout) as e:
            print(f"  {RED}Load failed: {e}{RESET}")

    def cmd_save(self):
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        filename = f"sessions/socratic_{timestamp}.json"
        os.makedirs("sessions", exist_ok=True)

        # convert layer_stats keys (int) to strings for JSON
        turns_out = []
        for t in self.turns:
            tc = dict(t)
            tc["layer_stats"] = {str(k): v for k, v in t.get("layer_stats", {}).items()}
            turns_out.append(tc)

        transcript = {
            "session_id": self.session_id,
            "model": self.model_name,
            "threshold": self.threshold,
            "num_layers": NUM_LAYERS,
            "zones": {n: {"start": s, "end": e} for n, s, e, _, _ in ZONES},
            "created": datetime.now().isoformat(),
            "turns": turns_out,
            "summary": {
                "total_turns": len(self.turns),
                "avg_da": sum(t["da"] for t in self.turns) / len(self.turns) if self.turns else 0,
                "high_quality_turns": sum(1 for t in self.turns if t["da"] >= self.threshold),
                "trained": self.trained,
            },
        }

        with open(filename, "w") as f:
            json.dump(transcript, f, indent=2)
        print(f"  {GREEN}Saved{RESET}: {filename} ({len(self.turns)} turns)")

    def cmd_help(self):
        print(f"\n{BOLD}Commands{RESET}")
        print(f"  {CYAN}/layers [N]{RESET} — All 80 layers for turn N (default: latest)")
        print(f"  {CYAN}/signals{RESET}   — Signal history with layer sparklines")
        print(f"  {CYAN}/train{RESET}     — LoRA fine-tune from high-DA turns")
        print(f"  {CYAN}/steer{RESET}     — Extract + apply steering vector")
        print(f"  {CYAN}/load{RESET}      — Load a saved adapter")
        print(f"  {CYAN}/status{RESET}    — Session stats, DA trend, zone evolution")
        print(f"  {CYAN}/save{RESET}      — Save transcript to JSON")
        print(f"  {CYAN}/quit{RESET}      — Exit session")
        print(f"  {CYAN}/help{RESET}      — This message")
        print(f"\n  Anything else is sent as a Socratic question to Llama.\n")

    # ── main loop ─────────────────────────────────────────────────────
    def run(self):
        self.connect()

        while True:
            try:
                line = input(f"{MAGENTA}You:{RESET} ").strip()
            except (EOFError, KeyboardInterrupt):
                print()
                break

            if not line:
                continue

            if line.lower() in ("/quit", "/exit", "/q"):
                untrained = sum(1 for t in self.turns if t["da"] >= self.threshold)
                if untrained > 0 and not self.trained:
                    print(f"\n  {YELLOW}{untrained} high-quality turns haven't been trained.{RESET}")
                    try:
                        answer = input("  Train before quitting? [y/N] ").strip().lower()
                    except EOFError:
                        break
                    if answer in ("y", "yes"):
                        self.cmd_train()
                    try:
                        save = input("  Save transcript? [y/N] ").strip().lower()
                    except EOFError:
                        break
                    if save in ("y", "yes"):
                        self.cmd_save()
                print(f"\n{DIM}Session ended. {len(self.turns)} turns recorded.{RESET}")
                break

            # parse command + trailing args
            if line.startswith("/"):
                parts = line.split(None, 1)
                cmd = parts[0].lower()
                cmd_args = parts[1] if len(parts) > 1 else ""

                dispatch = {
                    "/layers": lambda: self.cmd_layers(cmd_args),
                    "/signals": self.cmd_signals,
                    "/train": self.cmd_train,
                    "/steer": self.cmd_steer,
                    "/load": self.cmd_load,
                    "/status": self.cmd_status,
                    "/save": self.cmd_save,
                    "/help": self.cmd_help,
                }
                if cmd in dispatch:
                    dispatch[cmd]()
                else:
                    print(f"{DIM}Unknown command. Type /help for options.{RESET}")
            else:
                self.ask(line)


def main():
    parser = argparse.ArgumentParser(description="Interactive Socratic tuning session")
    parser.add_argument("--port", type=int, default=DEFAULT_PORT,
                        help=f"Server port (default: {DEFAULT_PORT})")
    parser.add_argument("--threshold", type=float, default=DEFAULT_THRESHOLD,
                        help=f"DA quality threshold (default: {DEFAULT_THRESHOLD})")
    args = parser.parse_args()

    session = SocraticSession(port=args.port, threshold=args.threshold)
    session.run()


if __name__ == "__main__":
    main()
