//! Neural Learnings Engine v2 — Rust port
//!
//! Transforms the turns table into a neural network with:
//! spreading activation recall, Hebbian reinforcement, consolidation cycles.
//!
//! Ported from ~/camel/src/app/lib/neural-learnings.ts
//!
//! v2 enhancements (from 5 Brilliant Minds):
//! - Iterative spreading with sigmoid + lateral inhibition (Sejnowski)
//! - Signed connection weights by type (Sejnowski)
//! - Boltzmann temperature-controlled sampling (Sejnowski)
//! - Long-Term Depression in reinforce (Hebb)
//! - Consolidation strengthening for strong recent connections (Hebb)
//! - LTD decay for unfired connections (Kandel)
//! - Network health metrics: entropy, Gini, density (Shannon)
//! - Bigram keyword extraction (Shannon)
//! - Adaptive recall limit with elbow detection (Shannon)
//! - Meta-parameter table for self-modifying parameters (Hofstadter)

use chrono::Utc;
use rand::Rng;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

// ── Types ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecalledTurn {
    pub id: i64,
    pub prompt: String,
    pub response: String,
    pub domain: String,
    pub activation: f64,
    pub recall_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeuralConnection {
    pub source_id: i64,
    pub target_id: i64,
    pub weight: f64,
    pub conn_type: String,
    pub sign: f64,
    pub reinforcements: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsolidationReport {
    pub decayed: i32,
    pub strengthened: i32,
    pub recomputed: i32,
    pub pruned: i32,
    pub ltd_decayed: i32,
    pub activations_cleaned: i32,
    pub health: NetworkHealth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkHealth {
    pub total_turns: i32,
    pub total_connections: i32,
    pub domain_entropy: f64,
    pub domain_entropy_max: f64,
    pub activation_gini: f64,
    pub connection_density: f64,
}

// ── Constants ──

/// Signed weights by connection type (Sejnowski: contradicts should inhibit)
fn connection_type_sign(conn_type: &str) -> f64 {
    match conn_type {
        "co_occurred" => 1.0,
        "supports" => 1.0,
        "extends" => 0.8,
        "abstracts" => 0.6,
        "sequence" => 1.0,
        "contradicts" => -0.5,
        _ => 1.0,
    }
}

const STOP_WORDS: &[&str] = &[
    "the", "a", "an", "is", "are", "was", "were", "be", "been", "being",
    "have", "has", "had", "do", "does", "did", "will", "would", "could",
    "should", "may", "might", "shall", "can", "need", "to", "of", "in",
    "for", "on", "with", "at", "by", "from", "as", "into", "through",
    "during", "before", "after", "above", "below", "between", "and", "but",
    "or", "nor", "not", "so", "yet", "both", "either", "neither", "this",
    "that", "these", "those", "me", "my", "you", "your", "we", "our",
    "what", "how", "why", "when", "where", "which", "who", "its", "it",
    "them", "their", "then", "than", "about", "just", "also", "some",
    "like", "get", "make", "use", "try", "tell", "show", "give",
];

// ── Migration ──

/// Idempotent schema migration v11: adds neural tables and columns.
/// Safe to call multiple times.
pub fn migrate_v11(conn: &Connection) -> Result<()> {
    let current_version: i32 = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    if current_version >= 11 {
        return Ok(());
    }

    // Add columns to turns (idempotent via try)
    let alter_stmts = [
        "ALTER TABLE turns ADD COLUMN activation REAL DEFAULT 1.0",
        "ALTER TABLE turns ADD COLUMN recall_count INTEGER DEFAULT 0",
        "ALTER TABLE turns ADD COLUMN last_recalled TEXT",
    ];
    for stmt in &alter_stmts {
        // Ignore "duplicate column" errors
        let _ = conn.execute(stmt, []);
    }

    // Add columns to routing_history (idempotent via try)
    let routing_alters = [
        "ALTER TABLE routing_history ADD COLUMN activation REAL DEFAULT 1.0",
        "ALTER TABLE routing_history ADD COLUMN recall_count INTEGER DEFAULT 0",
    ];
    for stmt in &routing_alters {
        let _ = conn.execute(stmt, []);
    }

    // Neural connections table
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS neural_connections (
            source_id INTEGER NOT NULL,
            target_id INTEGER NOT NULL,
            weight REAL DEFAULT 0.1,
            type TEXT DEFAULT 'co_occurred',
            sign REAL DEFAULT 1.0,
            reinforcements INTEGER DEFAULT 1,
            last_fired TEXT DEFAULT '',
            UNIQUE(source_id, target_id)
        );

        CREATE TABLE IF NOT EXISTS neural_activations (
            turn_id INTEGER NOT NULL,
            session TEXT NOT NULL,
            level REAL DEFAULT 1.0,
            activated_at TEXT DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS neural_meta_parameters (
            key TEXT PRIMARY KEY,
            value REAL NOT NULL,
            description TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_neural_conn_source ON neural_connections(source_id);
        CREATE INDEX IF NOT EXISTS idx_neural_conn_target ON neural_connections(target_id);
        CREATE INDEX IF NOT EXISTS idx_neural_act_turn ON neural_activations(turn_id);
        CREATE INDEX IF NOT EXISTS idx_neural_act_session ON neural_activations(session);
    "#,
    )?;

    // Seed 12 meta-parameters
    let defaults: &[(&str, f64, &str)] = &[
        ("hebbian_increment", 0.05, "LTP weight increase per co-firing"),
        ("ltd_decrement", 0.02, "LTD weight decrease for non-co-firing"),
        ("decay_factor", 0.9, "Activation decay multiplier for stale turns"),
        ("consolidation_boost", 1.05, "Weight boost for strong recent connections"),
        ("spread_iterations", 5.0, "Max spreading activation iterations"),
        ("spread_decay", 0.15, "Per-iteration activation leak"),
        ("spread_inhibition", 0.1, "Global lateral inhibition factor"),
        ("temperature", 1.0, "Boltzmann sampling temperature"),
        ("max_keywords", 8.0, "Max unigram keywords extracted from query"),
        ("seed_limit", 20.0, "Max seed turns from keyword search"),
        ("prune_threshold", 0.05, "Connection weight below which pruning occurs"),
        ("decay_days", 7.0, "Days of inactivity before decay applies"),
    ];

    for (key, value, desc) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO neural_meta_parameters (key, value, description) VALUES (?1, ?2, ?3)",
            params![key, value, desc],
        )?;
    }

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![11, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

// ── Meta-Parameters ──

/// Read a meta-parameter from DB, returning default if not found.
pub fn get_meta_param(conn: &Connection, key: &str, default: f64) -> f64 {
    conn.query_row(
        "SELECT value FROM neural_meta_parameters WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .unwrap_or(default)
}

// ── Keyword Extraction ──

/// Extract unigrams and bigrams from text (Shannon: preserve relational structure).
fn extract_keywords(text: &str) -> (Vec<String>, Vec<String>) {
    let stop: HashSet<&str> = STOP_WORDS.iter().copied().collect();

    let words: Vec<String> = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .filter(|w| w.len() > 2 && !stop.contains(w))
        .map(|s| s.to_string())
        .collect();

    let unigrams: Vec<String> = words.iter().take(8).cloned().collect();

    let mut bigrams = Vec::new();
    for i in 0..words.len().saturating_sub(1) {
        if bigrams.len() >= 4 {
            break;
        }
        bigrams.push(format!("{} {}", words[i], words[i + 1]));
    }

    (unigrams, bigrams)
}

// ── Math Helpers ──

/// Sigmoid activation function (bounds to [0,1])
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Shannon entropy of a distribution
fn shannon_entropy(values: &[f64]) -> f64 {
    let total: f64 = values.iter().sum();
    if total == 0.0 {
        return 0.0;
    }
    values.iter().fold(0.0, |h, &v| {
        let p = v / total;
        if p > 0.0 {
            h - p * p.log2()
        } else {
            h
        }
    })
}

/// Gini coefficient measuring inequality in a distribution
fn gini_coefficient(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len() as f64;
    let total: f64 = sorted.iter().sum();
    if total == 0.0 {
        return 0.0;
    }
    let numerator: f64 = sorted
        .iter()
        .enumerate()
        .map(|(i, &v)| (2.0 * (i as f64 + 1.0) - n - 1.0) * v)
        .sum();
    numerator / (n * total)
}

// ── Internal Seed Type ──

#[allow(dead_code)]
struct SeedTurn {
    id: i64,
    prompt: String,
    response: String,
    domain: String,
    activation: f64,
    recall_count: i64,
    total_activation: f64,
}

// ── Boltzmann Sampling ──

/// Temperature-controlled sampling (Sejnowski).
/// Low temp -> deterministic (exploitation). High temp -> random (exploration).
fn boltzmann_sample(items: &mut [SeedTurn], k: usize, temperature: f64) -> Vec<usize> {
    if temperature <= 0.01 || items.len() <= k {
        // Deterministic: sort by activation descending, take top k
        let mut indices: Vec<usize> = (0..items.len()).collect();
        indices.sort_by(|&a, &b| {
            items[b]
                .total_activation
                .partial_cmp(&items[a].total_activation)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        indices.truncate(k);
        return indices;
    }

    let mut rng = rand::thread_rng();
    let mut selected = Vec::with_capacity(k);
    let mut remaining: Vec<usize> = (0..items.len()).collect();

    for _ in 0..k {
        if remaining.is_empty() {
            break;
        }

        let max_act = remaining
            .iter()
            .map(|&i| items[i].total_activation)
            .fold(f64::NEG_INFINITY, f64::max);

        let exps: Vec<f64> = remaining
            .iter()
            .map(|&i| ((items[i].total_activation - max_act) / temperature).exp())
            .collect();
        let sum_exp: f64 = exps.iter().sum();
        let probs: Vec<f64> = exps.iter().map(|e| e / sum_exp).collect();

        let mut r: f64 = rng.gen();
        let mut idx = 0;
        for (j, &p) in probs.iter().enumerate() {
            r -= p;
            if r <= 0.0 {
                idx = j;
                break;
            }
        }

        selected.push(remaining[idx]);
        remaining.swap_remove(idx);
    }

    selected
}

// ── Neural Recall (Forward Pass) ──

/// Forward pass: keyword seeds -> iterative spreading activation -> Boltzmann sampling.
///
/// Operates on ST's `turns` table (turns ARE the learnings here).
/// Uses `user_prompt` and `model_response` as the content to search through,
/// and the `mind_id` field as the domain.
pub fn neural_recall(
    conn: &Connection,
    query: &str,
    session_id: &str,
    limit: usize,
    temperature: f64,
) -> Result<Vec<RecalledTurn>> {
    let (unigrams, bigrams) = extract_keywords(query);
    if unigrams.is_empty() {
        return Ok(Vec::new());
    }

    // Read meta-parameters
    let max_iterations = get_meta_param(conn, "spread_iterations", 5.0).round() as usize;
    let spread_decay = get_meta_param(conn, "spread_decay", 0.15);
    let spread_inhibition = get_meta_param(conn, "spread_inhibition", 0.1);
    let seed_limit = get_meta_param(conn, "seed_limit", 20.0).round() as i64;

    // 1. Seed: keyword LIKE query on turns
    let mut conditions = Vec::new();
    for kw in &unigrams {
        conditions.push(format!(
            "(user_prompt LIKE '%{}%' OR model_response LIKE '%{}%' OR COALESCE(mind_id,'') LIKE '%{}%')",
            kw.replace('\'', "''"),
            kw.replace('\'', "''"),
            kw.replace('\'', "''")
        ));
    }
    let unigram_clause = conditions.join(" OR ");

    let bigram_conditions: Vec<String> = bigrams
        .iter()
        .map(|bg| {
            format!(
                "model_response LIKE '%{}%'",
                bg.replace('\'', "''")
            )
        })
        .collect();

    let full_clause = if bigram_conditions.is_empty() {
        unigram_clause
    } else {
        format!("({}) OR ({})", unigram_clause, bigram_conditions.join(" OR "))
    };

    let seed_sql = format!(
        "SELECT CAST(rowid AS INTEGER) as rid, user_prompt, model_response, \
         COALESCE(mind_id, '') as domain, \
         COALESCE(activation, 1.0) as activation, \
         COALESCE(recall_count, 0) as recall_count \
         FROM turns WHERE ({}) \
         ORDER BY COALESCE(activation, 1.0) DESC LIMIT ?1",
        full_clause
    );

    let mut stmt = conn.prepare(&seed_sql)?;
    let seeds: Vec<SeedTurn> = stmt
        .query_map(params![seed_limit], |row| {
            let activation: f64 = row.get(4)?;
            Ok(SeedTurn {
                id: row.get(0)?,
                prompt: row.get(1)?,
                response: row.get(2)?,
                domain: row.get(3)?,
                activation,
                recall_count: row.get(5)?,
                total_activation: activation,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    if seeds.is_empty() {
        return Ok(Vec::new());
    }

    let seed_ids: Vec<i64> = seeds.iter().map(|s| s.id).collect();
    let mut seed_map: HashMap<i64, SeedTurn> = seeds.into_iter().map(|s| (s.id, s)).collect();

    // 2. Get connections from/to seed IDs
    let id_list = seed_ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let conn_sql = format!(
        "SELECT source_id, target_id, weight, COALESCE(type, 'co_occurred') as type \
         FROM neural_connections \
         WHERE source_id IN ({ids}) OR target_id IN ({ids})",
        ids = id_list
    );

    struct ConnEdge {
        source_id: i64,
        target_id: i64,
        weight: f64,
        conn_type: String,
    }

    let mut cstmt = conn.prepare(&conn_sql)?;
    let conns: Vec<ConnEdge> = cstmt
        .query_map([], |row| {
            Ok(ConnEdge {
                source_id: row.get(0)?,
                target_id: row.get(1)?,
                weight: row.get(2)?,
                conn_type: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    drop(cstmt);

    // 3. Fetch connected turns not already in seeds
    let mut connected_ids = HashSet::new();
    for c in &conns {
        if !seed_map.contains_key(&c.target_id) {
            connected_ids.insert(c.target_id);
        }
        if !seed_map.contains_key(&c.source_id) {
            connected_ids.insert(c.source_id);
        }
    }

    if !connected_ids.is_empty() {
        let conn_id_list = connected_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");

        let fetch_sql = format!(
            "SELECT CAST(rowid AS INTEGER) as rid, user_prompt, model_response, \
             COALESCE(mind_id, '') as domain, \
             COALESCE(activation, 1.0) as activation, \
             COALESCE(recall_count, 0) as recall_count \
             FROM turns WHERE rowid IN ({})",
            conn_id_list
        );

        let mut fstmt = conn.prepare(&fetch_sql)?;
        let connected: Vec<SeedTurn> = fstmt
            .query_map([], |row| {
                Ok(SeedTurn {
                    id: row.get(0)?,
                    prompt: row.get(1)?,
                    response: row.get(2)?,
                    domain: row.get(3)?,
                    activation: row.get(4)?,
                    recall_count: row.get(5)?,
                    total_activation: 0.0, // starts at 0 for non-seeds
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        for ct in connected {
            seed_map.insert(ct.id, ct);
        }
    }

    // 4. Iterative spreading activation (Sejnowski: sigmoid + decay + lateral inhibition)
    if !conns.is_empty() {
        for _iter in 0..max_iterations {
            let mut max_delta = 0.0f64;

            let prev: HashMap<i64, f64> = seed_map
                .iter()
                .map(|(&id, s)| (id, s.total_activation))
                .collect();

            // Compute input: leak/decay term
            let mut inputs: HashMap<i64, f64> = seed_map
                .iter()
                .map(|(&id, s)| (id, -spread_decay * s.total_activation))
                .collect();

            // Accumulate weighted inputs from connections (signed)
            for c in &conns {
                let src_act = seed_map.get(&c.source_id).map(|s| s.total_activation);
                let tgt_act = seed_map.get(&c.target_id).map(|s| s.total_activation);

                if let (Some(sa), Some(ta)) = (src_act, tgt_act) {
                    let sign = connection_type_sign(&c.conn_type);
                    let ew = c.weight * sign;
                    *inputs.entry(c.target_id).or_insert(0.0) += ew * sa;
                    *inputs.entry(c.source_id).or_insert(0.0) += ew * ta;
                }
            }

            // Global inhibition: sum of all activations
            let total_act: f64 = seed_map
                .values()
                .map(|s| s.total_activation.max(0.0))
                .sum();

            // Update with sigmoid squashing
            for (id, seed) in seed_map.iter_mut() {
                let raw = inputs.get(id).copied().unwrap_or(0.0) - spread_inhibition * total_act;
                seed.total_activation = sigmoid(raw);
                let delta = (seed.total_activation - prev.get(id).copied().unwrap_or(0.0)).abs();
                if delta > max_delta {
                    max_delta = delta;
                }
            }

            // Convergence check
            if max_delta < 0.01 {
                break;
            }
        }
    }

    // 5. Session recency boost (30% weight)
    {
        let mut act_stmt = conn.prepare(
            "SELECT turn_id, MAX(level) as level FROM neural_activations \
             WHERE session = ?1 GROUP BY turn_id",
        )?;
        let acts: Vec<(i64, f64)> = act_stmt
            .query_map(params![session_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?))
            })?
            .collect::<Result<Vec<_>>>()?;

        for (tid, level) in acts {
            if let Some(entry) = seed_map.get_mut(&tid) {
                entry.total_activation += level * 0.3;
            }
        }
    }

    // 6. Boltzmann sampling + adaptive truncation
    let mut candidates: Vec<SeedTurn> = seed_map
        .into_values()
        .filter(|s| s.total_activation > 0.0)
        .collect();

    let max_sample = (limit + 3).min(candidates.len());
    let sampled_indices = boltzmann_sample(&mut candidates, max_sample, temperature);

    // Sort sampled by activation descending for truncation
    let mut sampled: Vec<&SeedTurn> = sampled_indices.iter().map(|&i| &candidates[i]).collect();
    sampled.sort_by(|a, b| {
        b.total_activation
            .partial_cmp(&a.total_activation)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Adaptive truncation: stop at elbow
    let mut result = Vec::new();
    if !sampled.is_empty() {
        let top_act = sampled[0].total_activation;
        for s in &sampled {
            if result.len() >= limit {
                break;
            }
            if s.total_activation < 0.05 {
                break;
            }
            if s.total_activation < top_act * 0.3 && result.len() >= 2 {
                break;
            }
            result.push(RecalledTurn {
                id: s.id,
                prompt: s.prompt.clone(),
                response: s.response.clone(),
                domain: s.domain.clone(),
                activation: s.total_activation,
                recall_count: s.recall_count,
            });
        }
    }

    // 7. Fire-and-forget: record activations
    let now = Utc::now().to_rfc3339();
    for r in &result {
        let _ = conn.execute(
            "INSERT INTO neural_activations (turn_id, session, level, activated_at) \
             VALUES (?1, ?2, ?3, ?4)",
            params![r.id, session_id, r.activation, now],
        );
    }

    Ok(result)
}

// ── Hebbian Reinforcement (Backward Pass) ──

/// Reinforce recalled turns: update activation, create co-occurrence connections, LTD.
pub fn reinforce(conn: &Connection, recalled_ids: &[i64], domain: &str) -> Result<()> {
    if recalled_ids.is_empty() {
        return Ok(());
    }

    let now = Utc::now().to_rfc3339();
    let hebbian_inc = get_meta_param(conn, "hebbian_increment", 0.05);
    let ltd_dec = get_meta_param(conn, "ltd_decrement", 0.02);

    // 1. Update each recalled turn
    for &id in recalled_ids {
        let _ = conn.execute(
            "UPDATE turns SET \
             recall_count = COALESCE(recall_count, 0) + 1, \
             last_recalled = ?1 \
             WHERE rowid = ?2",
            params![now, id],
        );
    }

    // 2. Hebbian LTP: co-occurred connections between all recalled pairs
    if recalled_ids.len() >= 2 {
        for i in 0..recalled_ids.len() {
            for j in (i + 1)..recalled_ids.len() {
                let src = recalled_ids[i];
                let tgt = recalled_ids[j];
                let sign = connection_type_sign("co_occurred");
                let _ = conn.execute(
                    "INSERT INTO neural_connections (source_id, target_id, weight, type, sign, reinforcements, last_fired) \
                     VALUES (?1, ?2, 0.1, 'co_occurred', ?3, 1, ?4) \
                     ON CONFLICT(source_id, target_id) DO UPDATE SET \
                     weight = MIN(1.0, weight + ?5), \
                     reinforcements = reinforcements + 1, \
                     last_fired = ?4",
                    params![src, tgt, sign, now, hebbian_inc],
                );
            }
        }
    }

    // 3. LTD: weaken connections between recalled and non-recalled neighbors
    let recalled_set = recalled_ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");

    for &id in recalled_ids {
        let ltd_sql = format!(
            "UPDATE neural_connections SET weight = MAX(0.0, weight - ?1) \
             WHERE (source_id = ?2 AND target_id NOT IN ({set})) \
             OR (target_id = ?2 AND source_id NOT IN ({set}))",
            set = recalled_set
        );
        let _ = conn.execute(&ltd_sql, params![ltd_dec, id]);
    }

    // 4. Cross-domain boost: if domain differs from mind_id
    if !domain.is_empty() {
        for &id in recalled_ids {
            // This is a no-op in ST context since turns don't have a separate domain
            // field, but keeping the structure for future use
            let _ = id;
        }
    }

    Ok(())
}

// ── Consolidation (Sleep Cycle) ──

/// Consolidate: decay stale, strengthen strong, recompute, prune weak, LTD decay.
pub fn consolidate(conn: &Connection) -> Result<ConsolidationReport> {
    let mut report = ConsolidationReport {
        decayed: 0,
        strengthened: 0,
        recomputed: 0,
        pruned: 0,
        ltd_decayed: 0,
        activations_cleaned: 0,
        health: NetworkHealth {
            total_turns: 0,
            total_connections: 0,
            domain_entropy: 0.0,
            domain_entropy_max: 0.0,
            activation_gini: 0.0,
            connection_density: 0.0,
        },
    };

    let decay_factor = get_meta_param(conn, "decay_factor", 0.9);
    let consolidation_boost = get_meta_param(conn, "consolidation_boost", 1.05);

    // 1. Decay activation: turns not recalled in 7+ days
    let _ = conn.execute(
        "UPDATE turns SET activation = MAX(0.1, COALESCE(activation, 1.0) * ?1) \
         WHERE last_recalled < datetime('now', '-7 days') \
         OR last_recalled = '' OR last_recalled IS NULL",
        params![decay_factor],
    );
    report.decayed = conn
        .query_row(
            "SELECT COUNT(*) FROM turns WHERE COALESCE(activation, 1.0) < 0.95 AND \
             (last_recalled < datetime('now', '-7 days') OR last_recalled = '' OR last_recalled IS NULL)",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // 2. Consolidation strengthening: boost strong, recently-fired connections
    let _ = conn.execute(
        "UPDATE neural_connections SET weight = MIN(1.0, weight * ?1) \
         WHERE weight > 0.3 AND last_fired > datetime('now', '-7 days')",
        params![consolidation_boost],
    );
    // Also boost activation of well-connected, recently recalled turns
    let _ = conn.execute(
        "UPDATE turns SET activation = MIN(2.0, COALESCE(activation, 1.0) * 1.1) \
         WHERE COALESCE(recall_count, 0) > 3 AND last_recalled > datetime('now', '-7 days')",
        [],
    );
    report.strengthened = conn
        .query_row(
            "SELECT COUNT(*) FROM neural_connections \
             WHERE weight > 0.3 AND last_fired > datetime('now', '-7 days')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // 3. Recompute connectivity dimension (count of connections per turn)
    // This is informational — we store it in the report but don't write back
    // since turns don't have a d_connectivity column in ST
    report.recomputed = conn
        .query_row(
            "SELECT COUNT(DISTINCT source_id) + COUNT(DISTINCT target_id) \
             FROM neural_connections",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // 4. Prune weak connections (weight < 0.05, not fired in 30 days)
    report.pruned = conn
        .query_row(
            "SELECT COUNT(*) FROM neural_connections WHERE weight < 0.05 AND \
             (last_fired < datetime('now', '-30 days') OR last_fired = '')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let _ = conn.execute(
        "DELETE FROM neural_connections WHERE weight < 0.05 AND \
         (last_fired < datetime('now', '-30 days') OR last_fired = '')",
        [],
    );

    // 5. LTD decay for unfired connections (Kandel: gradual weakening, 14+ days)
    report.ltd_decayed = conn
        .query_row(
            "SELECT COUNT(*) FROM neural_connections \
             WHERE last_fired < datetime('now', '-14 days') AND weight > 0.05",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let _ = conn.execute(
        "UPDATE neural_connections SET weight = MAX(0.01, weight * 0.9) \
         WHERE last_fired < datetime('now', '-14 days') AND weight > 0.05",
        [],
    );

    // 6. Clean old activations (> 30 days)
    report.activations_cleaned = conn
        .query_row(
            "SELECT COUNT(*) FROM neural_activations \
             WHERE activated_at < datetime('now', '-30 days')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let _ = conn.execute(
        "DELETE FROM neural_activations WHERE activated_at < datetime('now', '-30 days')",
        [],
    );

    // 7. Compute network health
    report.health = compute_network_health(conn)?;

    Ok(report)
}

// ── Network Health ──

/// Compute information-theoretic health of the neural network.
pub fn compute_network_health(conn: &Connection) -> Result<NetworkHealth> {
    let n: i32 = conn
        .query_row("SELECT COUNT(*) FROM turns", [], |row| row.get(0))
        .unwrap_or(0);

    let e: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM neural_connections",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // Domain entropy: distribution of turns across mind_id values
    let mut domain_entropy = 0.0;
    let mut domain_entropy_max = 0.0;
    {
        let mut stmt = conn.prepare(
            "SELECT COALESCE(mind_id, 'unknown'), COUNT(*) as c FROM turns GROUP BY mind_id",
        )?;
        let counts: Vec<f64> = stmt
            .query_map([], |row| row.get::<_, i64>(1).map(|c| c as f64))?
            .collect::<Result<Vec<_>>>()?;

        if !counts.is_empty() {
            domain_entropy = shannon_entropy(&counts);
            domain_entropy_max = (counts.len() as f64).log2();
        }
    }

    // Activation Gini: is a small clique dominating recall?
    let mut activation_gini = 0.0;
    {
        let mut stmt = conn.prepare(
            "SELECT COALESCE(activation, 1.0) FROM turns",
        )?;
        let activations: Vec<f64> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>>>()?;

        if !activations.is_empty() {
            activation_gini = gini_coefficient(&activations);
        }
    }

    // Connection density
    let max_edges = (n as f64) * (n as f64 - 1.0) / 2.0;
    let connection_density = if max_edges > 0.0 {
        e as f64 / max_edges
    } else {
        0.0
    };

    Ok(NetworkHealth {
        total_turns: n,
        total_connections: e,
        domain_entropy,
        domain_entropy_max,
        activation_gini,
        connection_density,
    })
}

// ── Connection Management ──

/// Get all connections for a turn (both directions).
pub fn get_connections(conn: &Connection, id: i64) -> Result<Vec<NeuralConnection>> {
    let mut stmt = conn.prepare(
        "SELECT source_id, target_id, weight, COALESCE(type, 'co_occurred') as type, \
         COALESCE(sign, 1.0) as sign, COALESCE(reinforcements, 1) as reinforcements \
         FROM neural_connections \
         WHERE source_id = ?1 OR target_id = ?1 \
         ORDER BY weight DESC",
    )?;

    let conns = stmt
        .query_map(params![id], |row| {
            Ok(NeuralConnection {
                source_id: row.get(0)?,
                target_id: row.get(1)?,
                weight: row.get(2)?,
                conn_type: row.get(3)?,
                sign: row.get(4)?,
                reinforcements: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(conns)
}

/// Create or strengthen a connection between two turns.
pub fn create_connection(
    conn: &Connection,
    src: i64,
    tgt: i64,
    conn_type: &str,
    weight: f64,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let sign = connection_type_sign(conn_type);

    conn.execute(
        "INSERT INTO neural_connections (source_id, target_id, weight, type, sign, reinforcements, last_fired) \
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6) \
         ON CONFLICT(source_id, target_id) DO UPDATE SET \
         weight = MIN(1.0, weight + ?7), \
         type = ?4, \
         sign = ?5, \
         reinforcements = reinforcements + 1, \
         last_fired = ?6",
        params![src, tgt, weight, conn_type, sign, now, weight * 0.5],
    )?;

    Ok(())
}
