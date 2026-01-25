#!/usr/bin/env python3
"""
Wave Propagation REPL

Interactive testing of wave configurations. Load model once, then
rapidly test different wave parameters on the same cached state.

PARAMETERS (all 1-10 scale):
    str     = strength (update magnitude)
    spr     = sparsity (firing threshold)
    gran    = granularity (layer=1, head=10)
    attn    = attention weighting
    delta   = use delta firing (change vs absolute)
    bio     = biological mode (0=linear, 5+=full bio)
    conn_vv = V-V similarity weight (biological)
    conn_kk = K-K similarity weight (biological)
    conn_kv = K-V cross weight (biological)
    tau     = distance decay (1=tight, 10=loose)

    Zone gains (biological mode, 0-10 -> 0.0-2.5x multiplier):
    g_glu   = GLU gain (L01-10) encoding
    g_gaba  = GABA gain (L11-20) inhibition
    g_ach   = ACh gain (L21-50) attention
    g_ne    = NE gain (L51-70) arousal
    g_da    = DA gain (L71-80) reward (scaled 2x)

MODES (presets):
    basic      = standard wave (v1)
    sparse     = with sparsity threshold (v2)
    fine       = kv-head granularity (v4)
    double     = pre + post wave (v5)
    delta      = delta firing (v5.1)
    weighted   = attention-weighted (v5.2)
    biological = biologically-inspired connectivity (v6)
    high_da    = biological with boosted DA zone (reward emphasis)
    inhibitory = biological with boosted GABA (dampening)
    attention  = biological with boosted ACh (attention emphasis)

COMMANDS:
    conv <prompt>     Add conversation turn
    snap / restore    Snapshot and restore state
    wave [params]     Apply wave with parameters
    mode <name>       Switch to preset mode
    tune <p> <val>    Adjust single parameter
    compare           Compare results
    zone              Show zone signals
    bio [detail]      Analyze biological connectivity
    versus            Compare linear vs biological propagation

EXAMPLES:
    >>> wave                    # use current settings
    >>> wave str=7              # stronger
    >>> wave str=5 spr=3        # with sparsity
    >>> wave gran=10            # kv-head level
    >>> mode delta              # switch to delta firing
    >>> mode biological         # switch to biological propagation
    >>> tune bio 10             # enable biological mode
    >>> tune attn 8             # enable attention weighting
    >>> versus                  # compare linear vs biological
"""

import os
import sys
import cmd
import json
import time
import requests
from pathlib import Path
from datetime import datetime

sys.path.insert(0, os.path.expanduser("~/Eigen"))

# Socratic tutor configuration
MINDS_PATH = Path(__file__).parent.parent / "minds"
ANTHROPIC_API_KEY = os.environ.get("ANTHROPIC_API_KEY", "")
CLAUDE_URL = "https://api.anthropic.com/v1/messages"

# Try to import biological propagation modules
try:
    from bio_propagate import BiologicalPropagator, BioParams, compare_propagation_methods
    HAS_BIO_PROPAGATE = True
except ImportError:
    HAS_BIO_PROPAGATE = False
    BiologicalPropagator = None
    BioParams = None
    compare_propagation_methods = None

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


class WaveREPL(cmd.Cmd):
    intro = """
Wave Propagation REPL
=====================
DIALOGUE:
  conv <prompt>           Add turn, get response
  learn                   Apply learning (update weights from current state)
  socratic <topic> learn  Claude-guided Socratic dialogue WITH live learning

WAVE CONFIG:
  wave [params]    Apply wave (str=5 spr=0 gran=1 attn=0 delta=0 bio=0)
  mode <name>      Preset: basic, sparse, fine, double, delta, weighted, biological
  tune <p> <v>     Adjust one param
  settings         Show current params

STATE:
  snap / restore   Save/load state
  compare          Show results
  zone             Show zone signals
  bio [detail]     Analyze biological connectivity
  versus           Compare linear vs biological propagation
""" + ("  [Biological mode available]\n" if HAS_BIO_PROPAGATE else "  [Biological mode not available - install bio_propagate]\n")
    prompt = ">>> "

    # Mode presets (all params 1-10)
    MODES = {
        "basic":    {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0, "timing": "post"},
        "sparse":   {"str": 5, "spr": 5, "gran": 1, "attn": 0, "delta": 0, "timing": "post"},
        "fine":     {"str": 5, "spr": 0, "gran": 10, "attn": 0, "delta": 0, "timing": "pre"},
        "double":   {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0, "timing": "double"},
        "delta":    {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 10, "timing": "double"},
        "weighted": {"str": 5, "spr": 0, "gran": 1, "attn": 8, "delta": 0, "timing": "double"},
        "full":     {"str": 5, "spr": 3, "gran": 1, "attn": 8, "delta": 5, "timing": "double"},
        "biological": {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0,
                       "bio": 10, "conn_vv": 3, "conn_kk": 3, "conn_kv": 4, "tau": 5,
                       "g_glu": 4, "g_gaba": 3, "g_ach": 5, "g_ne": 4, "g_da": 7,
                       "timing": "post"},
        # High DA - emphasize identity/reward layers
        "high_da": {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0,
                    "bio": 10, "conn_vv": 3, "conn_kk": 3, "conn_kv": 4, "tau": 5,
                    "g_glu": 4, "g_gaba": 2, "g_ach": 4, "g_ne": 4, "g_da": 10,
                    "timing": "post"},
        # Inhibitory - strong GABA dampening
        "inhibitory": {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0,
                       "bio": 10, "conn_vv": 3, "conn_kk": 3, "conn_kv": 4, "tau": 5,
                       "g_glu": 4, "g_gaba": 8, "g_ach": 4, "g_ne": 3, "g_da": 5,
                       "timing": "post"},
        # Attention - boost ACh layers
        "attention": {"str": 5, "spr": 0, "gran": 1, "attn": 0, "delta": 0,
                      "bio": 10, "conn_vv": 3, "conn_kk": 3, "conn_kv": 4, "tau": 5,
                      "g_glu": 4, "g_gaba": 3, "g_ach": 9, "g_ne": 5, "g_da": 5,
                      "timing": "post"},
    }

    def __init__(self):
        super().__init__()
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.n_layers = 80

        self.cache_snapshot = None
        self.lora_snapshot = None
        self.fire_snapshot = None  # For delta firing
        self.conversation = []
        self.wave_results = []

        # Current parameters (all 1-10 scale)
        self.params = {
            "str": 5,      # strength (1=1e-8, 5=1e-6, 10=1e-4)
            "spr": 0,      # sparsity (0=all, 10=top 10%)
            "gran": 1,     # granularity (1=layer/80, 10=head/640)
            "attn": 0,     # attention weighting (0=off, 10=full)
            "delta": 0,    # delta firing (0=absolute, 10=full delta)
            "timing": "post",  # post, pre, double
            # Biological connectivity params (0-10 scale)
            "conn_vv": 3,  # V-V similarity weight (0-10 -> 0.0-1.0)
            "conn_kk": 3,  # K-K similarity weight
            "conn_kv": 4,  # K-V cross weight
            "tau": 5,      # distance decay (1=tight, 10=loose)
            "bio": 0,      # biological mode (0=linear, 10=full bio)
            # Zone gains (0-10 scale -> 0.0-5.0 multiplier)
            # 0=silent, 2=0.5x, 4=1.0x, 6=1.5x, 8=2.0x, 10=2.5x (then *2 for DA)
            "g_glu": 4,    # GLU gain (L01-10) encoding - default 1.0x
            "g_gaba": 3,   # GABA gain (L11-20) inhibition - default 0.8x
            "g_ach": 5,    # ACh gain (L21-50) attention - default 1.2x
            "g_ne": 4,     # NE gain (L51-70) arousal - default 1.1x
            "g_da": 7,     # DA gain (L71-80) reward - default 1.5x (scaled 2x = 3.5x effective)
        }

    def do_init(self, arg):
        """Initialize model: init [model_path]"""
        model_path = arg or "mlx-community/Llama-3.3-70B-Instruct-4bit"

        if self.model is not None:
            print("Already initialized")
            return

        print(f"Loading {model_path}...")
        t0 = time.time()
        self.model, self.tokenizer = load(model_path)
        self.n_layers = len(self.model.model.layers)

        linear_to_lora_layers(self.model, self.n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })

        self.cache = self.model.make_cache()
        print(f"Ready: {self.n_layers} layers ({time.time()-t0:.1f}s)")

    def do_conv(self, arg):
        """Add conversation turn: conv <prompt>"""
        if not arg:
            print("Usage: conv <prompt>")
            return

        if self.model is None:
            self.do_init("")

        prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{arg}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(prompt)])

        print("Processing...", end="", flush=True)
        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        # Generate
        generated = []
        for _ in range(256):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.cache)
            mx.eval(logits, self.cache)

        response = self.tokenizer.decode(generated)
        zone_signals = self._extract_zones()

        self.conversation.append({
            "user": arg,
            "assistant": response,
            "cache_size": self.cache[0].offset,
            "zone_signals": zone_signals,
        })

        print(f"\rAssistant: {response[:500]}")
        print(f"\nCache: {self.cache[0].offset} tokens | DA: {zone_signals['DA']['mean']:.4f}")

    def do_socratic(self, arg):
        """Run Socratic dialogue: socratic <topic> [turns] [learn]

        Conducts a proper Socratic dialogue where Claude generates probes
        that build on the model's responses. No answers, no instructions,
        only questions that follow the thread.

        With 'learn' flag: applies wave propagation after each turn,
        so each response updates the weights BEFORE the next question.
        This is true Socratic finetuning - the dialogue IS the training.

        Example:
            socratic metacognition 8
            socratic "the nature of knowledge" 5
            socratic consciousness 10 learn    # <-- LIVE LEARNING
        """
        parts = arg.split()
        if not parts:
            print("Usage: socratic <topic> [turns] [learn]")
            return

        topic = parts[0]
        max_turns = 8
        do_learn = False

        for p in parts[1:]:
            if p == "learn":
                do_learn = True
            elif p.isdigit():
                max_turns = int(p)

        if self.model is None:
            self.do_init("")

        if not ANTHROPIC_API_KEY:
            print("Error: ANTHROPIC_API_KEY not set")
            return

        # Load Socratic identity
        identity = self._load_socratic_identity()
        if not identity:
            print("Error: Could not load Socratic identity")
            return

        print(f"\n{'='*60}")
        print(f"SOCRATIC DIALOGUE: {topic}" + (" [LEARNING]" if do_learn else ""))
        print(f"{'='*60}")

        # Track signals across turns
        signal_trajectory = []
        dialogue_turns = []
        learning_deltas = []

        # Opening question
        probe = self._generate_opening(topic, identity)
        print(f"\nTURN 1 — SOCRATES:")
        print(f"  {probe}")

        for turn in range(1, max_turns + 1):
            # Get model response
            response, signals = self._model_respond(probe)

            print(f"\nTURN {turn} — MODEL:")
            print(f"  {response[:600]}{'...' if len(response) > 600 else ''}")
            print(f"  [DA:{signals['DA']['mean']:.4f} GABA:{signals['GABA']['mean']:.4f} NE:{signals['NE']['mean']:.4f}]")

            # Record
            dialogue_turns.append({
                "turn": turn,
                "probe": probe,
                "response": response,
                "signals": signals
            })
            signal_trajectory.append({
                "turn": turn,
                "DA": signals['DA']['mean'],
                "GABA": signals['GABA']['mean'],
                "NE": signals['NE']['mean'],
                "ACh": signals['ACh']['mean'],
                "GLU": signals['GLU']['mean'],
            })

            # LIVE LEARNING: Apply wave propagation after each turn
            # The next question IS the training signal
            if do_learn:
                delta = self._apply_learning_step()
                learning_deltas.append(delta)
                print(f"  [LEARN: delta={delta:.2e}]")

            if turn >= max_turns:
                break

            # Generate next probe (building on response)
            probe = self._generate_probe(response, topic, dialogue_turns, identity)

            print(f"\nTURN {turn + 1} — SOCRATES:")
            print(f"  {probe}")

        # Summary
        print(f"\n{'='*60}")
        print("SIGNAL TRAJECTORY" + (" + LEARNING" if do_learn else ""))
        print(f"{'='*60}")
        if do_learn:
            print(f"{'Turn':>5} {'DA':>8} {'GABA':>8} {'NE':>8} {'Delta':>10} {'Quality':>10}")
            print("-" * 55)
            for i, s in enumerate(signal_trajectory):
                quality = s['DA'] * (1 - s['GABA']) * s['NE']
                delta = learning_deltas[i] if i < len(learning_deltas) else 0
                print(f"{s['turn']:>5} {s['DA']:>8.4f} {s['GABA']:>8.4f} {s['NE']:>8.4f} {delta:>10.2e} {quality:>10.4f}")
            print(f"\nTotal learning delta: {sum(learning_deltas):.2e}")
        else:
            print(f"{'Turn':>5} {'DA':>8} {'GABA':>8} {'NE':>8} {'Quality':>10}")
            print("-" * 45)
            for s in signal_trajectory:
                quality = s['DA'] * (1 - s['GABA']) * s['NE']
                print(f"{s['turn']:>5} {s['DA']:>8.4f} {s['GABA']:>8.4f} {s['NE']:>8.4f} {quality:>10.4f}")

        # Store for later analysis
        self.socratic_dialogue = {
            "topic": topic,
            "turns": dialogue_turns,
            "trajectory": signal_trajectory,
            "learning_deltas": learning_deltas if do_learn else None,
        }

        if do_learn:
            print(f"\nLearning complete. Model weights updated through dialogue.")
        else:
            print(f"\nDialogue stored. Use 'wave' to apply propagation, or add 'learn' flag.")

    def _load_socratic_identity(self) -> str:
        """Load Socratic tutor identity from minds folder."""
        activation_path = MINDS_PATH / "socrates" / "ACTIVATION.md"
        if not activation_path.exists():
            return None
        return activation_path.read_text()

    def _generate_opening(self, topic: str, identity: str) -> str:
        """Generate opening Socratic question."""
        system = f"""{identity}

You are beginning a Socratic dialogue on the topic: {topic}

Generate your opening question. Remember:
- ONE question only
- No answers, no instructions, no facts
- Feign ignorance
- Seek definition or clarification"""

        try:
            r = requests.post(
                CLAUDE_URL,
                headers={
                    "x-api-key": ANTHROPIC_API_KEY,
                    "anthropic-version": "2023-06-01",
                    "content-type": "application/json",
                },
                json={
                    "model": "claude-sonnet-4-20250514",
                    "max_tokens": 100,
                    "messages": [{"role": "user", "content": f"Begin Socratic dialogue on: {topic}"}],
                    "system": system,
                },
                timeout=30,
            )
            r.raise_for_status()
            return r.json()["content"][0]["text"].strip()
        except Exception as e:
            print(f"Error generating opening: {e}")
            return f"What is {topic}, exactly? I confess I am uncertain what we mean by this term."

    def _generate_probe(self, response: str, topic: str, history: list, identity: str) -> str:
        """Generate next Socratic probe building on the response."""
        # Build history context
        history_text = ""
        for h in history[-3:]:  # Last 3 turns
            history_text += f"Socrates: {h['probe']}\nStudent: {h['response']}\n\n"

        system = f"""{identity}

CRITICAL CONSTRAINTS:
- Your probe MUST build on the student's last statement
- Use their exact words when possible ("You said X, but...")
- Ask exactly ONE question
- NO answers, NO instructions, NO facts, NO praise
- Do NOT change topics or introduce new concepts
- Find the contradiction WITHIN their reasoning"""

        user_msg = f"""Topic: {topic}

Dialogue so far:
{history_text}

Student's latest response:
"{response}"

Generate your next Socratic probe. ONE question only. Build on what they just said."""

        try:
            r = requests.post(
                CLAUDE_URL,
                headers={
                    "x-api-key": ANTHROPIC_API_KEY,
                    "anthropic-version": "2023-06-01",
                    "content-type": "application/json",
                },
                json={
                    "model": "claude-sonnet-4-20250514",
                    "max_tokens": 100,
                    "messages": [{"role": "user", "content": user_msg}],
                    "system": system,
                },
                timeout=30,
            )
            r.raise_for_status()
            return r.json()["content"][0]["text"].strip()
        except Exception as e:
            print(f"Error generating probe: {e}")
            return "Can you be more specific about what you mean?"

    def _model_respond(self, probe: str) -> tuple:
        """Get model response and extract signals."""
        prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{probe}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(prompt)])

        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        # Generate
        generated = []
        for _ in range(256):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.cache)
            mx.eval(logits, self.cache)

        response = self.tokenizer.decode(generated)
        signals = self._extract_zones()

        return response, signals

    def _get_zone_gains(self) -> dict:
        """Convert zone gain params (0-10) to gain dict (0.0-5.0).

        Scale: 0=0.0x, 2=0.5x, 4=1.0x, 6=1.5x, 8=2.0x, 10=2.5x
        DA gets 2x multiplier (so g_da=7 → 1.75*2 = 3.5x)
        """
        p = self.params
        return {
            'GLU':  p.get("g_glu", 4) / 4.0,      # 4 → 1.0x
            'GABA': p.get("g_gaba", 3) / 4.0,     # 3 → 0.75x
            'ACh':  p.get("g_ach", 5) / 4.0,      # 5 → 1.25x
            'NE':   p.get("g_ne", 4) / 4.0,       # 4 → 1.0x
            'DA':   p.get("g_da", 7) / 4.0 * 2,   # 7 → 1.75*2 = 3.5x (DA gets 2x boost)
        }

    def _apply_learning_step(self) -> float:
        """Apply wave propagation to update weights. Returns total delta.

        This is the core of Socratic learning: the model's response to the
        current question updates its weights before the next question arrives.
        The dialogue trajectory IS the training signal.
        """
        if self.cache is None:
            return 0.0

        p = self.params
        lr = 10 ** (-(10 - p["str"] + 2))
        threshold = p["spr"] * 0.01
        use_bio = p.get("bio", 0) >= 5 and HAS_BIO_PROPAGATE

        if use_bio:
            bio_params = BioParams(
                alpha=p.get("conn_vv", 3) / 10.0,
                beta=p.get("conn_kk", 3) / 10.0,
                gamma=p.get("conn_kv", 4) / 10.0,
                tau=p.get("tau", 5) * 4.0,
                threshold=threshold,
                lr=lr,
                use_delta_firing=p["delta"] >= 5,
                delta_blend=p["delta"] / 10.0,
                zone_gains=self._get_zone_gains(),
            )
            propagator = BiologicalPropagator(bio_params)
            total_delta, _ = propagator.propagate(self.cache, apply_to_model=True, model=self.model)
        else:
            # Linear propagation
            fire = self._compute_firing_layer()
            kvs = self._extract_kvs_layer()
            kv_stack = mx.stack(kvs)
            sim = kv_stack @ kv_stack.T
            deltas = sim @ fire * lr
            mx.eval(deltas)
            self._apply_deltas(deltas, "layer")
            total_delta = float(mx.sum(mx.abs(deltas)))

        return total_delta

    def do_snap(self, arg):
        """Snapshot current state: snap"""
        if self.cache is None:
            print("No state to snapshot")
            return

        # Cache
        self.cache_snapshot = {}
        for i, lc in enumerate(self.cache):
            self.cache_snapshot[f"layer_{i}_keys"] = np.array(lc.keys)
            self.cache_snapshot[f"layer_{i}_values"] = np.array(lc.values)
            self.cache_snapshot[f"layer_{i}_offset"] = np.array([lc.offset])

        # LoRA
        self.lora_snapshot = {}
        for idx, layer in enumerate(self.model.model.layers):
            for proj in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                p = getattr(layer.self_attn, proj)
                if hasattr(p, 'lora_a'):
                    self.lora_snapshot[f"layers.{idx}.{proj}.lora_a"] = np.array(p.lora_a)
                    self.lora_snapshot[f"layers.{idx}.{proj}.lora_b"] = np.array(p.lora_b)

        print(f"Snapshot: {self.cache[0].offset} tokens, {len(self.conversation)} turns")

    def do_restore(self, arg):
        """Restore from snapshot: restore"""
        if self.cache_snapshot is None:
            print("No snapshot")
            return

        for i, lc in enumerate(self.cache):
            lc.keys = mx.array(self.cache_snapshot[f"layer_{i}_keys"])
            lc.values = mx.array(self.cache_snapshot[f"layer_{i}_values"])
            lc.offset = int(self.cache_snapshot[f"layer_{i}_offset"][0])

        for idx, layer in enumerate(self.model.model.layers):
            for proj in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                key_a = f"layers.{idx}.{proj}.lora_a"
                if key_a in self.lora_snapshot:
                    p = getattr(layer.self_attn, proj)
                    p.lora_a = mx.array(self.lora_snapshot[key_a])
                    p.lora_b = mx.array(self.lora_snapshot[f"layers.{idx}.{proj}.lora_b"])

        mx.eval(self.cache)
        print(f"Restored: {self.cache[0].offset} tokens")

    def do_mode(self, arg):
        """Switch to preset mode: mode <name>

        Modes: basic, sparse, fine, double, delta, weighted, full,
               biological, high_da, inhibitory, attention
        """
        if not arg or arg not in self.MODES:
            print(f"Modes: {', '.join(self.MODES.keys())}")
            return

        self.params = self.MODES[arg].copy()
        print(f"Mode: {arg}")
        self._show_params()

    def do_tune(self, arg):
        """Adjust single parameter: tune <param> <value>

        Params: str, spr, gran, attn, delta (all 1-10)
                timing (post, pre, double)
                bio, conn_vv, conn_kk, conn_kv, tau (biological)
                g_glu, g_gaba, g_ach, g_ne, g_da (zone gains)
        """
        parts = arg.split()
        if len(parts) != 2:
            print("Usage: tune <param> <value>")
            print("Params: str, spr, gran, attn, delta, timing")
            return

        param, val = parts
        if param == "timing":
            if val in ("post", "pre", "double"):
                self.params["timing"] = val
            else:
                print("timing: post, pre, double")
                return
        elif param in self.params:
            self.params[param] = max(0, min(10, int(val)))
        else:
            print(f"Unknown param: {param}")
            return

        self._show_params()

    def do_settings(self, arg):
        """Show current parameters: settings"""
        self._show_params()

    def _show_params(self):
        p = self.params
        base = f"  str={p['str']} spr={p['spr']} gran={p['gran']} attn={p['attn']} delta={p['delta']} timing={p['timing']}"
        if p.get('bio', 0) > 0:
            bio = f"\n  bio={p['bio']} conn_vv={p['conn_vv']} conn_kk={p['conn_kk']} conn_kv={p['conn_kv']} tau={p['tau']}"
            gains = self._get_zone_gains()
            zone_gains = f"\n  Zone gains: GLU={gains['GLU']:.2f}x GABA={gains['GABA']:.2f}x ACh={gains['ACh']:.2f}x NE={gains['NE']:.2f}x DA={gains['DA']:.2f}x"
            print(base + bio + zone_gains)
        else:
            print(base)

    def do_wave(self, arg):
        """Apply wave propagation: wave [param=val ...]

        Examples:
            wave                 # use current settings
            wave str=7           # override strength
            wave str=5 spr=3     # multiple overrides
        """
        if self.cache is None:
            print("No cache")
            return

        # Parse param overrides
        p = self.params.copy()
        for part in arg.split():
            if "=" in part:
                k, v = part.split("=", 1)
                if k == "timing":
                    p[k] = v
                elif k in p:
                    p[k] = max(0, min(10, int(v)))

        # Convert to actual values
        lr = 10 ** (-(10 - p["str"] + 2))  # 1->1e-8, 5->1e-6, 10->1e-4
        threshold = p["spr"] * 0.01
        unit = "kv_head" if p["gran"] >= 5 else "layer"
        use_attn = p["attn"] >= 5
        use_delta = p["delta"] >= 5

        t0 = time.time()

        # Compute firing based on granularity
        if unit == "layer":
            fire = self._compute_firing_layer()
            kvs = self._extract_kvs_layer()
        else:
            fire = self._compute_firing_kv_head()
            kvs = self._extract_kvs_kv_head()

        # Delta firing: use change from snapshot instead of absolute
        if use_delta and self.fire_snapshot is not None:
            fire_before = mx.array(self.fire_snapshot)
            if len(fire_before) == len(fire):
                delta_fire = fire - fire_before
                blend = p["delta"] / 10.0
                fire = fire * (1 - blend) + mx.abs(delta_fire) * blend

        # Attention weighting
        if use_attn:
            attn_weights = self._compute_attention_weights()
            if attn_weights is not None and len(attn_weights) == len(fire):
                blend = p["attn"] / 10.0
                fire = fire * (1 - blend) + fire * attn_weights * blend

        # Apply sparsity threshold
        if threshold > 0:
            mask = fire >= threshold
            fire = mx.where(mask, fire, mx.zeros_like(fire))
            active = int(mx.sum(mask).item())
        else:
            active = len(fire)

        # Check for biological propagation mode
        use_bio = p.get("bio", 0) >= 5 and HAS_BIO_PROPAGATE

        if use_bio:
            # Use biological propagation
            bio_params = BioParams(
                alpha=p.get("conn_vv", 3) / 10.0,
                beta=p.get("conn_kk", 3) / 10.0,
                gamma=p.get("conn_kv", 4) / 10.0,
                tau=p.get("tau", 5) * 4.0,  # 1-10 -> 4-40
                threshold=threshold,
                lr=lr,
                use_delta_firing=use_delta,
                delta_blend=p["delta"] / 10.0,
                zone_gains=self._get_zone_gains(),
            )
            propagator = BiologicalPropagator(bio_params)
            total_delta, deltas = propagator.propagate(self.cache, apply_to_model=True, model=self.model)
            deltas_np = np.array(deltas) if hasattr(deltas, '__len__') else np.array([total_delta])
        else:
            # Use existing linear propagation
            kv_stack = mx.stack(kvs)
            sim = kv_stack @ kv_stack.T
            deltas = sim @ fire * lr
            mx.eval(deltas)

            deltas_np = np.array(deltas)
            total_delta = float(np.abs(deltas_np).sum())

            # Apply to weights
            self._apply_deltas(deltas, unit)

        # Store firing for delta mode
        fire_now = self._compute_firing_layer() if unit == "layer" else self._compute_firing_kv_head()
        self.fire_snapshot = np.array(fire_now)

        t1 = time.time()

        # Zone analysis
        zones = {'GLU': range(0,10), 'GABA': range(10,20), 'ACh': range(20,50),
                 'NE': range(50,70), 'DA': range(70,80)}

        zone_sums = {}
        for name, rng in zones.items():
            if unit == "layer":
                zone_sums[name] = float(np.abs(deltas_np[list(rng)]).sum())
            else:
                indices = []
                for l in rng:
                    indices.extend(range(l*8, (l+1)*8))
                zone_sums[name] = float(np.abs(deltas_np[indices]).sum())

        # Top layers
        if unit == "layer":
            sorted_idx = np.argsort(np.abs(deltas_np))[::-1]
            top = [(int(i)+1, float(deltas_np[i])) for i in sorted_idx[:5]]
        else:
            layer_sums = np.zeros(80)
            for i in range(80):
                layer_sums[i] = np.abs(deltas_np[i*8:(i+1)*8]).sum()
            sorted_idx = np.argsort(layer_sums)[::-1]
            top = [(int(i)+1, float(layer_sums[i])) for i in sorted_idx[:5]]

        result = {
            "params": p.copy(),
            "total_delta": total_delta, "active": active, "total_units": len(fire),
            "zone_sums": zone_sums, "top_layers": top, "time": t1-t0
        }
        self.wave_results.append(result)

        # Print
        da_glu = zone_sums['DA'] / zone_sums['GLU'] if zone_sums['GLU'] > 0 else 0
        flags = []
        if use_bio: flags.append("bio")
        if use_attn: flags.append("attn")
        if use_delta: flags.append("delta")
        if unit == "kv_head": flags.append("head")
        flag_str = f" [{','.join(flags)}]" if flags else ""

        print(f"Wave str={p['str']} spr={p['spr']}{flag_str}")
        print(f"  Delta: {total_delta:.2e} | Active: {active}/{result['total_units']} | DA/GLU: {da_glu:.1f}x")
        print(f"  Top: L{top[0][0]}({top[0][1]:.1e}) L{top[1][0]}({top[1][1]:.1e}) L{top[2][0]}({top[2][1]:.1e})")

    def do_learn(self, arg):
        """Apply learning step: learn

        Applies wave propagation using current settings, updating the model weights.
        Use after 'conv' to learn from the dialogue turn.

        This is the manual equivalent of what 'socratic <topic> learn' does
        automatically between turns.

        Example workflow:
            conv "What is consciousness?"   # Model responds
            learn                           # Update weights based on response
            conv "Can you explain more?"    # Model responds with shifted weights
            learn                           # Update again
            ...

        The dialogue IS the training signal.
        """
        if self.cache is None:
            print("No cache. Run 'conv' first.")
            return

        delta = self._apply_learning_step()
        zones = self._extract_zones()
        da_glu = zones['DA']['mean'] / zones['GLU']['mean'] if zones['GLU']['mean'] > 0 else 0

        print(f"Learning applied: delta={delta:.2e} | DA/GLU={da_glu:.2f}x")
        print(f"  Weights updated. Next 'conv' will use shifted model.")

    def do_zone(self, arg):
        """Show zone signals: zone"""
        if self.cache is None:
            print("No cache")
            return

        zones = self._extract_zones()
        print("\nZone Signals (V8)")
        print("-" * 50)
        for name in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
            z = zones[name]
            print(f"  {name:5}: mean={z['mean']:.4f} max={z['max']:.4f} min={z['min']:.4f}")

        da_glu = zones['DA']['mean'] / zones['GLU']['mean'] if zones['GLU']['mean'] > 0 else 0
        print(f"\n  DA/GLU ratio: {da_glu:.2f}x")

    def do_compare(self, arg):
        """Compare wave results: compare"""
        if not self.wave_results:
            print("No results")
            return

        # Check if any results have bio params
        has_bio = any(r.get('params', {}).get('bio', 0) > 0 for r in self.wave_results)

        print("\nWave Comparison")
        if has_bio:
            print("-" * 100)
            print(f"{'Str':>4} {'Spr':>4} {'Grn':>4} {'Att':>4} {'Dlt':>4} {'Bio':>4} {'VV':>3} {'KK':>3} {'KV':>3} {'Tau':>4} {'Delta':>12} {'Active':>10} {'DA/GLU':>8} {'Top':>6}")
            print("-" * 100)
        else:
            print("-" * 80)
            print(f"{'Str':>4} {'Spr':>4} {'Grn':>4} {'Att':>4} {'Dlt':>4} {'Delta':>12} {'Active':>10} {'DA/GLU':>8} {'Top':>6}")
            print("-" * 80)

        for r in self.wave_results:
            p = r.get('params', {})
            da_glu = r['zone_sums']['DA'] / r['zone_sums']['GLU'] if r['zone_sums']['GLU'] > 0 else 0
            top_layer = f"L{r['top_layers'][0][0]}" if r['top_layers'] else "-"
            active_str = f"{r['active']}/{r['total_units']}"
            if has_bio:
                print(f"{p.get('str',5):>4} {p.get('spr',0):>4} {p.get('gran',1):>4} {p.get('attn',0):>4} {p.get('delta',0):>4} {p.get('bio',0):>4} {p.get('conn_vv',3):>3} {p.get('conn_kk',3):>3} {p.get('conn_kv',4):>3} {p.get('tau',5):>4} {r['total_delta']:>12.2e} {active_str:>10} {da_glu:>7.1f}x {top_layer:>6}")
            else:
                print(f"{p.get('str',5):>4} {p.get('spr',0):>4} {p.get('gran',1):>4} {p.get('attn',0):>4} {p.get('delta',0):>4} {r['total_delta']:>12.2e} {active_str:>10} {da_glu:>7.1f}x {top_layer:>6}")

    def do_clear(self, arg):
        """Clear wave results: clear"""
        self.wave_results = []
        print("Results cleared")

    def do_save(self, arg):
        """Save snapshot: save <path>"""
        if not arg:
            arg = f"snapshot_{datetime.now().strftime('%Y%m%d_%H%M%S')}.npz"

        if self.cache_snapshot is None:
            self.do_snap("")

        np.savez(arg, **{**self.cache_snapshot, **self.lora_snapshot})

        conv_path = arg.replace('.npz', '_conv.json')
        with open(conv_path, 'w') as f:
            json.dump({"conversation": self.conversation, "results": self.wave_results}, f, indent=2)

        print(f"Saved: {arg}")

    def do_load(self, arg):
        """Load snapshot: load <path>"""
        if not arg:
            print("Usage: load <path>")
            return

        data = np.load(arg)
        self.cache_snapshot = {}
        self.lora_snapshot = {}

        for key in data.files:
            if key.startswith("layer_"):
                self.cache_snapshot[key] = data[key]
            elif key.startswith("layers."):
                self.lora_snapshot[key] = data[key]

        conv_path = arg.replace('.npz', '_conv.json')
        if os.path.exists(conv_path):
            with open(conv_path) as f:
                d = json.load(f)
                self.conversation = d.get("conversation", [])
                self.wave_results = d.get("results", [])

        print(f"Loaded: {arg}")
        self.do_restore("")

    def do_bio(self, arg):
        """Analyze biological connectivity: bio [detail]

        Shows connectivity matrix statistics and zone analysis.
        Use 'bio detail' for full matrix visualization.
        """
        if not HAS_BIO_PROPAGATE:
            print("Biological propagation not available. Install bio_propagate module.")
            return

        if self.cache is None:
            print("No cache. Run 'conv <prompt>' first to build cache.")
            return

        p = self.params
        bio_params = BioParams(
            alpha=p.get("conn_vv", 3) / 10.0,
            beta=p.get("conn_kk", 3) / 10.0,
            gamma=p.get("conn_kv", 4) / 10.0,
            tau=p.get("tau", 5) * 4.0,
            threshold=p.get("spr", 0) * 0.01,
            lr=10 ** (-(10 - p.get("str", 5) + 2)),
        )

        propagator = BiologicalPropagator(bio_params)

        print("\nBiological Connectivity Analysis")
        print("=" * 60)
        print(f"Connectivity Parameters:")
        print(f"  V-V weight (alpha): {bio_params.alpha:.2f}")
        print(f"  K-K weight (beta):  {bio_params.beta:.2f}")
        print(f"  K-V weight (gamma): {bio_params.gamma:.2f}")
        print(f"  Distance decay (tau): {bio_params.tau:.1f}")
        print()
        gains = self._get_zone_gains()
        print(f"Zone Gains (modulate learning by region):")
        print(f"  GLU  (L01-10): {gains['GLU']:.2f}x  [encoding]")
        print(f"  GABA (L11-20): {gains['GABA']:.2f}x  [inhibition]")
        print(f"  ACh  (L21-50): {gains['ACh']:.2f}x  [attention]")
        print(f"  NE   (L51-70): {gains['NE']:.2f}x  [arousal]")
        print(f"  DA   (L71-80): {gains['DA']:.2f}x  [reward/identity]")
        print()

        # Try to get connectivity analysis from propagator
        try:
            if hasattr(propagator, 'analyze_connectivity'):
                analysis = propagator.analyze_connectivity(self.cache)
                print("Connectivity Matrix Statistics:")
                for key, val in analysis.items():
                    if isinstance(val, float):
                        print(f"  {key}: {val:.4f}")
                    else:
                        print(f"  {key}: {val}")
            else:
                # Basic analysis using cache
                n_layers = len(self.cache)
                print(f"Cache layers: {n_layers}")
                print(f"Cache offset: {self.cache[0].offset if self.cache else 0} tokens")

                # Zone-based connectivity estimate
                zones = {'GLU': range(0,10), 'GABA': range(10,20), 'ACh': range(20,50),
                         'NE': range(50,70), 'DA': range(70,80)}
                print("\nZone Connectivity Weights:")
                for name, rng in zones.items():
                    # Estimate connectivity strength based on distance decay
                    mid = (rng.start + rng.stop) // 2
                    weight = np.exp(-abs(mid - 40) / bio_params.tau)  # Distance from middle
                    print(f"  {name}: {weight:.3f}")

        except Exception as e:
            print(f"Analysis error: {e}")

        if arg.strip() == "detail":
            print("\n[Detailed matrix visualization would require bio_propagate.visualize()]")

    def do_versus(self, arg):
        """Compare linear vs biological propagation: versus

        Runs both methods on current state and shows comparison.
        """
        if not HAS_BIO_PROPAGATE:
            print("Biological propagation not available. Install bio_propagate module.")
            return

        if self.cache is None:
            print("No cache. Run 'conv <prompt>' first.")
            return

        print("\nLinear vs Biological Propagation Comparison")
        print("=" * 60)

        # Save current params
        orig_bio = self.params.get("bio", 0)

        # Run linear (bio=0)
        print("\n1. Linear propagation (bio=0):")
        self.params["bio"] = 0
        self.do_snap("")  # Snapshot before
        self.do_wave("")
        linear_result = self.wave_results[-1] if self.wave_results else None
        self.do_restore("")  # Restore

        # Run biological (bio=10)
        print("\n2. Biological propagation (bio=10):")
        self.params["bio"] = 10
        self.do_wave("")
        bio_result = self.wave_results[-1] if self.wave_results else None
        self.do_restore("")  # Restore

        # Restore original params
        self.params["bio"] = orig_bio

        # Compare
        if linear_result and bio_result:
            print("\nComparison:")
            print("-" * 60)
            print(f"{'Metric':<20} {'Linear':>15} {'Biological':>15} {'Diff':>10}")
            print("-" * 60)

            linear_delta = linear_result.get('total_delta', 0)
            bio_delta = bio_result.get('total_delta', 0)
            diff = ((bio_delta - linear_delta) / linear_delta * 100) if linear_delta > 0 else 0
            print(f"{'Total Delta':<20} {linear_delta:>15.2e} {bio_delta:>15.2e} {diff:>+9.1f}%")

            linear_da_glu = linear_result['zone_sums']['DA'] / linear_result['zone_sums']['GLU'] if linear_result['zone_sums']['GLU'] > 0 else 0
            bio_da_glu = bio_result['zone_sums']['DA'] / bio_result['zone_sums']['GLU'] if bio_result['zone_sums']['GLU'] > 0 else 0
            diff = ((bio_da_glu - linear_da_glu) / linear_da_glu * 100) if linear_da_glu > 0 else 0
            print(f"{'DA/GLU Ratio':<20} {linear_da_glu:>15.2f}x {bio_da_glu:>15.2f}x {diff:>+9.1f}%")

            for zone in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
                l_val = linear_result['zone_sums'].get(zone, 0)
                b_val = bio_result['zone_sums'].get(zone, 0)
                diff = ((b_val - l_val) / l_val * 100) if l_val > 0 else 0
                print(f"{zone + ' zone':<20} {l_val:>15.2e} {b_val:>15.2e} {diff:>+9.1f}%")

        # Also try the compare_propagation_methods if available
        if compare_propagation_methods is not None:
            try:
                p = self.params
                bio_params = BioParams(
                    alpha=p.get("conn_vv", 3) / 10.0,
                    beta=p.get("conn_kk", 3) / 10.0,
                    gamma=p.get("conn_kv", 4) / 10.0,
                    tau=p.get("tau", 5) * 4.0,
                )
                detailed = compare_propagation_methods(self.cache, bio_params)
                if detailed:
                    print("\nDetailed Analysis (from compare_propagation_methods):")
                    for key, val in detailed.items():
                        print(f"  {key}: {val}")
            except Exception as e:
                print(f"\n[Detailed comparison unavailable: {e}]")

    def do_quit(self, arg):
        """Exit: quit"""
        return True

    def do_EOF(self, arg):
        print()
        return True

    # ========================================================================
    # Helpers
    # ========================================================================

    def _extract_zones(self):
        zones = {'GLU': range(0,10), 'GABA': range(10,20), 'ACh': range(20,50),
                 'NE': range(50,70), 'DA': range(70,80)}
        signals = {}
        for name, rng in zones.items():
            vals = []
            for i in rng:
                if i < len(self.cache):
                    lc = self.cache[i]
                    if lc.offset > 0:
                        # Only use valid cached values (up to offset)
                        v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                        val = float(mx.mean(mx.abs(v)))
                        if not (np.isnan(val) or np.isinf(val)):
                            vals.append(val)
            if vals:
                signals[name] = {'mean': sum(vals)/len(vals), 'max': max(vals), 'min': min(vals)}
            else:
                signals[name] = {'mean': 0.0, 'max': 0.0, 'min': 0.0}
        return signals

    def _compute_firing_layer(self):
        fire = mx.zeros(len(self.cache))
        for i, lc in enumerate(self.cache):
            if lc.offset > 0:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                fire[i] = mx.mean(mx.abs(v))
        mx.eval(fire)
        return fire

    def _compute_firing_kv_head(self):
        fire = mx.zeros(len(self.cache) * 8)
        for i, lc in enumerate(self.cache):
            if lc.offset > 0:
                v = lc.values[0, :, :lc.offset, :]
                for h in range(8):
                    fire[i*8+h] = mx.mean(mx.abs(v[h].reshape(-1).astype(mx.float32)))
        mx.eval(fire)
        return fire

    def _extract_kvs_layer(self):
        kvs = []
        for lc in self.cache:
            if lc.offset == 0:
                kvs.append(mx.zeros(128))
            else:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(v)
                kvs.append(v / norm if norm > 0 else v)
        return kvs

    def _extract_kvs_kv_head(self):
        kvs = []
        for lc in self.cache:
            if lc.offset == 0:
                for _ in range(8):
                    kvs.append(mx.zeros(128))
            else:
                v = lc.values[0, :, :lc.offset, :]
                for h in range(8):
                    hv = v[h].reshape(-1).astype(mx.float32)
                    norm = mx.linalg.norm(hv)
                    kvs.append(hv / norm if norm > 0 else hv)
        return kvs

    def _apply_deltas(self, deltas, unit):
        if unit == "layer":
            for i, layer in enumerate(self.model.model.layers):
                d = float(deltas[i])
                for proj in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                    p = getattr(layer.self_attn, proj)
                    if hasattr(p, 'lora_a'):
                        p.lora_a = p.lora_a + d
                        p.lora_b = p.lora_b + d
        else:
            for i, layer in enumerate(self.model.model.layers):
                for h in range(8):
                    d = float(deltas[i*8+h])
                    for proj in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                        p = getattr(layer.self_attn, proj)
                        if hasattr(p, 'lora_a'):
                            p.lora_a = p.lora_a + d
                            p.lora_b = p.lora_b + d

    def _compute_attention_weights(self):
        """Compute attention-based importance weights per layer."""
        try:
            n = len(self.cache)
            weights = mx.zeros(n)
            for i, lc in enumerate(self.cache):
                if lc.offset > 0:
                    # Key magnitude as proxy for attention received
                    k = lc.keys[0, :, :lc.offset, :]
                    weights[i] = mx.mean(mx.abs(k))
            # Normalize to [0, 1]
            mx.eval(weights)
            max_w = float(mx.max(weights))
            if max_w > 0:
                weights = weights / max_w
            mx.eval(weights)
            return weights
        except Exception:
            return None


if __name__ == "__main__":
    WaveREPL().cmdloop()
