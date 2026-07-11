"""
DA Event Bus — Wire 1 of the Society Unifier.

Publish-subscribe event bus that broadcasts DA threshold crossings
to all four systems: Tuner, Hive, Surgery REPL, K-lines.

Subscribes to the ForwardPassAccumulator's signal data after each
generation turn, computes the composite DA signal, identifies causal
layers, and emits structured JSON events matching the BI-4 schema
from the interface contracts (06_interface_contracts.md).

The bus is a singleton. Import and use:

    from da_bus import DaBus

    bus = DaBus.instance()
    bus.subscribe("my_consumer", my_callback)
    # ... after signal extraction completes ...
    bus.ingest(accumulator, discourse_id, turn_idx, active_minds)

Architecture note (Minsky + Karpathy):
  The accumulator captures the raw forward pass tensors.
  The bus computes the *meaning* of those tensors — which layers
  did real computational work, how much the model learned.
  Subscribers act on that meaning at their own timescale:
  the training loop (fast, parameter), the surgery REPL
  (slow, structural), the hive (executive, environmental).
"""

import json
import hashlib
import logging
import math
import os
import threading
import time
from dataclasses import dataclass, field, asdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Tuple

logger = logging.getLogger(__name__)


# ---------------------------------------------------------------------------
# BI-4 Schema Types
# ---------------------------------------------------------------------------

@dataclass
class DaSignalRecord:
    """Composite DA signal — the learning detector."""
    quality: float = 0.0
    novelty: float = 0.0
    coherence: float = 0.0
    aggregate: float = 0.0


@dataclass
class SignalSnapshot:
    """Per-layer signal vectors for downstream analysis."""
    gate_sparsity_by_layer: List[float] = field(default_factory=list)
    attn_entropy_by_layer: List[float] = field(default_factory=list)
    residual_cosine_by_layer: List[float] = field(default_factory=list)
    entropy_lens_derivative: List[float] = field(default_factory=list)


@dataclass
class DaEvent:
    """
    The BI-4 DA Signal Payload — published when DA > threshold.

    Matches the interface contract exactly:
      event, timestamp, discourse_id, turn_idx,
      da, zone_profile, causal_layers, active_minds,
      prompt_hash, signal_snapshot
    """
    event: str = "da_threshold_crossed"
    timestamp: str = ""
    discourse_id: str = ""
    turn_idx: int = 0
    da: DaSignalRecord = field(default_factory=DaSignalRecord)
    zone_profile: Dict[str, float] = field(default_factory=dict)
    causal_layers: List[int] = field(default_factory=list)
    active_minds: List[str] = field(default_factory=list)
    prompt_hash: str = ""
    signal_snapshot: SignalSnapshot = field(default_factory=SignalSnapshot)

    def to_json(self) -> str:
        return json.dumps(asdict(self), indent=2)

    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)


# ---------------------------------------------------------------------------
# Zone definitions (must match the Rust ZONES constant and zoneConstants.js)
# ---------------------------------------------------------------------------

ZONES: List[Tuple[str, int, int]] = [
    ("GLU",  0,  10),
    ("GABA", 10, 20),
    ("ACh",  20, 50),
    ("NE",   50, 70),
    ("DA",   70, 80),
]

NUM_LAYERS = 80


# ---------------------------------------------------------------------------
# Signal Math
# ---------------------------------------------------------------------------

def _sigmoid(x: float, k: float = 20.0, m: float = 0.05) -> float:
    """Sigmoid transform: 1 / (1 + exp(-k*(x - m)))."""
    z = -k * (x - m)
    # Clamp to avoid overflow
    z = max(-500.0, min(500.0, z))
    return 1.0 / (1.0 + math.exp(z))


def _percentile(values: List[float], pct: float) -> float:
    """Compute a percentile (0-100) of a sorted list."""
    if not values:
        return 0.0
    s = sorted(values)
    idx = (pct / 100.0) * (len(s) - 1)
    lo = int(idx)
    hi = min(lo + 1, len(s) - 1)
    frac = idx - lo
    return s[lo] * (1.0 - frac) + s[hi] * frac


def compute_composite_da(
    quality: float,
    novelty: float,
    coherence: float,
) -> float:
    """
    Canonical DA formula from the spec:
      DA = 0.5 * sigmoid(quality) + 0.25 * novelty + 0.25 * sigmoid(coherence)

    Invariant: 0.0 <= DA <= 1.0
    """
    da = (
        0.5 * _sigmoid(quality)
        + 0.25 * novelty
        + 0.25 * _sigmoid(coherence)
    )
    return max(0.0, min(1.0, da))


def compute_zone_profile(
    layer_signals: Dict[int, Dict[str, Any]],
) -> Dict[str, float]:
    """
    Compute mean signal magnitude per neurotransmitter zone.

    Uses gate_sparsity as the primary signal per layer, falling back
    to residual_cosine deviation from 1.0 if gate data is missing.
    """
    profile = {}
    for zone_name, start, end in ZONES:
        vals = []
        for layer_idx in range(start, end):
            ls = layer_signals.get(layer_idx)
            if ls is None:
                continue
            # Prefer gate_sparsity as the zone activation measure
            gs = ls.get("gate_sparsity")
            if gs is not None:
                # Invert: low sparsity = high activity
                vals.append(1.0 - gs)
            else:
                # Fallback: residual cosine deviation
                rc = ls.get("residual_cosine")
                if rc is not None:
                    vals.append(abs(1.0 - rc))
        profile[zone_name] = sum(vals) / len(vals) if vals else 0.0
    return profile


def identify_causal_layers(
    layer_signals: Dict[int, Dict[str, Any]],
) -> List[int]:
    """
    Identify layers that did real computational work on this turn.

    A layer is causal when:
      gate_sparsity < median  (gate was active, not bypassing)
      AND (|residual_cosine - 1.0| > 0.005  (residual changed meaningfully)
           OR |entropy_lens_derivative| > 0.01)  (entropy resolved)

    This is the spec's causal layer identification logic, adapted
    to work with the ForwardPassAccumulator's output format.
    """
    # Collect gate sparsities for median computation
    gate_sparsities = []
    for ls in layer_signals.values():
        gs = ls.get("gate_sparsity")
        if gs is not None:
            gate_sparsities.append(gs)

    if not gate_sparsities:
        return []

    median_sparsity = _percentile(gate_sparsities, 50.0)

    causal = []
    for layer_idx, ls in sorted(layer_signals.items()):
        gs = ls.get("gate_sparsity")
        if gs is None or gs >= median_sparsity:
            continue

        rc = ls.get("residual_cosine")
        changed_residual = rc is not None and abs(rc - 1.0) > 0.005

        ed = ls.get("entropy_lens_derivative")
        resolved_entropy = ed is not None and abs(ed) > 0.01

        if changed_residual or resolved_entropy:
            causal.append(layer_idx)

    return causal


def compute_novelty_from_entropies(
    entropy_by_layer: List[float],
) -> float:
    """
    Novelty = coefficient of variation of entropy across layers.
    CV = sigma / mu. Rule #7: passthrough, no sigmoid.
    """
    if not entropy_by_layer:
        return 0.0
    n = len(entropy_by_layer)
    mu = sum(entropy_by_layer) / n
    if mu < 1e-10:
        return 0.0
    variance = sum((e - mu) ** 2 for e in entropy_by_layer) / n
    sigma = math.sqrt(variance)
    return sigma / mu


# ---------------------------------------------------------------------------
# Accumulator -> Structured Signals
# ---------------------------------------------------------------------------

def extract_layer_signals(acc) -> Dict[int, Dict[str, Any]]:
    """
    Flatten the ForwardPassAccumulator's per-signal-type lists into
    a per-layer dict for unified access.

    Input: ForwardPassAccumulator with .gate_stats, .residual_stats,
           .attn_stats, .entropy_lens_stats, .q_proj_stats, etc.
    Output: {layer_idx: {gate_sparsity, residual_cosine, attn_entropy,
                         entropy_lens_derivative, ...}}
    """
    layers: Dict[int, Dict[str, Any]] = {}

    def _ensure(idx: int) -> Dict[str, Any]:
        if idx not in layers:
            layers[idx] = {}
        return layers[idx]

    # Gate stats
    for gs in getattr(acc, "gate_stats", []):
        d = _ensure(gs["layer_idx"])
        d["gate_sparsity"] = gs.get("sparsity", 0.0)
        d["gate_mean_activation"] = gs.get("mean_activation", 0.0)
        d["gate_entropy"] = gs.get("gate_entropy", 0.0)

    # Residual stats
    for rs in getattr(acc, "residual_stats", []):
        d = _ensure(rs["layer_idx"])
        d["residual_cosine"] = rs.get("cosine_sim", 1.0)
        d["activation_norm"] = rs.get("activation_norm", 0.0)

    # Attention stats
    for at in getattr(acc, "attn_stats", []):
        d = _ensure(at["layer_idx"])
        d["attn_entropy"] = at.get("mean_entropy", 0.0)
        d["attn_max_entropy"] = at.get("max_entropy", 0.0)
        d["attn_recency"] = at.get("recency_ratio", 0.0)

    # Entropy lens stats
    for el in getattr(acc, "entropy_lens_stats", []):
        d = _ensure(el["layer_idx"])
        d["entropy_lens"] = el.get("entropy", 0.0)
        d["entropy_lens_derivative"] = el.get("entropy_derivative", 0.0)

    # Q projection stats
    for qp in getattr(acc, "q_proj_stats", []):
        d = _ensure(qp["layer_idx"])
        d["q_norm"] = qp.get("q_norm", 0.0)
        d["q_k_cosine"] = qp.get("q_k_cosine", 0.0)

    # RMSNorm stats
    for rm in getattr(acc, "rmsnorm_stats", []):
        d = _ensure(rm["layer_idx"])
        d["rms_pre_attn"] = rm.get("rms_pre_attn", 0.0)
        d["rms_pre_ffn"] = rm.get("rms_pre_ffn", 0.0)

    # Spectral stats
    for sp in getattr(acc, "spectral_stats", []):
        d = _ensure(sp["layer_idx"])
        d["spectral_centroid"] = sp.get("centroid", 0.0)
        d["spectral_bandwidth"] = sp.get("bandwidth", 0.0)
        d["spectral_rolloff"] = sp.get("rolloff", 0.0)

    return layers


def build_signal_snapshot(
    layer_signals: Dict[int, Dict[str, Any]],
) -> SignalSnapshot:
    """Build the signal_snapshot vectors ordered by layer index."""
    sorted_layers = sorted(layer_signals.keys())
    return SignalSnapshot(
        gate_sparsity_by_layer=[
            layer_signals[i].get("gate_sparsity", 0.0) for i in sorted_layers
        ],
        attn_entropy_by_layer=[
            layer_signals[i].get("attn_entropy", 0.0) for i in sorted_layers
        ],
        residual_cosine_by_layer=[
            layer_signals[i].get("residual_cosine", 1.0) for i in sorted_layers
        ],
        entropy_lens_derivative=[
            layer_signals[i].get("entropy_lens_derivative", 0.0) for i in sorted_layers
        ],
    )


# ---------------------------------------------------------------------------
# Convergence Antigens
# ---------------------------------------------------------------------------

class CircularDaGuard:
    """
    Antigen: Circular DA.

    Cap at max_per_hash DA events per discourse on the same prompt_hash
    to prevent feedback loops (DA -> LoRA -> same prompt -> DA again).
    """

    def __init__(self, max_per_hash: int = 3):
        self.max_per_hash = max_per_hash
        self._counts: Dict[str, int] = {}  # key: f"{discourse_id}:{prompt_hash}"
        self._lock = threading.Lock()

    def allow(self, discourse_id: str, prompt_hash: str) -> bool:
        key = f"{discourse_id}:{prompt_hash}"
        with self._lock:
            count = self._counts.get(key, 0)
            if count >= self.max_per_hash:
                logger.warning(
                    "CircularDaGuard: suppressed event for %s (count=%d)",
                    key, count,
                )
                return False
            self._counts[key] = count + 1
            return True

    def reset_discourse(self, discourse_id: str):
        with self._lock:
            to_remove = [k for k in self._counts if k.startswith(f"{discourse_id}:")]
            for k in to_remove:
                del self._counts[k]


# ---------------------------------------------------------------------------
# Subscriber Types
# ---------------------------------------------------------------------------

# Callback signature: (event: DaEvent) -> None
SubscriberCallback = Callable[[DaEvent], None]


@dataclass
class Subscriber:
    name: str
    callback: SubscriberCallback
    # Optional filter: only receive events above this aggregate DA
    min_da: float = 0.0


# ---------------------------------------------------------------------------
# Hive Inbox Bridge (file-based subscriber)
# ---------------------------------------------------------------------------

def hive_inbox_bridge(event: DaEvent) -> None:
    """
    Write high-DA events to the hive inbox as markdown messages.

    The hive's filesystem protocol reads from:
      ~/hive/.swarm/inbox/pending/<id>.md
    """
    inbox = Path.home() / "hive" / ".swarm" / "inbox" / "pending"
    if not inbox.exists():
        logger.debug("Hive inbox not found at %s, skipping bridge", inbox)
        return

    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H-%M-%SZ")
    disc_short = event.discourse_id[:8] if event.discourse_id else "unknown"
    msg_id = f"{ts}-da-{disc_short}"
    path = inbox / f"{msg_id}.md"

    content = (
        f"---\n"
        f"id: {msg_id}\n"
        f"from: gemma-studio/da-bus\n"
        f"sent_at: {event.timestamp}\n"
        f"kind: da_event\n"
        f"priority: normal\n"
        f"---\n"
        f"## DA Threshold Crossed\n\n"
        f"Discourse: {event.discourse_id}\n"
        f"Turn: {event.turn_idx}\n"
        f"DA aggregate: {event.da.aggregate:.4f}\n"
        f"Quality: {event.da.quality:.4f}\n"
        f"Novelty: {event.da.novelty:.4f}\n"
        f"Coherence: {event.da.coherence:.4f}\n"
        f"Causal layers: {event.causal_layers}\n"
        f"Active minds: {event.active_minds}\n"
    )

    try:
        path.write_text(content)
        logger.info("Hive bridge: wrote %s", path)
    except OSError as e:
        logger.warning("Hive bridge: failed to write %s: %s", path, e)


# ---------------------------------------------------------------------------
# Surgery REPL Bridge (HTTP subscriber)
# ---------------------------------------------------------------------------

def surgery_repl_bridge(
    event: DaEvent,
    host: str = "localhost",
    port: int = 8765,
    timeout: float = 2.0,
) -> None:
    """
    POST DA events to the neural surgery REPL's /da_event endpoint.

    Falls back silently if the REPL is not running — this is expected
    in most sessions. The REPL queues causal layers for investigation.
    """
    import urllib.request
    import urllib.error

    url = f"http://{host}:{port}/da_event"
    payload = json.dumps({
        "type": "da_triggered",
        "layers": event.causal_layers,
        "da": event.da.aggregate,
        "discourse_id": event.discourse_id,
        "turn_idx": event.turn_idx,
        "active_minds": event.active_minds,
    }).encode()

    req = urllib.request.Request(
        url,
        data=payload,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout):
            logger.debug("Surgery bridge: posted to %s", url)
    except (urllib.error.URLError, OSError):
        # REPL not running — expected, not an error
        pass


# ---------------------------------------------------------------------------
# The DA Event Bus (singleton)
# ---------------------------------------------------------------------------

class DaBus:
    """
    Publish-subscribe event bus for DA threshold crossings.

    Singleton pattern: DaBus.instance() returns the global bus.

    Usage:
        bus = DaBus.instance()
        bus.subscribe("training_loop", training_callback)
        bus.subscribe("hive", hive_inbox_bridge, min_da=0.10)

        # After each generation turn:
        event = bus.ingest(
            accumulator,
            discourse_id="d-abc123",
            turn_idx=7,
            active_minds=["shannon", "feynman"],
            prompt_text="What is attention?"
        )
        # Returns the DaEvent if threshold crossed, None otherwise.
    """

    _instance: Optional["DaBus"] = None
    _lock = threading.Lock()

    def __init__(self, threshold: float = 0.10):
        self.threshold = threshold
        self._subscribers: Dict[str, Subscriber] = {}
        self._circular_guard = CircularDaGuard(max_per_hash=3)
        self._event_log: List[DaEvent] = []
        self._max_log_size = 1000
        self._sub_lock = threading.Lock()

    @classmethod
    def instance(cls, threshold: float = 0.10) -> "DaBus":
        """Get or create the singleton DaBus."""
        if cls._instance is None:
            with cls._lock:
                if cls._instance is None:
                    cls._instance = cls(threshold=threshold)
                    logger.info(
                        "DaBus initialized (threshold=%.2f)", threshold
                    )
        return cls._instance

    @classmethod
    def reset(cls):
        """Reset the singleton. For testing only."""
        with cls._lock:
            cls._instance = None

    # ── Subscriber management ────────────────────────────────────────

    def subscribe(
        self,
        name: str,
        callback: SubscriberCallback,
        min_da: float = 0.0,
    ) -> None:
        """Register a subscriber. Replaces any existing subscriber with the same name."""
        with self._sub_lock:
            self._subscribers[name] = Subscriber(
                name=name, callback=callback, min_da=min_da,
            )
        logger.info("DaBus: subscriber '%s' registered (min_da=%.2f)", name, min_da)

    def unsubscribe(self, name: str) -> bool:
        """Remove a subscriber. Returns True if it existed."""
        with self._sub_lock:
            return self._subscribers.pop(name, None) is not None

    @property
    def subscriber_count(self) -> int:
        with self._sub_lock:
            return len(self._subscribers)

    # ── Core: ingest accumulator, compute DA, publish ────────────────

    def ingest(
        self,
        accumulator,
        discourse_id: str = "",
        turn_idx: int = 0,
        active_minds: Optional[List[str]] = None,
        prompt_text: str = "",
        novelty_override: Optional[float] = None,
    ) -> Optional[DaEvent]:
        """
        Consume a ForwardPassAccumulator after a generation turn.

        1. Flatten per-signal-type lists into per-layer dicts
        2. Compute zone profile (5 neurotransmitter zones)
        3. Compute quality (DA zone mean), novelty (CV of entropy),
           coherence (ACh zone mean)
        4. Compute composite DA = 0.5*sigmoid(Q) + 0.25*N + 0.25*sigmoid(C)
        5. If DA > threshold: identify causal layers, build event, publish
        6. Return the DaEvent if published, None otherwise

        Args:
            accumulator: A ForwardPassAccumulator instance
            discourse_id: Current discourse session identifier
            turn_idx: Turn number within the discourse
            active_minds: List of active mind IDs (e.g., ["shannon", "feynman"])
            prompt_text: The prompt text (used for prompt_hash)
            novelty_override: If provided, use this instead of computing
                              from entropy lens (for callers that already
                              computed novelty from per-token entropy)

        Returns:
            DaEvent if threshold crossed, None otherwise
        """
        if accumulator is None:
            return None

        active_minds = active_minds or []

        # Step 1: Flatten to per-layer signals
        layer_signals = extract_layer_signals(accumulator)
        if not layer_signals:
            logger.debug("DaBus.ingest: no layer signals, skipping")
            return None

        # Step 2: Zone profile
        zone_profile = compute_zone_profile(layer_signals)

        # Step 3: Quality, Novelty, Coherence
        # Quality = DA zone (layers 70-80) activation
        quality = zone_profile.get("DA", 0.0)

        # Coherence = ACh zone (layers 20-50) activation
        coherence = zone_profile.get("ACh", 0.0)

        # Novelty = CV of attention entropy across layers, or override
        if novelty_override is not None:
            novelty = novelty_override
        else:
            entropy_values = [
                layer_signals[i].get("attn_entropy", 0.0)
                for i in sorted(layer_signals.keys())
                if "attn_entropy" in layer_signals[i]
            ]
            novelty = compute_novelty_from_entropies(entropy_values)

        # Step 4: Composite DA
        aggregate = compute_composite_da(quality, novelty, coherence)

        # NaN guard (BI-4 failure mode: clamp to 0, log warning)
        if math.isnan(aggregate) or math.isinf(aggregate):
            logger.warning(
                "DaBus: NaN/Inf in DA (q=%.4f, n=%.4f, c=%.4f), clamping to 0",
                quality, novelty, coherence,
            )
            aggregate = 0.0

        # Step 5: Threshold check
        if aggregate <= self.threshold:
            return None

        # Prompt hash
        prompt_hash = hashlib.sha256(
            prompt_text.encode("utf-8", errors="replace")
        ).hexdigest()[:8]

        # Circular DA guard
        if not self._circular_guard.allow(discourse_id, prompt_hash):
            return None

        # Step 6: Build the full event
        causal = identify_causal_layers(layer_signals)
        snapshot = build_signal_snapshot(layer_signals)

        event = DaEvent(
            event="da_threshold_crossed",
            timestamp=datetime.now(timezone.utc).isoformat(),
            discourse_id=discourse_id,
            turn_idx=turn_idx,
            da=DaSignalRecord(
                quality=round(quality, 6),
                novelty=round(novelty, 6),
                coherence=round(coherence, 6),
                aggregate=round(aggregate, 6),
            ),
            zone_profile={k: round(v, 6) for k, v in zone_profile.items()},
            causal_layers=causal,
            active_minds=active_minds,
            prompt_hash=prompt_hash,
            signal_snapshot=snapshot,
        )

        # Log it
        self._record_event(event)

        # Publish to all subscribers
        self._publish(event)

        return event

    # ── Publishing ───────────────────────────────────────────────────

    def _publish(self, event: DaEvent) -> None:
        """Fan-out event to all subscribers. Drop on failure, no backpressure."""
        with self._sub_lock:
            subs = list(self._subscribers.values())

        for sub in subs:
            if event.da.aggregate < sub.min_da:
                continue
            try:
                sub.callback(event)
            except Exception as e:
                logger.warning(
                    "DaBus: subscriber '%s' raised %s: %s",
                    sub.name, type(e).__name__, e,
                )
                # BI-4 failure mode: drop event for this subscriber, retain
                # the subscriber for future events. No backpressure.

    def _record_event(self, event: DaEvent) -> None:
        """Keep a bounded event log for diagnostics."""
        self._event_log.append(event)
        if len(self._event_log) > self._max_log_size:
            self._event_log = self._event_log[-self._max_log_size:]

    # ── Diagnostics ──────────────────────────────────────────────────

    @property
    def event_count(self) -> int:
        return len(self._event_log)

    @property
    def recent_events(self) -> List[DaEvent]:
        """Last 10 events for inspection."""
        return self._event_log[-10:]

    def stats(self) -> Dict[str, Any]:
        """Bus statistics for monitoring."""
        events = self._event_log
        if not events:
            return {
                "event_count": 0,
                "subscriber_count": self.subscriber_count,
                "threshold": self.threshold,
            }
        das = [e.da.aggregate for e in events]
        return {
            "event_count": len(events),
            "subscriber_count": self.subscriber_count,
            "threshold": self.threshold,
            "mean_da": sum(das) / len(das),
            "max_da": max(das),
            "last_event_time": events[-1].timestamp,
            "unique_discourses": len(set(e.discourse_id for e in events)),
        }


# ---------------------------------------------------------------------------
# Wire-up helpers
# ---------------------------------------------------------------------------

def wire_default_subscribers(bus: Optional[DaBus] = None) -> DaBus:
    """
    Wire up the default subscriber set:
      - hive_inbox_bridge (file-based, for the hive)
      - surgery_repl_bridge (HTTP, for the neural surgery REPL)

    The training loop and K-line subscribers are registered by the
    Rust side (via the Tauri command that calls this module), since
    they need access to Rust state.

    Returns the bus instance.
    """
    if bus is None:
        bus = DaBus.instance()

    bus.subscribe(
        "hive",
        hive_inbox_bridge,
        min_da=0.10,
    )

    bus.subscribe(
        "surgery_repl",
        lambda event: surgery_repl_bridge(event),
        min_da=0.10,
    )

    return bus


def ingest_from_socratic_response(
    result: Dict[str, Any],
    discourse_id: str = "",
    turn_idx: int = 0,
    active_minds: Optional[List[str]] = None,
    prompt_text: str = "",
) -> Optional[DaEvent]:
    """
    Alternative ingestion path: consume the JSON response dict that
    socratic_extensions.py builds (the 'internals' field) instead of
    the raw accumulator.

    This supports both:
      1. In-process use (accumulator available directly)
      2. HTTP/JSON use (Rust side sends the internals dict)

    The JSON path uses pre-computed stats from the response rather
    than the accumulator object.
    """
    internals = result.get("internals", {})
    if not internals:
        return None

    # Reconstruct layer_signals from the JSON format
    layer_signals: Dict[int, Dict[str, Any]] = {}

    def _ensure(idx: int) -> Dict[str, Any]:
        if idx not in layer_signals:
            layer_signals[idx] = {}
        return layer_signals[idx]

    for gs in internals.get("gate_stats", []):
        d = _ensure(gs["layer_idx"])
        d["gate_sparsity"] = gs.get("sparsity", 0.0)

    for rs in internals.get("residual_stats", []):
        d = _ensure(rs["layer_idx"])
        d["residual_cosine"] = rs.get("cosine_sim", 1.0)

    for at in internals.get("attention_stats", []):
        d = _ensure(at["layer_idx"])
        d["attn_entropy"] = at.get("mean_entropy", 0.0)

    for el in internals.get("entropy_lens_stats", []):
        d = _ensure(el["layer_idx"])
        d["entropy_lens_derivative"] = el.get("entropy_derivative", 0.0)

    if not layer_signals:
        return None

    # Compute signals
    zone_profile = compute_zone_profile(layer_signals)
    quality = zone_profile.get("DA", 0.0)
    coherence = zone_profile.get("ACh", 0.0)

    # Novelty from per-token data if available
    tokens = result.get("internals", {}).get("token_data", [])
    if tokens:
        entropies = [t.get("entropy", 0.0) for t in tokens if t.get("entropy") is not None]
        novelty = compute_novelty_from_entropies(entropies) if entropies else 0.0
    else:
        entropy_values = [
            layer_signals[i].get("attn_entropy", 0.0)
            for i in sorted(layer_signals.keys())
            if "attn_entropy" in layer_signals[i]
        ]
        novelty = compute_novelty_from_entropies(entropy_values)

    aggregate = compute_composite_da(quality, novelty, coherence)
    if math.isnan(aggregate) or math.isinf(aggregate):
        aggregate = 0.0

    bus = DaBus.instance()
    if aggregate <= bus.threshold:
        return None

    prompt_hash = hashlib.sha256(
        prompt_text.encode("utf-8", errors="replace")
    ).hexdigest()[:8]

    if not bus._circular_guard.allow(discourse_id, prompt_hash):
        return None

    causal = identify_causal_layers(layer_signals)
    snapshot = build_signal_snapshot(layer_signals)

    event = DaEvent(
        event="da_threshold_crossed",
        timestamp=datetime.now(timezone.utc).isoformat(),
        discourse_id=discourse_id,
        turn_idx=turn_idx,
        da=DaSignalRecord(
            quality=round(quality, 6),
            novelty=round(novelty, 6),
            coherence=round(coherence, 6),
            aggregate=round(aggregate, 6),
        ),
        zone_profile={k: round(v, 6) for k, v in zone_profile.items()},
        causal_layers=causal,
        active_minds=active_minds or [],
        prompt_hash=prompt_hash,
        signal_snapshot=snapshot,
    )

    bus._record_event(event)
    bus._publish(event)
    return event


# ---------------------------------------------------------------------------
# Self-test
# ---------------------------------------------------------------------------

def _self_test():
    """
    Verify the bus works end-to-end with synthetic data.
    Run: python da_bus.py
    """
    DaBus.reset()
    bus = DaBus.instance(threshold=0.10)

    received = []
    bus.subscribe("test", lambda e: received.append(e))

    # Build a fake accumulator-like object with enough data to trigger
    class FakeAcc:
        def __init__(self):
            self.gate_stats = []
            self.residual_stats = []
            self.attn_stats = []
            self.entropy_lens_stats = []
            self.q_proj_stats = []
            self.rmsnorm_stats = []
            self.spectral_stats = []

    acc = FakeAcc()

    # Populate 80 layers of gate + residual + attention data.
    # Causal layers (48, 52, 72, 76) have: low gate sparsity AND
    # (residual cosine deviation > 0.005 OR |entropy deriv| > 0.01)
    causal_set = {48, 52, 72, 76}
    for i in range(0, NUM_LAYERS, 4):  # step=4 matches default layer_step
        is_causal = i in causal_set
        acc.gate_stats.append({
            "layer_idx": i,
            "sparsity": 0.3 if is_causal else 0.85,  # causal layers have low sparsity
            "mean_activation": 0.5,
            "gate_entropy": 1.0,
        })
        acc.residual_stats.append({
            "layer_idx": i,
            "activation_norm": 10.0,
            "cosine_sim": 0.990 if is_causal else 0.999,  # causal layers show residual change
        })
        acc.attn_stats.append({
            "layer_idx": i,
            "mean_entropy": 2.0 + (0.5 if i % 8 == 0 else 0.0),  # varied entropy
            "max_entropy": 3.0,
            "recency_ratio": 0.1,
        })
        acc.entropy_lens_stats.append({
            "layer_idx": i,
            "entropy": 5.0 - i * 0.05,
            "entropy_derivative": -0.05 if is_causal else -0.001,
        })

    event = bus.ingest(
        acc,
        discourse_id="d-test-001",
        turn_idx=3,
        active_minds=["shannon", "feynman"],
        prompt_text="What is attention?",
    )

    # Validate
    assert event is not None, "Expected event to be published"
    assert event.event == "da_threshold_crossed"
    assert 0.0 <= event.da.aggregate <= 1.0
    assert event.da.aggregate > bus.threshold
    assert event.discourse_id == "d-test-001"
    assert event.turn_idx == 3
    assert event.active_minds == ["shannon", "feynman"]
    assert "DA" in event.zone_profile
    assert "ACh" in event.zone_profile
    assert len(event.signal_snapshot.gate_sparsity_by_layer) > 0
    assert len(event.causal_layers) > 0
    assert len(received) == 1
    assert received[0] is event

    # Verify circular guard
    for _ in range(5):
        bus.ingest(
            acc,
            discourse_id="d-test-001",
            turn_idx=4,
            active_minds=["shannon"],
            prompt_text="What is attention?",  # same prompt_hash
        )
    # After 3 events with same hash, guard should suppress
    assert bus.event_count <= 4  # 1 original + up to 2 more

    # Verify stats
    s = bus.stats()
    assert s["event_count"] > 0
    assert s["subscriber_count"] == 1
    assert s["threshold"] == 0.10

    # Verify JSON serialization
    j = event.to_json()
    parsed = json.loads(j)
    assert parsed["event"] == "da_threshold_crossed"
    assert isinstance(parsed["da"]["aggregate"], float)
    assert isinstance(parsed["causal_layers"], list)
    assert isinstance(parsed["signal_snapshot"]["gate_sparsity_by_layer"], list)

    # Verify event from JSON response path
    DaBus.reset()
    bus2 = DaBus.instance(threshold=0.05)
    received2 = []
    bus2.subscribe("test2", lambda e: received2.append(e))

    fake_response = {
        "internals": {
            "gate_stats": [
                {"layer_idx": i, "sparsity": 0.3 if i >= 70 else 0.8}
                for i in range(0, 80, 4)
            ],
            "residual_stats": [
                {"layer_idx": i, "cosine_sim": 0.990}
                for i in range(0, 80, 4)
            ],
            "attention_stats": [
                {"layer_idx": i, "mean_entropy": 2.0 + (i % 5) * 0.3}
                for i in range(0, 80, 4)
            ],
            "entropy_lens_stats": [
                {"layer_idx": i, "entropy": 5.0 - i * 0.05, "entropy_derivative": -0.03}
                for i in range(0, 80, 4)
            ],
        }
    }

    ev2 = ingest_from_socratic_response(
        fake_response,
        discourse_id="d-test-json",
        turn_idx=1,
        active_minds=["karpathy"],
        prompt_text="How do transformers work?",
    )

    if ev2 is not None:
        assert ev2.discourse_id == "d-test-json"
        assert len(received2) == 1

    print("DA Event Bus self-test: ALL PASSED")
    print(f"  Event DA: {event.da.aggregate:.4f}")
    print(f"  Causal layers: {event.causal_layers}")
    print(f"  Zone profile: { {k: f'{v:.4f}' for k, v in event.zone_profile.items()} }")
    print(f"  Events logged: {bus.event_count}")
    print(f"  JSON round-trip: OK ({len(j)} bytes)")

    DaBus.reset()


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO)
    _self_test()
