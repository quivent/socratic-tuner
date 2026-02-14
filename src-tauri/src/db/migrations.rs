//! Database schema migrations
//!
//! Version-tracked schema migrations for the experiment database.

use chrono::Utc;
use rusqlite::{params, Connection, Result};

/// Current schema version
/// Used for external version queries and documentation; migrations check versions individually
#[allow(dead_code)]
pub const SCHEMA_VERSION: i32 = 10;

/// Initialize schema with version tracking and run migrations
pub fn init_schema(conn: &Connection) -> Result<()> {
    // Create schema_version table first
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );
    "#,
    )?;

    // Check current version
    let current_version: i32 = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    // Apply migrations in order
    if current_version < 1 {
        migrate_v1(conn)?;
    }
    if current_version < 2 {
        migrate_v2(conn)?;
    }
    if current_version < 3 {
        migrate_v3(conn)?;
    }
    if current_version < 4 {
        migrate_v4(conn)?;
    }
    if current_version < 5 {
        migrate_v5(conn)?;
    }
    if current_version < 6 {
        migrate_v6(conn)?;
    }
    if current_version < 7 {
        migrate_v7(conn)?;
    }
    if current_version < 8 {
        migrate_v8(conn)?;
    }
    if current_version < 9 {
        migrate_v9(conn)?;
    }
    if current_version < 10 {
        migrate_v10(conn)?;
    }

    Ok(())
}

/// Initial schema creation (v1)
fn migrate_v1(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS experiments (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            experiment_type TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            config TEXT,
            results TEXT
        );

        CREATE TABLE IF NOT EXISTS discourses (
            id TEXT PRIMARY KEY,
            experiment_id TEXT REFERENCES experiments(id),
            name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            total_turns INTEGER DEFAULT 0,
            total_delta REAL DEFAULT 0.0,
            adapter_path TEXT,
            cache_path TEXT
        );

        CREATE TABLE IF NOT EXISTS turns (
            id TEXT PRIMARY KEY,
            discourse_id TEXT NOT NULL REFERENCES discourses(id),
            turn_idx INTEGER NOT NULL,
            user_prompt TEXT,
            model_response TEXT,
            gaba_mean REAL,
            dopamine_peak REAL,
            ne_mean REAL,
            ach_peak REAL,
            glutamate_mean REAL,
            serotonin_score REAL,
            consolidation_weight REAL,
            layer_distribution TEXT,
            delta REAL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS adapters (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL,
            discourse_id TEXT REFERENCES discourses(id),
            parent_id TEXT REFERENCES adapters(id),
            turn_count INTEGER DEFAULT 0,
            total_delta REAL DEFAULT 0.0,
            created_at TEXT NOT NULL,
            notes TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_turns_discourse ON turns(discourse_id);
        CREATE INDEX IF NOT EXISTS idx_discourses_experiment ON discourses(experiment_id);
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![1, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Performance indexes (v2)
fn migrate_v2(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE INDEX IF NOT EXISTS idx_turns_created_at ON turns(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_created_at ON adapters(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_discourse ON adapters(discourse_id);
        CREATE INDEX IF NOT EXISTS idx_experiments_status ON experiments(status);
        CREATE INDEX IF NOT EXISTS idx_turns_discourse_turn ON turns(discourse_id, turn_idx);
        CREATE INDEX IF NOT EXISTS idx_discourses_exp_created ON discourses(experiment_id, created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_parent ON adapters(parent_id) WHERE parent_id IS NOT NULL;
        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![2, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Episodic memory support (v3)
fn migrate_v3(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        ALTER TABLE turns ADD COLUMN quality_score REAL DEFAULT 0.0;
        ALTER TABLE turns ADD COLUMN embedding_computed BOOLEAN DEFAULT 0;

        ALTER TABLE adapters ADD COLUMN before_perplexity REAL;
        ALTER TABLE adapters ADD COLUMN after_perplexity REAL;
        ALTER TABLE adapters ADD COLUMN improvement REAL;
        ALTER TABLE adapters ADD COLUMN training_iterations INTEGER;
        ALTER TABLE adapters ADD COLUMN learning_rate REAL;

        CREATE TABLE IF NOT EXISTS turn_embeddings (
            turn_id TEXT PRIMARY KEY REFERENCES turns(id) ON DELETE CASCADE,
            embedding_layer INTEGER NOT NULL DEFAULT 40,
            embedding_json TEXT NOT NULL,
            dimension INTEGER NOT NULL DEFAULT 4096,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_turns_quality ON turns(quality_score DESC)
            WHERE quality_score > 0.0;
        CREATE INDEX IF NOT EXISTS idx_turn_embeddings_turn ON turn_embeddings(turn_id);
        CREATE INDEX IF NOT EXISTS idx_turn_embeddings_computed ON turns(embedding_computed)
            WHERE embedding_computed = 1;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![3, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind tracking support (v4)
fn migrate_v4(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        ALTER TABLE turns ADD COLUMN mind_id TEXT;
        ALTER TABLE turns ADD COLUMN mind_name TEXT;

        CREATE INDEX IF NOT EXISTS idx_turns_mind ON turns(mind_id)
            WHERE mind_id IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_turns_mind_created ON turns(mind_id, created_at DESC)
            WHERE mind_id IS NOT NULL;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![4, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Experiment runs, variants, and results tracking (v5)
///
/// Philosophy: Definitions live in code (experiments.js), instances live in database.
/// This enables: variant tracking, run history, results storage, queryability.
fn migrate_v5(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Experiment runs: each execution of an experiment definition
        CREATE TABLE IF NOT EXISTS experiment_runs (
            id TEXT PRIMARY KEY,
            definition_id TEXT NOT NULL,      -- F1, F2, iter1, etc. (matches experiments.js)
            name TEXT,                         -- Optional human-readable name
            status TEXT NOT NULL DEFAULT 'pending',  -- pending, running, completed, failed, cancelled
            model_id TEXT NOT NULL,            -- 1B, 3B, 70B
            condition TEXT,                    -- which condition of the experiment
            parent_run_id TEXT REFERENCES experiment_runs(id),  -- For variant lineage
            discourse_id TEXT REFERENCES discourses(id),        -- Link to discourse if applicable
            started_at TEXT,
            completed_at TEXT,
            created_at TEXT NOT NULL
        );

        -- Run parameters: the specific values used for each run
        CREATE TABLE IF NOT EXISTS run_parameters (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id TEXT NOT NULL REFERENCES experiment_runs(id) ON DELETE CASCADE,
            param_name TEXT NOT NULL,          -- learning_rate, consolidation_timing, gaba_threshold, etc.
            param_value TEXT NOT NULL,         -- Stored as text, parsed by consumer
            param_type TEXT DEFAULT 'string',  -- string, number, boolean, json
            is_default BOOLEAN DEFAULT 1,      -- Was this the default value or overridden?
            UNIQUE(run_id, param_name)
        );

        -- Run results: structured outcomes from each run
        CREATE TABLE IF NOT EXISTS run_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id TEXT NOT NULL REFERENCES experiment_runs(id) ON DELETE CASCADE,
            metric_name TEXT NOT NULL,         -- recall, p_value, correlation, effect_size, etc.
            metric_value REAL,                 -- Numeric value
            metric_json TEXT,                  -- Complex values (arrays, objects)
            condition TEXT,                    -- Which condition this result is for
            is_primary BOOLEAN DEFAULT 0,      -- Is this a primary outcome metric?
            created_at TEXT NOT NULL
        );

        -- Run comparisons: link related runs for A/B analysis
        CREATE TABLE IF NOT EXISTS run_comparisons (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            comparison_type TEXT NOT NULL,     -- falsification, a_b, multivariate
            definition_id TEXT NOT NULL,       -- Which experiment definition
            baseline_run_id TEXT REFERENCES experiment_runs(id),
            treatment_run_ids TEXT NOT NULL,   -- JSON array of run IDs
            conclusion TEXT,                   -- pass, fail, inconclusive
            notes TEXT,
            created_at TEXT NOT NULL
        );

        -- Indexes for common queries
        CREATE INDEX IF NOT EXISTS idx_runs_definition ON experiment_runs(definition_id);
        CREATE INDEX IF NOT EXISTS idx_runs_status ON experiment_runs(status);
        CREATE INDEX IF NOT EXISTS idx_runs_model ON experiment_runs(model_id);
        CREATE INDEX IF NOT EXISTS idx_runs_created ON experiment_runs(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_runs_parent ON experiment_runs(parent_run_id)
            WHERE parent_run_id IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_params_run ON run_parameters(run_id);
        CREATE INDEX IF NOT EXISTS idx_params_name ON run_parameters(param_name);
        CREATE INDEX IF NOT EXISTS idx_results_run ON run_results(run_id);
        CREATE INDEX IF NOT EXISTS idx_results_metric ON run_results(metric_name);
        CREATE INDEX IF NOT EXISTS idx_results_primary ON run_results(is_primary)
            WHERE is_primary = 1;
        CREATE INDEX IF NOT EXISTS idx_comparisons_definition ON run_comparisons(definition_id);

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![5, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind parameter vectors and routing history (v6)
///
/// Stores 32-dimensional parameter vectors for minds, interaction weights between
/// minds, and routing history for learning from dopamine signals and user feedback.
fn migrate_v6(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Mind vectors: 32-dimensional parameter vectors for each mind
        CREATE TABLE IF NOT EXISTS mind_vectors (
            mind_id TEXT PRIMARY KEY,
            vector BLOB NOT NULL,              -- 32 x f32 = 128 bytes, stored as little-endian binary
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        -- Mind interactions: weighted relationships between minds
        CREATE TABLE IF NOT EXISTS mind_interactions (
            mind_a TEXT NOT NULL,
            mind_b TEXT NOT NULL,
            weight REAL NOT NULL,              -- -1.0 to 1.0
            learned BOOLEAN DEFAULT 0,         -- false = preset, true = learned from DA signals
            updated_at TEXT NOT NULL,
            PRIMARY KEY (mind_a, mind_b)
        );

        -- Routing history: tracks routing decisions for learning
        CREATE TABLE IF NOT EXISTS routing_history (
            id TEXT PRIMARY KEY,
            query TEXT NOT NULL,
            query_embedding BLOB,              -- 32 x f32
            selected_minds TEXT NOT NULL,      -- JSON array of mind_ids
            da_signal REAL,                    -- dopamine signal after response
            user_rating INTEGER,               -- 1-5 if explicit
            created_at TEXT NOT NULL
        );

        -- Indexes for efficient queries
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_a ON mind_interactions(mind_a);
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_b ON mind_interactions(mind_b);
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_learned ON mind_interactions(learned);
        CREATE INDEX IF NOT EXISTS idx_routing_history_created ON routing_history(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_routing_history_da ON routing_history(da_signal)
            WHERE da_signal IS NOT NULL;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![6, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind categories for UI grouping (v7)
///
/// Pre-seeded categories with distinct colors for grouping the 64 genius minds
/// into roughly equal distributions in the Minds tab.
fn migrate_v7(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Mind categories: color-coded groups for the Minds tab
        CREATE TABLE IF NOT EXISTS mind_categories (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            color TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        -- Mind-to-category assignments
        CREATE TABLE IF NOT EXISTS mind_category_assignments (
            mind_slug TEXT PRIMARY KEY,
            category_id TEXT NOT NULL REFERENCES mind_categories(id)
        );

        CREATE INDEX IF NOT EXISTS idx_mca_category ON mind_category_assignments(category_id);

        -- Seed 7 categories
        INSERT INTO mind_categories (id, name, color, sort_order) VALUES
            ('ai-ml',             'AI & Machine Learning',      '#E06C75', 0),
            ('computer-science',  'Computer Science',            '#61AFEF', 1),
            ('physics',           'Physics',                     '#C678DD', 2),
            ('mathematics',       'Mathematics & Logic',         '#E5C07B', 3),
            ('neuroscience',      'Neuroscience & Cognition',    '#56B6C2', 4),
            ('philosophy',        'Philosophy & Psychology',     '#98C379', 5),
            ('engineering',       'Engineering & Design',        '#D19A66', 6);

        -- AI & Machine Learning (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('geoffrey-hinton',   'ai-ml'),
            ('yann-lecun',        'ai-ml'),
            ('yoshua-bengio',     'ai-ml'),
            ('ilya-sutskever',    'ai-ml'),
            ('andrej-karpathy',   'ai-ml'),
            ('demis-hassabis',    'ai-ml'),
            ('marvin-minsky',     'ai-ml'),
            ('seymour-papert',    'ai-ml'),
            ('herbert-simon',     'ai-ml');

        -- Computer Science (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('alan-turing',       'computer-science'),
            ('claude-shannon',    'computer-science'),
            ('john-von-neumann',  'computer-science'),
            ('donald-knuth',      'computer-science'),
            ('ken-thompson',      'computer-science'),
            ('dennis-ritchie',    'computer-science'),
            ('linus-torvalds',    'computer-science'),
            ('edsger-dijkstra',   'computer-science'),
            ('ada-lovelace',      'computer-science');

        -- Physics (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('richard-feynman',   'physics'),
            ('albert-einstein',   'physics'),
            ('niels-bohr',        'physics'),
            ('werner-heisenberg', 'physics'),
            ('paul-dirac',        'physics'),
            ('john-wheeler',      'physics'),
            ('murray-gell-mann',  'physics'),
            ('stephen-wolfram',   'physics'),
            ('carl-sagan',        'physics');

        -- Mathematics & Logic (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('kurt-godel',        'mathematics'),
            ('terence-tao',       'mathematics'),
            ('john-nash',         'mathematics'),
            ('norbert-wiener',    'mathematics'),
            ('warren-mcculloch',  'mathematics'),
            ('barbara-liskov',    'mathematics'),
            ('grace-hopper',      'mathematics'),
            ('alan-kay',          'mathematics'),
            ('edward-tufte',      'mathematics');

        -- Neuroscience & Cognition (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('david-marr',            'neuroscience'),
            ('karl-friston',          'neuroscience'),
            ('terrence-sejnowski',    'neuroscience'),
            ('michael-gazzaniga',     'neuroscience'),
            ('antonio-damasio',       'neuroscience'),
            ('eric-kandel',           'neuroscience'),
            ('francis-crick',         'neuroscience'),
            ('sydney-brenner',        'neuroscience'),
            ('douglas-hofstadter',    'neuroscience');

        -- Philosophy & Psychology (10)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('daniel-dennett',        'philosophy'),
            ('david-chalmers',        'philosophy'),
            ('thomas-kuhn',           'philosophy'),
            ('karl-popper',           'philosophy'),
            ('bf-skinner',            'philosophy'),
            ('daniel-kahneman',       'philosophy'),
            ('amos-tversky',          'philosophy'),
            ('neil-degrasse-tyson',    'philosophy'),
            ('steven-pinker',         'philosophy'),
            ('christopher-alexander', 'philosophy');

        -- Engineering & Design (9)
        INSERT INTO mind_category_assignments (mind_slug, category_id) VALUES
            ('nikola-tesla',          'engineering'),
            ('buckminster-fuller',    'engineering'),
            ('jeff-dean',             'engineering'),
            ('chris-lattner',         'engineering'),
            ('john-carmack',          'engineering'),
            ('fabrice-bellard',       'engineering'),
            ('george-hotz',           'engineering'),
            ('charles-darwin',        'engineering'),
            ('donald-norman',         'engineering');

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![7, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind sub-specialties with per-mind scores (v8)
///
/// Each category has 5 sub-specialties. Each mind is scored 0.0-1.0 on each
/// specialty in its category. Displayed as progress bars in the Minds tab.
fn migrate_v8(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Sub-specialties within categories
        CREATE TABLE IF NOT EXISTS mind_sub_specialties (
            id TEXT PRIMARY KEY,
            category_id TEXT NOT NULL REFERENCES mind_categories(id),
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        -- Per-mind scores on sub-specialties
        CREATE TABLE IF NOT EXISTS mind_specialty_scores (
            mind_slug TEXT NOT NULL,
            specialty_id TEXT NOT NULL REFERENCES mind_sub_specialties(id),
            score REAL NOT NULL DEFAULT 0.0,
            PRIMARY KEY (mind_slug, specialty_id)
        );

        CREATE INDEX IF NOT EXISTS idx_mss_category ON mind_sub_specialties(category_id);
        CREATE INDEX IF NOT EXISTS idx_mscore_mind ON mind_specialty_scores(mind_slug);
        CREATE INDEX IF NOT EXISTS idx_mscore_spec ON mind_specialty_scores(specialty_id);

        -- ===== AI & Machine Learning =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('neural-arch',           'ai-ml', 'Neural Architecture',     'Deep network design and training mechanisms',            0),
            ('learning-theory',       'ai-ml', 'Learning Theory',         'Fundamental principles of machine and human learning',   1),
            ('reinforcement-learning','ai-ml', 'Reinforcement Learning',  'Sequential decision-making and game-playing systems',    2),
            ('symbolic-ai',           'ai-ml', 'Symbolic AI',             'Logic-based reasoning and knowledge representation',     3),
            ('vision-perception',     'ai-ml', 'Vision & Perception',     'Visual understanding and image processing systems',      4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('geoffrey-hinton','neural-arch',0.98),('geoffrey-hinton','learning-theory',0.92),('geoffrey-hinton','reinforcement-learning',0.35),('geoffrey-hinton','symbolic-ai',0.15),('geoffrey-hinton','vision-perception',0.75),
            ('yann-lecun','neural-arch',0.95),('yann-lecun','learning-theory',0.85),('yann-lecun','reinforcement-learning',0.40),('yann-lecun','symbolic-ai',0.20),('yann-lecun','vision-perception',0.98),
            ('yoshua-bengio','neural-arch',0.94),('yoshua-bengio','learning-theory',0.90),('yoshua-bengio','reinforcement-learning',0.45),('yoshua-bengio','symbolic-ai',0.25),('yoshua-bengio','vision-perception',0.65),
            ('ilya-sutskever','neural-arch',0.96),('ilya-sutskever','learning-theory',0.88),('ilya-sutskever','reinforcement-learning',0.50),('ilya-sutskever','symbolic-ai',0.10),('ilya-sutskever','vision-perception',0.82),
            ('andrej-karpathy','neural-arch',0.85),('andrej-karpathy','learning-theory',0.75),('andrej-karpathy','reinforcement-learning',0.60),('andrej-karpathy','symbolic-ai',0.15),('andrej-karpathy','vision-perception',0.90),
            ('demis-hassabis','neural-arch',0.75),('demis-hassabis','learning-theory',0.80),('demis-hassabis','reinforcement-learning',0.98),('demis-hassabis','symbolic-ai',0.30),('demis-hassabis','vision-perception',0.50),
            ('marvin-minsky','neural-arch',0.40),('marvin-minsky','learning-theory',0.85),('marvin-minsky','reinforcement-learning',0.25),('marvin-minsky','symbolic-ai',0.95),('marvin-minsky','vision-perception',0.60),
            ('seymour-papert','neural-arch',0.35),('seymour-papert','learning-theory',0.92),('seymour-papert','reinforcement-learning',0.20),('seymour-papert','symbolic-ai',0.70),('seymour-papert','vision-perception',0.45),
            ('herbert-simon','neural-arch',0.25),('herbert-simon','learning-theory',0.88),('herbert-simon','reinforcement-learning',0.30),('herbert-simon','symbolic-ai',0.98),('herbert-simon','vision-perception',0.35);

        -- ===== Computer Science =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('theoretical-foundations','computer-science', 'Theoretical Foundations','Computability, complexity, and mathematical theory',   0),
            ('systems-programming',   'computer-science', 'Systems Programming',    'Operating systems, compilers, and low-level software', 1),
            ('algorithms-analysis',   'computer-science', 'Algorithms & Analysis',  'Algorithm design, optimization, and complexity',       2),
            ('hardware-architecture', 'computer-science', 'Hardware Architecture',  'Computer design and hardware-software interface',      3),
            ('information-theory',    'computer-science', 'Information Theory',     'Communication, entropy, and signal processing',        4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('alan-turing','theoretical-foundations',1.0),('alan-turing','systems-programming',0.3),('alan-turing','algorithms-analysis',0.7),('alan-turing','hardware-architecture',0.5),('alan-turing','information-theory',0.4),
            ('claude-shannon','theoretical-foundations',0.8),('claude-shannon','systems-programming',0.2),('claude-shannon','algorithms-analysis',0.6),('claude-shannon','hardware-architecture',0.7),('claude-shannon','information-theory',1.0),
            ('john-von-neumann','theoretical-foundations',0.9),('john-von-neumann','systems-programming',0.4),('john-von-neumann','algorithms-analysis',0.8),('john-von-neumann','hardware-architecture',1.0),('john-von-neumann','information-theory',0.6),
            ('donald-knuth','theoretical-foundations',0.7),('donald-knuth','systems-programming',0.6),('donald-knuth','algorithms-analysis',1.0),('donald-knuth','hardware-architecture',0.4),('donald-knuth','information-theory',0.3),
            ('ken-thompson','theoretical-foundations',0.5),('ken-thompson','systems-programming',1.0),('ken-thompson','algorithms-analysis',0.6),('ken-thompson','hardware-architecture',0.7),('ken-thompson','information-theory',0.2),
            ('dennis-ritchie','theoretical-foundations',0.6),('dennis-ritchie','systems-programming',1.0),('dennis-ritchie','algorithms-analysis',0.5),('dennis-ritchie','hardware-architecture',0.6),('dennis-ritchie','information-theory',0.2),
            ('linus-torvalds','theoretical-foundations',0.4),('linus-torvalds','systems-programming',0.95),('linus-torvalds','algorithms-analysis',0.5),('linus-torvalds','hardware-architecture',0.8),('linus-torvalds','information-theory',0.1),
            ('edsger-dijkstra','theoretical-foundations',0.95),('edsger-dijkstra','systems-programming',0.5),('edsger-dijkstra','algorithms-analysis',0.95),('edsger-dijkstra','hardware-architecture',0.3),('edsger-dijkstra','information-theory',0.2),
            ('ada-lovelace','theoretical-foundations',0.7),('ada-lovelace','systems-programming',0.1),('ada-lovelace','algorithms-analysis',0.8),('ada-lovelace','hardware-architecture',0.4),('ada-lovelace','information-theory',0.1);

        -- ===== Physics =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('quantum-formalism',      'physics', 'Quantum Formalism',       'Mathematical frameworks for quantum mechanics',   0),
            ('relativity-gravity',     'physics', 'Relativity & Gravity',    'Spacetime geometry and gravitational physics',    1),
            ('particle-physics',       'physics', 'Particle Physics',        'Elementary particles and fundamental interactions',2),
            ('computational-physics',  'physics', 'Computational Physics',   'Algorithmic and discrete models of nature',       3),
            ('cosmology-astrophysics', 'physics', 'Cosmology & Astrophysics','Universe structure and celestial phenomena',      4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('richard-feynman','quantum-formalism',0.95),('richard-feynman','relativity-gravity',0.70),('richard-feynman','particle-physics',0.85),('richard-feynman','computational-physics',0.75),('richard-feynman','cosmology-astrophysics',0.50),
            ('albert-einstein','quantum-formalism',0.75),('albert-einstein','relativity-gravity',1.00),('albert-einstein','particle-physics',0.55),('albert-einstein','computational-physics',0.40),('albert-einstein','cosmology-astrophysics',0.80),
            ('niels-bohr','quantum-formalism',0.90),('niels-bohr','relativity-gravity',0.45),('niels-bohr','particle-physics',0.70),('niels-bohr','computational-physics',0.35),('niels-bohr','cosmology-astrophysics',0.40),
            ('werner-heisenberg','quantum-formalism',0.95),('werner-heisenberg','relativity-gravity',0.50),('werner-heisenberg','particle-physics',0.80),('werner-heisenberg','computational-physics',0.40),('werner-heisenberg','cosmology-astrophysics',0.35),
            ('paul-dirac','quantum-formalism',1.00),('paul-dirac','relativity-gravity',0.75),('paul-dirac','particle-physics',0.90),('paul-dirac','computational-physics',0.50),('paul-dirac','cosmology-astrophysics',0.45),
            ('john-wheeler','quantum-formalism',0.85),('john-wheeler','relativity-gravity',0.95),('john-wheeler','particle-physics',0.70),('john-wheeler','computational-physics',0.60),('john-wheeler','cosmology-astrophysics',0.75),
            ('murray-gell-mann','quantum-formalism',0.80),('murray-gell-mann','relativity-gravity',0.55),('murray-gell-mann','particle-physics',1.00),('murray-gell-mann','computational-physics',0.65),('murray-gell-mann','cosmology-astrophysics',0.50),
            ('stephen-wolfram','quantum-formalism',0.60),('stephen-wolfram','relativity-gravity',0.55),('stephen-wolfram','particle-physics',0.65),('stephen-wolfram','computational-physics',1.00),('stephen-wolfram','cosmology-astrophysics',0.60),
            ('carl-sagan','quantum-formalism',0.45),('carl-sagan','relativity-gravity',0.60),('carl-sagan','particle-physics',0.50),('carl-sagan','computational-physics',0.45),('carl-sagan','cosmology-astrophysics',0.95);

        -- ===== Mathematics & Logic =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('formal-systems',       'mathematics', 'Formal Systems',       'Foundations, proof theory, mathematical logic',           0),
            ('pure-mathematics',     'mathematics', 'Pure Mathematics',     'Analysis, number theory, combinatorics, geometry',        1),
            ('applied-mathematics',  'mathematics', 'Applied Mathematics',  'Game theory, stochastic processes, optimization',         2),
            ('computational-logic',  'mathematics', 'Computational Logic',  'Type systems, compilation, formal verification',          3),
            ('systems-theory',       'mathematics', 'Systems Theory',       'Cybernetics, feedback systems, information architecture', 4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('kurt-godel','formal-systems',1.0),('kurt-godel','pure-mathematics',0.7),('kurt-godel','applied-mathematics',0.3),('kurt-godel','computational-logic',0.6),('kurt-godel','systems-theory',0.2),
            ('terence-tao','formal-systems',0.6),('terence-tao','pure-mathematics',1.0),('terence-tao','applied-mathematics',0.7),('terence-tao','computational-logic',0.4),('terence-tao','systems-theory',0.3),
            ('john-nash','formal-systems',0.5),('john-nash','pure-mathematics',0.8),('john-nash','applied-mathematics',0.95),('john-nash','computational-logic',0.2),('john-nash','systems-theory',0.4),
            ('norbert-wiener','formal-systems',0.4),('norbert-wiener','pure-mathematics',0.7),('norbert-wiener','applied-mathematics',0.9),('norbert-wiener','computational-logic',0.3),('norbert-wiener','systems-theory',0.95),
            ('warren-mcculloch','formal-systems',0.7),('warren-mcculloch','pure-mathematics',0.5),('warren-mcculloch','applied-mathematics',0.6),('warren-mcculloch','computational-logic',0.75),('warren-mcculloch','systems-theory',0.85),
            ('barbara-liskov','formal-systems',0.65),('barbara-liskov','pure-mathematics',0.4),('barbara-liskov','applied-mathematics',0.35),('barbara-liskov','computational-logic',0.95),('barbara-liskov','systems-theory',0.5),
            ('grace-hopper','formal-systems',0.5),('grace-hopper','pure-mathematics',0.6),('grace-hopper','applied-mathematics',0.55),('grace-hopper','computational-logic',0.9),('grace-hopper','systems-theory',0.4),
            ('alan-kay','formal-systems',0.55),('alan-kay','pure-mathematics',0.45),('alan-kay','applied-mathematics',0.4),('alan-kay','computational-logic',0.75),('alan-kay','systems-theory',0.85),
            ('edward-tufte','formal-systems',0.3),('edward-tufte','pure-mathematics',0.5),('edward-tufte','applied-mathematics',0.6),('edward-tufte','computational-logic',0.25),('edward-tufte','systems-theory',0.7);

        -- ===== Neuroscience & Cognition =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('computational-neuro',     'neuroscience', 'Computational Theory',     'Mathematical models of neural computation',             0),
            ('molecular-synaptic',      'neuroscience', 'Molecular/Synaptic',       'Cellular mechanisms of learning and memory',            1),
            ('systems-integration',     'neuroscience', 'Systems Integration',      'How brain regions coordinate complex functions',        2),
            ('consciousness-self',      'neuroscience', 'Consciousness/Self',       'Neural basis of awareness and experience',              3),
            ('hierarchical-emergence',  'neuroscience', 'Hierarchical Emergence',   'High-level cognition from neural substrate',            4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('david-marr','computational-neuro',0.95),('david-marr','molecular-synaptic',0.2),('david-marr','systems-integration',0.75),('david-marr','consciousness-self',0.3),('david-marr','hierarchical-emergence',0.85),
            ('karl-friston','computational-neuro',0.9),('karl-friston','molecular-synaptic',0.4),('karl-friston','systems-integration',0.85),('karl-friston','consciousness-self',0.7),('karl-friston','hierarchical-emergence',0.8),
            ('terrence-sejnowski','computational-neuro',0.85),('terrence-sejnowski','molecular-synaptic',0.7),('terrence-sejnowski','systems-integration',0.75),('terrence-sejnowski','consciousness-self',0.5),('terrence-sejnowski','hierarchical-emergence',0.7),
            ('michael-gazzaniga','computational-neuro',0.4),('michael-gazzaniga','molecular-synaptic',0.3),('michael-gazzaniga','systems-integration',0.9),('michael-gazzaniga','consciousness-self',0.85),('michael-gazzaniga','hierarchical-emergence',0.65),
            ('antonio-damasio','computational-neuro',0.3),('antonio-damasio','molecular-synaptic',0.4),('antonio-damasio','systems-integration',0.8),('antonio-damasio','consciousness-self',0.95),('antonio-damasio','hierarchical-emergence',0.75),
            ('eric-kandel','computational-neuro',0.5),('eric-kandel','molecular-synaptic',0.95),('eric-kandel','systems-integration',0.6),('eric-kandel','consciousness-self',0.4),('eric-kandel','hierarchical-emergence',0.55),
            ('francis-crick','computational-neuro',0.6),('francis-crick','molecular-synaptic',0.7),('francis-crick','systems-integration',0.7),('francis-crick','consciousness-self',0.9),('francis-crick','hierarchical-emergence',0.75),
            ('sydney-brenner','computational-neuro',0.4),('sydney-brenner','molecular-synaptic',0.85),('sydney-brenner','systems-integration',0.8),('sydney-brenner','consciousness-self',0.35),('sydney-brenner','hierarchical-emergence',0.6),
            ('douglas-hofstadter','computational-neuro',0.75),('douglas-hofstadter','molecular-synaptic',0.15),('douglas-hofstadter','systems-integration',0.5),('douglas-hofstadter','consciousness-self',0.9),('douglas-hofstadter','hierarchical-emergence',0.95);

        -- ===== Philosophy & Psychology =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('consciousness-mind',     'philosophy', 'Consciousness Theory',   'Nature of mind, qualia, and subjective experience',  0),
            ('scientific-method',      'philosophy', 'Scientific Method',      'Epistemology, falsification, and paradigm shifts',    1),
            ('behavioral-cognition',   'philosophy', 'Behavioral Science',     'Learning, conditioning, and cognitive biases',        2),
            ('evolutionary-psychology','philosophy', 'Evolutionary Psychology','Adaptation, cognition evolution, and human nature',   3),
            ('design-patterns',        'philosophy', 'Design Patterns',        'Systems thinking, pattern languages, and emergence',  4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('daniel-dennett','consciousness-mind',0.95),('daniel-dennett','scientific-method',0.75),('daniel-dennett','behavioral-cognition',0.70),('daniel-dennett','evolutionary-psychology',0.85),('daniel-dennett','design-patterns',0.50),
            ('david-chalmers','consciousness-mind',0.98),('david-chalmers','scientific-method',0.65),('david-chalmers','behavioral-cognition',0.45),('david-chalmers','evolutionary-psychology',0.40),('david-chalmers','design-patterns',0.35),
            ('thomas-kuhn','consciousness-mind',0.30),('thomas-kuhn','scientific-method',0.95),('thomas-kuhn','behavioral-cognition',0.40),('thomas-kuhn','evolutionary-psychology',0.25),('thomas-kuhn','design-patterns',0.55),
            ('karl-popper','consciousness-mind',0.35),('karl-popper','scientific-method',0.98),('karl-popper','behavioral-cognition',0.45),('karl-popper','evolutionary-psychology',0.50),('karl-popper','design-patterns',0.40),
            ('bf-skinner','consciousness-mind',0.25),('bf-skinner','scientific-method',0.70),('bf-skinner','behavioral-cognition',0.98),('bf-skinner','evolutionary-psychology',0.30),('bf-skinner','design-patterns',0.35),
            ('daniel-kahneman','consciousness-mind',0.55),('daniel-kahneman','scientific-method',0.80),('daniel-kahneman','behavioral-cognition',0.95),('daniel-kahneman','evolutionary-psychology',0.65),('daniel-kahneman','design-patterns',0.40),
            ('amos-tversky','consciousness-mind',0.50),('amos-tversky','scientific-method',0.85),('amos-tversky','behavioral-cognition',0.95),('amos-tversky','evolutionary-psychology',0.60),('amos-tversky','design-patterns',0.45),
            ('neil-degrasse-tyson','consciousness-mind',0.40),('neil-degrasse-tyson','scientific-method',0.75),('neil-degrasse-tyson','behavioral-cognition',0.35),('neil-degrasse-tyson','evolutionary-psychology',0.55),('neil-degrasse-tyson','design-patterns',0.30),
            ('steven-pinker','consciousness-mind',0.70),('steven-pinker','scientific-method',0.75),('steven-pinker','behavioral-cognition',0.80),('steven-pinker','evolutionary-psychology',0.95),('steven-pinker','design-patterns',0.45),
            ('christopher-alexander','consciousness-mind',0.45),('christopher-alexander','scientific-method',0.50),('christopher-alexander','behavioral-cognition',0.40),('christopher-alexander','evolutionary-psychology',0.35),('christopher-alexander','design-patterns',0.98);

        -- ===== Engineering & Design =====
        INSERT INTO mind_sub_specialties (id, category_id, name, description, sort_order) VALUES
            ('eng-systems-arch',  'engineering', 'Systems Architecture',     'Designing large-scale interconnected systems',          0),
            ('low-level-opt',     'engineering', 'Low-Level Optimization',   'Hardware interaction and resource efficiency',           1),
            ('eng-theory',        'engineering', 'Theoretical Foundations',  'Mathematical and scientific principles in engineering',  2),
            ('human-interface',   'engineering', 'Human Interface Design',   'User experience and cognitive ergonomics',              3),
            ('paradigm-creation', 'engineering', 'Paradigm Creation',        'Inventing entirely new approaches or technologies',     4);

        INSERT INTO mind_specialty_scores (mind_slug, specialty_id, score) VALUES
            ('nikola-tesla','eng-systems-arch',0.75),('nikola-tesla','low-level-opt',0.85),('nikola-tesla','eng-theory',0.95),('nikola-tesla','human-interface',0.2),('nikola-tesla','paradigm-creation',0.95),
            ('buckminster-fuller','eng-systems-arch',0.9),('buckminster-fuller','low-level-opt',0.65),('buckminster-fuller','eng-theory',0.8),('buckminster-fuller','human-interface',0.6),('buckminster-fuller','paradigm-creation',0.9),
            ('jeff-dean','eng-systems-arch',0.95),('jeff-dean','low-level-opt',0.85),('jeff-dean','eng-theory',0.75),('jeff-dean','human-interface',0.4),('jeff-dean','paradigm-creation',0.7),
            ('chris-lattner','eng-systems-arch',0.8),('chris-lattner','low-level-opt',0.9),('chris-lattner','eng-theory',0.85),('chris-lattner','human-interface',0.7),('chris-lattner','paradigm-creation',0.75),
            ('john-carmack','eng-systems-arch',0.75),('john-carmack','low-level-opt',0.95),('john-carmack','eng-theory',0.85),('john-carmack','human-interface',0.5),('john-carmack','paradigm-creation',0.8),
            ('fabrice-bellard','eng-systems-arch',0.7),('fabrice-bellard','low-level-opt',0.95),('fabrice-bellard','eng-theory',0.9),('fabrice-bellard','human-interface',0.3),('fabrice-bellard','paradigm-creation',0.75),
            ('george-hotz','eng-systems-arch',0.65),('george-hotz','low-level-opt',0.85),('george-hotz','eng-theory',0.65),('george-hotz','human-interface',0.5),('george-hotz','paradigm-creation',0.7),
            ('charles-darwin','eng-systems-arch',0.8),('charles-darwin','low-level-opt',0.3),('charles-darwin','eng-theory',0.9),('charles-darwin','human-interface',0.4),('charles-darwin','paradigm-creation',0.95),
            ('donald-norman','eng-systems-arch',0.6),('donald-norman','low-level-opt',0.2),('donald-norman','eng-theory',0.7),('donald-norman','human-interface',0.95),('donald-norman','paradigm-creation',0.75);

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![8, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Migration v9: Emergent Identity tracking for Strange Loops
fn migrate_v9(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- The 65th Mind: Emergent identity state
        CREATE TABLE IF NOT EXISTS emergent_identity (
            id INTEGER PRIMARY KEY CHECK (id = 1),  -- singleton
            training_progress REAL NOT NULL DEFAULT 0.0,
            total_sessions INTEGER NOT NULL DEFAULT 0,
            active_dimensions INTEGER NOT NULL DEFAULT 0,
            novel_dimensions INTEGER NOT NULL DEFAULT 0,
            cross_talk_score REAL NOT NULL DEFAULT 0.0,
            last_updated TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        -- Emergent specialty scores (what the 65th mind is becoming)
        CREATE TABLE IF NOT EXISTS emergent_specialty_scores (
            specialty_id TEXT NOT NULL REFERENCES mind_sub_specialties(id),
            score REAL NOT NULL DEFAULT 0.0,
            delta REAL NOT NULL DEFAULT 0.0,  -- change since last session
            is_novel INTEGER NOT NULL DEFAULT 0,  -- 1 if this exceeds all 64 minds
            first_emerged_at TEXT,
            last_updated TEXT NOT NULL,
            PRIMARY KEY (specialty_id)
        );

        -- Historical tracking for deltas and progress visualization
        CREATE TABLE IF NOT EXISTS emergent_identity_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_number INTEGER NOT NULL,
            training_progress REAL NOT NULL,
            active_dimensions INTEGER NOT NULL,
            cross_talk_score REAL NOT NULL,
            snapshot_at TEXT NOT NULL
        );

        -- Dimensional activation state (which of 64 dims are "awake")
        CREATE TABLE IF NOT EXISTS emergent_dimensional_state (
            dimension_id TEXT NOT NULL,
            activation REAL NOT NULL DEFAULT 0.0,
            expected_activation REAL NOT NULL DEFAULT 0.0,
            is_surprising INTEGER NOT NULL DEFAULT 0,
            last_updated TEXT NOT NULL,
            PRIMARY KEY (dimension_id)
        );

        -- Frontier zones (high-variance specialties = training opportunity)
        CREATE TABLE IF NOT EXISTS emergent_frontier_zones (
            specialty_id TEXT NOT NULL REFERENCES mind_sub_specialties(id),
            variance REAL NOT NULL DEFAULT 0.0,
            is_frontier INTEGER NOT NULL DEFAULT 0,
            last_calculated TEXT NOT NULL,
            PRIMARY KEY (specialty_id)
        );

        CREATE INDEX IF NOT EXISTS idx_eih_session ON emergent_identity_history(session_number);
        CREATE INDEX IF NOT EXISTS idx_eds_surprising ON emergent_dimensional_state(is_surprising);
        CREATE INDEX IF NOT EXISTS idx_efz_frontier ON emergent_frontier_zones(is_frontier);

        -- Initialize singleton emergent identity
        INSERT OR IGNORE INTO emergent_identity (id, training_progress, total_sessions, active_dimensions, novel_dimensions, cross_talk_score, last_updated, created_at)
        VALUES (1, 0.0, 0, 0, 0, 0.0, datetime('now'), datetime('now'));
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![9, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Epistemological Tensions: cross-evaluation and variance tracking (v10)
///
/// Minds cross-evaluate each other on sub-specialties. Variance in scores
/// reveals frontier zones where knowledge is contested — the most productive
/// areas for Socratic training.
fn migrate_v10(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Cross-evaluations: how each mind scores another on a specialty
        CREATE TABLE IF NOT EXISTS mind_cross_evaluations (
            evaluator_slug TEXT NOT NULL,
            evaluated_slug TEXT NOT NULL,
            specialty_id TEXT NOT NULL,
            score REAL NOT NULL,
            confidence REAL NOT NULL DEFAULT 1.0,
            PRIMARY KEY (evaluator_slug, evaluated_slug, specialty_id)
        );

        -- Specialty variances: aggregated disagreement statistics
        CREATE TABLE IF NOT EXISTS specialty_variances (
            specialty_id TEXT PRIMARY KEY,
            mean_score REAL NOT NULL DEFAULT 0.0,
            variance REAL NOT NULL DEFAULT 0.0,
            min_score REAL NOT NULL DEFAULT 0.0,
            max_score REAL NOT NULL DEFAULT 0.0,
            evaluator_count INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_cross_eval_evaluator ON mind_cross_evaluations(evaluator_slug);
        CREATE INDEX IF NOT EXISTS idx_cross_eval_evaluated ON mind_cross_evaluations(evaluated_slug);
        CREATE INDEX IF NOT EXISTS idx_cross_eval_specialty ON mind_cross_evaluations(specialty_id);
        CREATE INDEX IF NOT EXISTS idx_specialty_var_variance ON specialty_variances(variance DESC);

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![10, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}
