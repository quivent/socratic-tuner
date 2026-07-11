<script>
  /**
   * Workbench — Mission Control.
   *
   * 24-tile grid organized in 6 categories (OBSERVE, ANALYZE, MEASURE, TRAIN, EMERGE, EXPLORE).
   * Each tile fills available space. Click → subscreen with 3 sub-tiles.
   * Esc returns to grid. StatusBar on grid view only.
   */

  import { onMount, onDestroy } from 'svelte';
  import { currentView } from '../lib/stores.js';
  import { MINDS } from '../lib/minds/index.js';
  import {
    ttConnect, ttGetStatus, ttGetSignals, ttGetServerUrl,
    ttSetServerUrl, ttReset, ttSaveSession, ttTrain, ttSteer,
    ttSetThreshold, ttGetDaConfig, ttSetDaConfig, ttPreviewDa, ttRecomputeDa
  } from '../lib/torchTunerApi.js';
  import {
    emergentStats, emergentListConcepts, emergentListDimensions, emergentListSessions,
    emergentNewSession, emergentSessionId, emergentTurnCount, emergentSetLearningRate,
    emergentSetExplorationRate, emergentSave, emergentReplay, emergentReset, emergentPrune,
    emergentOrthogonalize, emergentSteer, emergentGetSteeringVector, emergentGetDimensionVectors,
    emergentGetConnectionWeights,
    geniusStats, geniusGetDimensions, geniusGetMinds, geniusQuery, geniusGetCategories,
    calAllSummaries, calReadinessReport, calAnyUsable, calContractStatus, calContractRocAuc,
    calContractEce, calContractPrecision, calContractRecall, calContractF1,
    calContractOptimalThreshold, calLearningStatus, calLearningCorrelation, calLearningMae,
    competitionCreate, competitionStatus, competitionBest, competitionEvaluate, competitionClear,
    benchmarkList, benchmarkStats, benchmarkCalculatePercentiles, benchmarkDetectOutliers,
    metacogEvaluate, metacogGetAllProbes, metacogRunProbes, metacogGetProbes,
    empiricalInitSession, empiricalGetStatus, empiricalAddTurn, empiricalCompareTurns,
    empiricalExportSession, empiricalClearSession,
    candleStatus, candleListModels, candleLoadModelById, candleUnloadModel, candleGetZones,
    trainingLoopStats, trainingLoopHasBatch, trainingLoopGetBatch, trainingLoopSetBatchSize,
    trainingLoopSetVarianceFactor, trainingLoopGetVarianceFactor, trainingLoopExport,
    trainingLoopClear, trainingLoopReadiness, trainingLoopApplySteering,
    trainingLoopRemoveSteering, trainingLoopMetrics, trainingLoopSaveModel,
    trainingLoopNewSession, trainingLoopSessionId, trainingLoopGetSteering,
    setConsolidationMode, setNtWeights, setLearningPhase, triggerConsolidation,
    isConsolidationRunning, getSteeringStatus,
  } from '../lib/api.js';

  import StatusBar from './workbench/StatusBar.svelte';
  import ZoneGauges from './workbench/ZoneGauges.svelte';
  import SessionStats from './workbench/SessionStats.svelte';
  import ResearchPanel from './workbench/ResearchPanel.svelte';
  import LayerReport from './torch-tuner/LayerReport.svelte';
  import SignalHistory from './torch-tuner/SignalHistory.svelte';
  import TrainingConfig from './workbench/TrainingConfig.svelte';
  import AdapterSteering from './workbench/AdapterSteering.svelte';
  import ExplorePanel from './workbench/ExplorePanel.svelte';

  // ── State ─────────────────────────────────────────────────
  let connected = false;
  let connecting = false;
  let sessionId = '';
  let modelName = null;
  let serverUrl = '';

  let turns = [];
  let threshold = 0.10;
  let status = null;
  let saving = false;
  let resetting = false;

  let notifications = [];
  let notifId = 0;

  // Mission control — fractal navigation
  let activeScreen = null;
  let subScreen = null;
  let eventLog = [];
  let flashTile = null;

  // ── New tile state ──────────────────────────────────────────
  let emergentModelStats = null;
  let emergentConcepts = [];
  let emergentDimensions = [];
  let emergentSessions = [];
  let geniusMatrixStats = null;
  let geniusMinds = [];
  let geniusDimensions = [];
  let calStatus = null;
  let calReadiness = null;
  let competitionData = null;
  let benchmarkData = null;
  let metacogProbes = null;
  let metacogEmpiricalStatus = null;
  let daConfig = null;
  let daPreview = null;
  let candleEngineStatus = null;
  let candleModels = [];
  let candleZones = [];
  let trainingLoopAdvanced = null;
  let trainingBatchReady = false;
  let consolidationRunning = false;
  let consolidationMode = 'signal_modulated';
  let steeringVector = null;
  let steeringStatus = null;
  let connectionWeights = null;
  let dimensionVectors = null;
  let geniusQueryWeights = {};
  let geniusQueryResults = null;
  let empiricalSessionActive = false;
  let emergentLearningRate = 0.01;
  let emergentExplorationRate = 0.1;
  let ntWeights = { glu: 1.0, gaba: 1.0, ne: 1.0, ach: 1.0, serotonin: 1.0, da: 1.0 };
  let consolidationThreshold = 0.6;
  let consolidationGabaGate = false;
  let candlePrompt = '';
  let candleOutput = '';
  let candleGenerating = false;

  // Data for screens that were previously notify()-only
  let calContractDetails = null;  // { precision, recall, f1, optimalThreshold, optimalF1 }
  let calLearningDetails = null;  // { status, correlation, mae }
  let competitionEvaluation = null; // { evaluations: [...], turn_count }
  let benchmarkOutlierData = null;  // { count, indices, lower_fence, upper_fence, q1, q3, iqr }
  let metacogEvaluation = null;     // { self_modeling, epistemic, learning, uncertainty, recursive, aggregate, level, ... }
  let empiricalComparison = null;   // TurnComparison[]
  let trainingBatchData = null;     // batch items
  let trainingReadiness = null;     // readiness report
  let steerPrompt = '';

  // Level-2 sub-tiles for every screen
  const subTilesDef = {
    // OBSERVE
    session:    [{ id: 'overview', icon: '◉', title: 'OVERVIEW' }, { id: 'turns', icon: '≡', title: 'TURN LOG' }, { id: 'actions', icon: '►', title: 'ACTIONS' }],
    signals:    [{ id: 'timeline', icon: '≋', title: 'TIMELINE' }, { id: 'by-zone', icon: '⬡', title: 'BY ZONE' }, { id: 'guide', icon: '?', title: 'READING' }],
    zones:      [{ id: 'gauges', icon: '⬡', title: 'GAUGES' }, { id: 'model', icon: 'ψ', title: 'ZONE MAP' }, { id: 'combos', icon: '⊢', title: 'COMBOS' }],
    layers:     [{ id: 'table', icon: '☷', title: 'TABLE' }, { id: 'by-zone', icon: '⬡', title: 'BY ZONE' }, { id: 'extremes', icon: '↕', title: 'HOT / COLD' }],
    // ANALYZE
    research:   [{ id: 'lab', icon: '◈', title: 'LAB' }, { id: 'formula', icon: 'Σ', title: 'DA FORMULA' }, { id: 'method', icon: '⊢', title: 'METHOD' }],
    'da-tuner': [{ id: 'formula', icon: 'Σ', title: 'FORMULA' }, { id: 'preview', icon: '◉', title: 'PREVIEW' }, { id: 'patterns', icon: '⊢', title: 'PATTERNS' }],
    theories:   [{ id: 'shannon', icon: 'H', title: 'SHANNON' }, { id: 'thermo', icon: '∂', title: 'THERMO' }, { id: 'topo', icon: '∇', title: 'TOPOLOGY' }],
    algorithms: [{ id: 'layer', icon: '☷', title: 'LAYER STATS' }, { id: 'zones', icon: '⬡', title: 'ZONE FORMULAS' }, { id: 'routing', icon: '❖', title: 'MIND ROUTING' }],
    // MEASURE
    calibration:  [{ id: 'overview', icon: '◉', title: 'OVERVIEW' }, { id: 'contracts', icon: '⊘', title: 'CONTRACTS' }, { id: 'learning', icon: '≋', title: 'LEARNING' }],
    competition:  [{ id: 'status', icon: '◉', title: 'STATUS' }, { id: 'predictors', icon: '≡', title: 'PREDICTORS' }, { id: 'compare', icon: '⊕', title: 'COMPARE' }],
    benchmark:    [{ id: 'summary', icon: '◆', title: 'SUMMARY' }, { id: 'grades', icon: '⊛', title: 'GRADES' }, { id: 'outliers', icon: '↕', title: 'OUTLIERS' }],
    metacog:      [{ id: 'metrics', icon: '◉', title: 'METRICS' }, { id: 'probes', icon: '?', title: 'PROBES' }, { id: 'empirical', icon: '≡', title: 'EMPIRICAL' }],
    // TRAIN
    candidates:   [{ id: 'queue', icon: '►', title: 'QUEUE' }, { id: 'batch', icon: '≡', title: 'BATCH' }, { id: 'actions', icon: '⊕', title: 'ACTIONS' }],
    consolidation:[{ id: 'modes', icon: '⊞', title: 'MODES' }, { id: 'weights', icon: 'Σ', title: 'WEIGHTS' }, { id: 'run', icon: '►', title: 'RUN' }],
    adapters:   [{ id: 'manage', icon: '⊕', title: 'MANAGE' }, { id: 'lifecycle', icon: '→', title: 'LIFECYCLE' }, { id: 'create', icon: '►', title: 'CREATE' }],
    config:     [{ id: 'threshold', icon: '◉', title: 'THRESHOLD' }, { id: 'lora', icon: '⚙', title: 'LoRA' }, { id: 'reference', icon: '≡', title: 'REFERENCE' }],
    // EMERGE
    emergent:     [{ id: 'stats', icon: '◉', title: 'STATS' }, { id: 'sessions', icon: '≡', title: 'SESSIONS' }, { id: 'controls', icon: '⚙', title: 'CONTROLS' }],
    genius:       [{ id: 'overview', icon: '❖', title: 'OVERVIEW' }, { id: 'matrix', icon: '☷', title: 'MATRIX' }, { id: 'query', icon: '?', title: 'QUERY' }],
    concepts:     [{ id: 'list', icon: '◎', title: 'LIST' }, { id: 'dimensions', icon: '≡', title: 'DIMENSIONS' }, { id: 'weights', icon: 'Σ', title: 'WEIGHTS' }],
    steering:     [{ id: 'current', icon: '➤', title: 'CURRENT' }, { id: 'apply', icon: '►', title: 'APPLY' }, { id: 'history', icon: '≡', title: 'HISTORY' }],
    // EXPLORE
    minds:      [{ id: 'roster', icon: '❖', title: 'ROSTER' }, { id: 'by-domain', icon: '⊛', title: 'DOMAINS' }, { id: 'strategy', icon: '►', title: 'STRATEGY' }],
    server:     [{ id: 'panel', icon: '⊛', title: 'PANEL' }, { id: 'status', icon: '◉', title: 'STATUS' }, { id: 'about', icon: '?', title: 'ABOUT' }],
    candle:     [{ id: 'status', icon: '◉', title: 'STATUS' }, { id: 'models', icon: '≡', title: 'MODELS' }, { id: 'generate', icon: '►', title: 'GENERATE' }],
    logs:       [{ id: 'all', icon: '≡', title: 'ALL' }, { id: 'errors', icon: '!', title: 'ERRORS' }, { id: 'success', icon: '+', title: 'SUCCESS' }],
  };

  // Group minds by domain for the "BY DOMAIN" sub-tile
  $: mindsByDomain = MINDS.reduce((acc, m) => {
    (acc[m.domain] = acc[m.domain] || []).push(m);
    return acc;
  }, {});

  // ── Derived ───────────────────────────────────────────────
  $: avgDa = status?.avg_da ?? (turns.length > 0
    ? turns.reduce((sum, t) => sum + t.da, 0) / turns.length : 0);
  $: highCount = status?.high_count ?? turns.filter(t => (t.da_z ?? 0) > (daConfig?.k_factor ?? 1.5)).length;
  $: activeLayers = turns.length > 0
    ? Object.keys(turns[turns.length - 1]?.layer_stats || {}).length : 0;
  $: lastTurn = turns.length > 0 ? turns[turns.length - 1] : null;

  // ── Tile definitions ──────────────────────────────────────
  const categories = [
    { name: 'OBSERVE', color: '#22d3ee', tiles: [
      { id: 'session', icon: '◉', title: 'SESSION', desc: 'DA scores, turn count, session health' },
      { id: 'signals', icon: '≋', title: 'SIGNALS', desc: '6 NT analogs across discourse time' },
      { id: 'zones', icon: '⬡', title: 'ZONES', desc: 'V8 zone gauges — layer→NT mapping' },
      { id: 'layers', icon: '☷', title: 'LAYERS', desc: 'Per-layer activation heatmap' },
    ]},
    { name: 'ANALYZE', color: '#a78bfa', tiles: [
      { id: 'research', icon: '◈', title: 'RESEARCH', desc: 'Observe → hypothesize → test → act' },
      { id: 'da-tuner', icon: '⊿', title: 'DA TUNER', desc: 'Live DA formula weight adjustment' },
      { id: 'theories', icon: 'ψ', title: 'THEORIES', desc: '3 signal frames: Shannon, Thermo, Topology' },
      { id: 'algorithms', icon: 'Σ', title: 'ALGORITHMS', desc: '30 formulas — layer stats, zones, routing' },
    ]},
    { name: 'MEASURE', color: '#14b8a6', tiles: [
      { id: 'calibration', icon: '⊘', title: 'CALIBRATION', desc: 'ECE, Brier, ROC-AUC — honest measurement' },
      { id: 'competition', icon: '⊕', title: 'COMPETITION', desc: '5 competing learning predictors' },
      { id: 'benchmark', icon: '◆', title: 'BENCHMARK', desc: 'Percentiles, grades, outlier detection' },
      { id: 'metacog', icon: '⊛', title: 'METACOG', desc: 'Self-modeling, epistemic awareness probes' },
    ]},
    { name: 'TRAIN', color: '#4ade80', tiles: [
      { id: 'candidates', icon: '►', title: 'CANDIDATES', desc: 'Train & steer from high-DA turns' },
      { id: 'consolidation', icon: '⊞', title: 'CONSOLIDATION', desc: '6 training modes: DA-weighted, gaba-gated…' },
      { id: 'adapters', icon: '⊕', title: 'ADAPTERS', desc: 'LoRA adapters, weight deltas' },
      { id: 'config', icon: '⚙', title: 'CONFIG', desc: 'DA threshold, LoRA hyperparams' },
    ]},
    { name: 'EMERGE', color: '#f472b6', tiles: [
      { id: 'emergent', icon: '✧', title: '65TH MIND', desc: '41K-param emergent identity model' },
      { id: 'genius', icon: '❖', title: 'GENIUS', desc: '64×64 mind-dimension matrix' },
      { id: 'concepts', icon: '◎', title: 'CONCEPTS', desc: 'Emerged concepts & dimensions' },
      { id: 'steering', icon: '➤', title: 'STEERING', desc: 'Identity vectors & application' },
    ]},
    { name: 'EXPLORE', color: '#fbbf24', tiles: [
      { id: 'minds', icon: '❖', title: 'MINDS', desc: '64 experts for Socratic discourse' },
      { id: 'server', icon: '⊛', title: 'SERVER', desc: 'MLX server, model diagnostics' },
      { id: 'candle', icon: '⊙', title: 'CANDLE', desc: 'Rust-native inference (no Python)' },
      { id: 'logs', icon: '≡', title: 'LOGS', desc: 'Action chronicle — all system events' },
    ]},
  ];

  const screenTitles = {
    session: 'Session Overview', signals: 'Signal History',
    zones: 'Neurotransmitter Zones', layers: 'Layer Analysis',
    research: 'Research Lab', 'da-tuner': 'DA Formula Tuner',
    theories: 'Signal Frames (Shannon / Thermo / Topology)', algorithms: 'Computation Stack (30 Formulas)',
    calibration: 'Calibrated Benchmarks', competition: 'Predictor Competition',
    benchmark: 'Statistical Benchmarks', metacog: 'Metacognition Probes',
    candidates: 'Training Candidates', consolidation: 'Consolidation Modes',
    adapters: 'Adapter Management', config: 'Training Configuration',
    emergent: '65th Mind — Emergent Identity', genius: 'Genius Matrix (64×64)',
    concepts: 'Emerged Concepts & Dimensions', steering: 'Steering Vectors',
    minds: 'The Expert Minds', server: 'Server Explorer',
    candle: 'Candle Inference Engine', logs: 'Event Log',
  };

  const screenColors = {
    session: '#22d3ee', signals: '#22d3ee', zones: '#22d3ee', layers: '#22d3ee',
    research: '#a78bfa', 'da-tuner': '#a78bfa', theories: '#a78bfa', algorithms: '#a78bfa',
    calibration: '#14b8a6', competition: '#14b8a6', benchmark: '#14b8a6', metacog: '#14b8a6',
    candidates: '#4ade80', consolidation: '#4ade80', adapters: '#4ade80', config: '#4ade80',
    emergent: '#f472b6', genius: '#f472b6', concepts: '#f472b6', steering: '#f472b6',
    minds: '#fbbf24', server: '#fbbf24', candle: '#fbbf24', logs: '#fbbf24',
  };

  // Reactive tile badge metrics — always actionable, never "No data"
  $: metrics = {
    session: turns.length > 0 ? `${turns.length} turns | DA ${avgDa.toFixed(3)}` : 'Run discourse to begin →',
    signals: turns.length > 0 ? `${turns.length} turns recorded` : 'Generate turns to populate →',
    zones: turns.length > 0 ? `${turns.length} samples across 6 zones` : 'Generate turns to populate →',
    layers: activeLayers > 0 ? `${activeLayers} layers active` : 'Generate turns to populate →',
    research: turns.length > 0 ? `${turns.length} turns to analyze` : 'Scientific method workflow',
    'da-tuner': daConfig ? `k=${daConfig.k_factor?.toFixed(1)}σ min=${daConfig.min_turns}` : 'Statistical thresholding',
    theories: '3 frames × 6 formulas each',
    algorithms: '5 layer stats + 5 zone + 6 routing',
    calibration: calStatus ? `ECE:${calStatus.ece?.toFixed(3) || '—'} | ROC:${calStatus.roc_auc?.toFixed(3) || '—'}` : 'Calibration metrics',
    competition: competitionData ? `Best: ${competitionData.best || '—'}` : '5 competing predictors',
    benchmark: benchmarkData ? `${benchmarkData.count || 0} recorded` : 'Percentiles, grades, outliers',
    metacog: metacogProbes ? `${Object.keys(metacogProbes).length} categories` : 'Metacognition probes',
    candidates: `${highCount} ready | batch: ${trainingLoopAdvanced?.batch_size || '?'}`,
    consolidation: consolidationMode,
    adapters: highCount > 0 ? `${highCount} candidates` : 'Adapter lifecycle guide',
    config: `τ = ${threshold.toFixed(2)} | LoRA params`,
    emergent: emergentModelStats ? `${emergentModelStats.active_concepts || 0} concepts, ${emergentModelStats.active_dimensions || 0} dims` : '41K-param model',
    genius: geniusMatrixStats ? `${geniusMatrixStats.mind_count || 64}×${geniusMatrixStats.dimension_count || 64}` : '64×64 mind matrix',
    concepts: emergentConcepts.length > 0 ? `${emergentConcepts.length} emerged` : 'Concept browser',
    steering: 'Identity vector control',
    minds: `${MINDS.length} expert perspectives`,
    server: connected ? `Online | ${serverUrl}` : 'Offline',
    candle: candleEngineStatus?.model_loaded ? `${candleEngineStatus.model_info?.id || 'loaded'}` : 'Rust inference',
    logs: eventLog.length > 0 ? `${eventLog.length} events` : 'Listening...',
  };

  // V8 zone definitions (theories screen)
  const zones = [
    { nt: 'GLU', name: 'Glutamate', layers: '0–10', flex: 11, color: '#22d3ee', fn: 'Input encoding & feature extraction' },
    { nt: 'GABA', name: 'GABA', layers: '11–20', flex: 10, color: '#4ade80', fn: 'Inhibition & noise filtering' },
    { nt: 'NE', name: 'Norepinephrine', layers: '21–35', flex: 15, color: '#f87171', fn: 'Attention & arousal modulation' },
    { nt: 'ACh', name: 'Acetylcholine', layers: '36–50', flex: 15, color: '#fbbf24', fn: 'Memory formation & consolidation' },
    { nt: '5-HT', name: 'Serotonin', layers: '51–64', flex: 14, color: '#a78bfa', fn: 'Integration & mood regulation' },
    { nt: 'DA', name: 'Dopamine', layers: '65–80', flex: 16, color: '#f472b6', fn: 'Reward signal & learning detection' },
  ];

  let pollInterval = null;

  // ── Notifications ───────────────────────────────────────────
  function notify(msg, type = 'info') {
    const id = ++notifId;
    notifications = [...notifications, { id, msg, type }];
    eventLog = [{ ts: new Date(), msg, type }, ...eventLog].slice(0, 500);
    setTimeout(() => { notifications = notifications.filter(n => n.id !== id); }, 6000);
  }

  // ── Lazy loaders ────────────────────────────────────────────
  async function loadDaTuner() {
    try { daConfig = await ttGetDaConfig(); } catch {}
  }
  async function loadEmergent() {
    try {
      const [stats, concepts, dims, sessions] = await Promise.all([
        emergentStats(), emergentListConcepts(), emergentListDimensions(), emergentListSessions()
      ]);
      emergentModelStats = stats; emergentConcepts = concepts || []; emergentDimensions = dims || []; emergentSessions = sessions || [];
    } catch {}
  }
  async function loadGenius() {
    try {
      const [stats, dims, minds] = await Promise.all([geniusStats(), geniusGetDimensions(), geniusGetMinds()]);
      geniusMatrixStats = stats; geniusDimensions = dims || []; geniusMinds = minds || [];
    } catch {}
  }
  async function loadCalibration() {
    try {
      const [summaries, readiness, contractSt] = await Promise.all([
        calAllSummaries(), calReadinessReport(), calContractStatus()
      ]);
      calStatus = { ...summaries, ...contractSt }; calReadiness = readiness;
      // Pre-fetch contract details
      try {
        const [p, r, f, ot] = await Promise.all([
          calContractPrecision(0.5), calContractRecall(0.5), calContractF1(0.5), calContractOptimalThreshold()
        ]);
        calContractDetails = { precision: p, recall: r, f1: f, optimalThreshold: ot?.[0] ?? null, optimalF1: ot?.[1] ?? null };
      } catch {}
      // Pre-fetch learning details
      try {
        const [ls, lc, lm] = await Promise.all([calLearningStatus(), calLearningCorrelation(), calLearningMae()]);
        calLearningDetails = { status: ls, correlation: lc, mae: lm };
      } catch {}
    } catch {}
  }
  async function loadCompetition() {
    try {
      const [st, best] = await Promise.all([competitionStatus(), competitionBest()]);
      competitionData = { ...st, best };
    } catch {}
  }
  async function loadBenchmark() {
    try {
      const [list, stats] = await Promise.all([benchmarkList(20), benchmarkStats()]);
      benchmarkData = { list: list || [], stats, count: list?.length || 0 };
    } catch {}
  }
  async function loadMetacog() {
    try {
      metacogProbes = await metacogGetProbes();
      try { metacogEmpiricalStatus = await empiricalGetStatus(); } catch {}
    } catch {}
  }
  async function loadCandidates() {
    try {
      const [stats, ready, readiness] = await Promise.all([
        trainingLoopStats(), trainingLoopHasBatch(), trainingLoopReadiness()
      ]);
      trainingLoopAdvanced = stats; trainingBatchReady = ready;
    } catch {}
  }
  async function loadConsolidation() {
    try { consolidationRunning = await isConsolidationRunning(); } catch {}
  }
  async function loadCandle() {
    try {
      const [st, models] = await Promise.all([candleStatus(), candleListModels()]);
      candleEngineStatus = st; candleModels = models || [];
      if (st?.model_loaded) { try { candleZones = await candleGetZones(); } catch {} }
    } catch {}
  }
  async function loadConcepts() {
    try {
      const [concepts, dims] = await Promise.all([emergentListConcepts(), emergentListDimensions()]);
      emergentConcepts = concepts || []; emergentDimensions = dims || [];
      try { connectionWeights = await emergentGetConnectionWeights(); } catch {}
      try { dimensionVectors = await emergentGetDimensionVectors(); } catch {}
    } catch {}
  }
  async function loadSteering() {
    try {
      const [sv, ss, tls] = await Promise.all([
        emergentGetSteeringVector(), getSteeringStatus(), trainingLoopGetSteering()
      ]);
      steeringVector = sv; steeringStatus = ss;
    } catch {}
  }

  // ── Navigation ──────────────────────────────────────────────
  function goBack() { activeScreen = null; subScreen = null; }

  function handleTile(tile) {
    activeScreen = tile.id;
    subScreen = subTilesDef[tile.id]?.[0]?.id ?? null;
    // Lazy load data for the tile
    const loaders = {
      'da-tuner': loadDaTuner, emergent: loadEmergent, genius: loadGenius,
      calibration: loadCalibration, competition: loadCompetition, benchmark: loadBenchmark,
      metacog: loadMetacog, candidates: loadCandidates, consolidation: loadConsolidation,
      candle: loadCandle, concepts: loadConcepts, steering: loadSteering,
    };
    loaders[tile.id]?.();
  }

  // ── Connection ──────────────────────────────────────────────
  async function connect() {
    connecting = true;
    try {
      const result = await ttConnect();
      connected = true;
      sessionId = result.session_id;
      modelName = result.model_name;
      await refreshStatus();
    } catch (e) {
      notify(`Connection failed: ${e}`, 'error');
    } finally {
      connecting = false;
    }
  }

  async function handleUrlChange(e) {
    const newUrl = e.detail;
    try {
      await ttSetServerUrl(newUrl);
      serverUrl = newUrl;
      connected = false;
      await connect();
    } catch (err) {
      notify(`URL change failed: ${err}`, 'error');
    }
  }

  async function resetSession() {
    resetting = true;
    try {
      const newId = await ttReset();
      turns = [];
      sessionId = newId;
      status = null;
    } catch (e) {
      notify(`Reset failed: ${e}`, 'error');
    } finally {
      resetting = false;
    }
  }

  async function handleSave() {
    saving = true;
    try {
      const filename = await ttSaveSession();
      notify(`Saved to ${filename}`, 'success');
    } catch (e) {
      notify(`Save failed: ${e}`, 'error');
    } finally {
      saving = false;
    }
  }

  async function handleTrain() {
    try {
      notify('Training started...', 'info');
      const result = await ttTrain();
      if (result.success) {
        notify(`Trained! Adapter: ${result.adapter_path}`, 'success');
      } else {
        notify(result.error || 'Training failed', 'error');
      }
    } catch (e) {
      notify(`Training error: ${e}`, 'error');
    }
    await refreshAll();
  }

  async function handleSteer() {
    try {
      notify('Extracting steering vector...', 'info');
      const result = await ttSteer(true, 1.0);
      if (result.success) {
        notify(`Steering applied (${result.source_turns} turns)`, 'success');
      } else {
        notify(result.error || 'Steering failed', 'error');
      }
    } catch (e) {
      notify(`Steering error: ${e}`, 'error');
    }
  }

  // ── Data refresh ────────────────────────────────────────────
  async function refreshStatus() {
    try {
      status = await ttGetStatus();
      threshold = status?.threshold ?? threshold;
      if (status?.turn_count > 0 && turns.length < status.turn_count) {
        try {
          const signals = await ttGetSignals();
          if (signals?.turns?.length > 0) {
            turns = signals.turns.map((s) => ({
              turn_idx: s.turn_idx,
              da: s.da,
              signals: {
                quality: s.quality, novelty: s.novelty, coherence: s.coherence,
                entropy: s.entropy, confidence: s.confidence, zone_summary: {},
              },
              layer_stats: (() => {
                const map = {};
                s.layer_means.forEach((v, idx) => {
                  if (v > 0) map[idx] = { mean: v, max: v, zone: '', head_count: 0 };
                });
                return map;
              })(),
              prompt: '', response: '', timestamp: '', elapsed: 0, tokens_per_second: 0,
            }));
          }
        } catch {}
      }
    } catch {}
  }

  async function refreshAll() {
    await refreshStatus();
    turns = [...turns];
  }

  function handleThresholdSlider(e) {
    const val = parseFloat(e.target.value);
    threshold = val;
    ttSetThreshold(val);
  }

  // ── Keyboard ────────────────────────────────────────────────
  function handleKeydown(e) {
    if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key === 'r') {
      e.preventDefault();
      if (connected) refreshAll();
    }
    if (e.key === 'Escape' && activeScreen) {
      e.preventDefault();
      goBack();
    }
  }

  function handleGlobalRefresh() {
    if (connected) refreshAll();
  }

  // ── Visibility-aware init + polling ─────────────────────────
  // Workbench is always mounted (keep-alive) — defer connect + polling until visible
  let visible = false;
  let wbInitDone = false;

  async function wbInitIfNeeded() {
    if (wbInitDone) return;
    wbInitDone = true;
    try { serverUrl = await ttGetServerUrl(); } catch {}
    await connect();
  }

  const unsubView = currentView.subscribe(v => {
    visible = v === 'workbench';
    if (visible) {
      wbInitIfNeeded();
      if (connected && !pollInterval) {
        // polling disabled
      }
    } else if (pollInterval) {
      clearInterval(pollInterval);
      pollInterval = null;
    }
  });

  // ── Lifecycle ───────────────────────────────────────────────
  onMount(() => {
    window.addEventListener('keydown', handleKeydown);
    window.addEventListener('socratic-refresh', handleGlobalRefresh);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
    unsubView();
    window.removeEventListener('keydown', handleKeydown);
    window.removeEventListener('socratic-refresh', handleGlobalRefresh);
  });
</script>

<div class="workbench">
  {#if notifications.length > 0}
    <div class="toast-stack">
      {#each notifications as n (n.id)}
        <div class="toast {n.type}" role="button" tabindex="0" on:click={() => notifications = notifications.filter(x => x.id !== n.id)} on:keydown={e => e.key === 'Enter' && (notifications = notifications.filter(x => x.id !== n.id))}>
          <span class="toast-icon">{n.type === 'success' ? '+' : n.type === 'error' ? '!' : '>'}</span>
          {n.msg}
        </div>
      {/each}
    </div>
  {/if}

  {#if !connected && !connecting}
    <div class="connect-screen">
      <div class="connect-card">
        <div class="connect-icon">&#9673;</div>
        <h2>Mission Control</h2>
        <p>Connect to launch the research lab</p>
        <button class="connect-btn" on:click={connect}>Connect</button>
        <span class="connect-url">{serverUrl}</span>
      </div>
    </div>
  {:else if connecting}
    <div class="connect-screen">
      <div class="connect-card">
        <div class="connect-icon pulsing">&#9678;</div>
        <h2>Connecting...</h2>
      </div>
    </div>

  {:else if activeScreen}
    <!-- ═══════ SUBSCREEN WITH FRACTAL NAV ═══════ -->
    <div class="screen-header" style="--sc: {screenColors[activeScreen]}">
      <button class="back-btn" on:click={goBack}>
        <span class="back-arrow">&larr;</span>
        <span class="back-label">Back</span>
      </button>
      <span class="screen-title">{screenTitles[activeScreen]}</span>
      <span class="screen-badge" style="color: {screenColors[activeScreen]}">{metrics[activeScreen]}</span>
    </div>

    <!-- Level-2 sub-tiles -->
    <div class="sub-nav" style="--sc: {screenColors[activeScreen]}">
      {#each (subTilesDef[activeScreen] || []) as st}
        <button class="sub-tile" class:active={subScreen === st.id} on:click={() => subScreen = st.id}>
          <span class="sub-icon">{st.icon}</span>
          <span class="sub-title">{st.title}</span>
        </button>
      {/each}
    </div>

    <div class="screen-body">

      <!-- ════ SESSION ════ -->
      {#if activeScreen === 'session'}
        {#if subScreen === 'overview'}
          {#if turns.length === 0}
            <div class="guidance"><h4>What is a Session?</h4><p>A session is a series of Socratic discourse turns. Each turn produces a <strong>DA score</strong> — the composite learning signal.</p>
              <div class="guidance-cols"><div class="guidance-col"><h5>Metrics</h5><ul><li><strong>DA</strong> — 0.5×Q + 0.25×N + 0.25×C</li><li><strong>High-DA count</strong> — turns above threshold</li><li><strong>Trend</strong> — is learning improving?</li></ul></div>
              <div class="guidance-col"><h5>How to Start</h5><ol><li>Go to <strong>Discourse Runner</strong></li><li>Select a mind (Shannon, Feynman…)</li><li>Generate 3–5 turns</li><li>Return here</li></ol></div></div></div>
          {/if}
          <SessionStats {turns} {threshold} {status} {connected} />
        {:else if subScreen === 'turns'}
          <h4 class="sub-h">Turn-by-Turn DA Log</h4>
          {#if turns.length === 0}
            <div class="guidance"><h4>Turn-by-Turn DA Log</h4>
              <p>Each row shows one discourse turn with its DA score, quality/novelty/coherence breakdown, and whether it qualifies as a training candidate.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='session';subScreen='actions';}}>→ Session Actions</button>
                <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ Set Threshold</button>
              </div></div>
          {:else}<div class="turn-table">{#each turns as t}<div class="turn-row"><span class="turn-idx">#{t.turn_idx}</span><span class="turn-da" class:high={t.da >= threshold}>{t.da.toFixed(3)}</span><span class="turn-sig">Q:{(t.signals?.quality||0).toFixed(2)} N:{(t.signals?.novelty||0).toFixed(2)} C:{(t.signals?.coherence||0).toFixed(2)}</span><span class="turn-tag">{t.da >= threshold ? '● candidate' : ''}</span></div>{/each}</div>{/if}
        {:else if subScreen === 'actions'}
          <h4 class="sub-h">Session Actions</h4>
          <div class="action-grid">
            <button class="action-btn" on:click={handleSave} disabled={!connected || turns.length === 0}>Export Session</button>
            <button class="action-btn" on:click={resetSession} disabled={!connected}>Reset Session</button>
            <button class="action-btn" on:click={() => refreshAll()} disabled={!connected}>Refresh Data</button>
            <button class="action-btn" on:click={handleTrain} disabled={highCount===0||!connected}>► Train ({highCount} candidates)</button>
            <button class="action-btn" on:click={handleSteer} disabled={highCount===0||!connected}>► Steer ({highCount} sources)</button>
            <button class="action-btn" on:click={() => { activeScreen = 'config'; subScreen = 'threshold'; }}>Adjust Threshold</button>
            <button class="action-btn" on:click={() => { activeScreen = 'candidates'; subScreen = 'queue'; }}>View Results</button>
            <button class="action-btn" on:click={() => { activeScreen = 'signals'; subScreen = 'timeline'; }}>Signal Timeline</button>
            <button class="action-btn" on:click={() => { activeScreen = 'zones'; subScreen = 'gauges'; }}>Zone Gauges</button>
            <button class="action-btn" on:click={() => { activeScreen = 'layers'; subScreen = 'table'; }}>Layer Table</button>
            <button class="action-btn" on:click={() => { activeScreen = 'research'; subScreen = 'lab'; }}>Research Lab</button>
            <button class="action-btn" on:click={() => { activeScreen = 'logs'; subScreen = 'all'; }}>View Logs</button>
          </div>
        {/if}

      <!-- ════ SIGNALS ════ -->
      {:else if activeScreen === 'signals'}
        {#if subScreen === 'timeline'}
          {#if turns.length === 0}<div class="guidance"><h4>Signal Timeline</h4><p>Plots 6 NT analogs across discourse turns. Each point = one turn's KV cache extraction.</p>
            <p class="guidance-action">Generate discourse turns to populate.</p></div>
          {:else}<SignalHistory {turns} />{/if}
        {:else if subScreen === 'by-zone'}
          <h4 class="sub-h">Signals by Neurotransmitter Zone</h4>
          {#if turns.length === 0}
            <div class="guidance"><h4>Per-Zone Signal Breakdown</h4>
              <p>Shows the last turn's signal value for each neurotransmitter zone (GLU, GABA, NE, ACh, 5-HT, DA). Each zone maps to a specific layer range in the transformer.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='guide'}>→ Signal Guide</button>
                <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='model';}}>→ Zone Map</button>
              </div></div>
          {:else}<div class="zone-signal-grid">{#each zones as z}<div class="zone-signal-row"><span class="zone-dot" style="background:{z.color}"></span><strong style="color:{z.color}">{z.nt}</strong> <span class="zone-fn">({z.fn})</span><br>Last: <span class="mono">{(lastTurn?.signals?.[z.nt.toLowerCase()] || 0).toFixed(3)}</span></div>{/each}</div>{/if}
        {:else if subScreen === 'guide'}
          <h4 class="sub-h">Reading Signals</h4>
          <div class="guidance-cols"><div class="guidance-col"><h5>The 6 Signals</h5><ul>
            <li><span style="color:#22d3ee">GLU</span> — Input encoding (L0–10)</li><li><span style="color:#4ade80">GABA</span> — Inhibition (L11–20)</li>
            <li><span style="color:#f87171">NE</span> — Attention (L21–35)</li><li><span style="color:#fbbf24">ACh</span> — Memory (L36–50)</li>
            <li><span style="color:#a78bfa">5-HT</span> — Integration (L51–64)</li><li><span style="color:#f472b6">DA</span> — Learning (L65–80)</li></ul></div>
          <div class="guidance-col"><h5>Key Patterns</h5><ul>
            <li><strong>DA climbing</strong> — learning strategy working</li><li><strong>NE spike</strong> — unexpected input processing</li>
            <li><strong>ACh sustained</strong> — deep memory formation</li><li><strong>All flat</strong> — stale, switch minds</li></ul></div></div>
        {/if}

      <!-- ════ ZONES ════ -->
      {:else if activeScreen === 'zones'}
        {#if subScreen === 'gauges'}
          {#if turns.length === 0}<div class="guidance"><h4>Zone Gauges</h4><p>Each gauge shows activation magnitude for one NT zone. Generate turns to see live readings.</p></div>
          {:else}<ZoneGauges {turns} {threshold} />{/if}
        {:else if subScreen === 'model'}
          <h4 class="sub-h">V8 Zone Map — Layers → Neurotransmitters</h4>
          <div class="zone-bar">{#each zones as z}<div class="zone-segment" style="flex:{z.flex};background:{z.color}15;border-bottom:3px solid {z.color}"><span class="zone-nt" style="color:{z.color}">{z.nt}</span><span class="zone-range">L{z.layers}</span></div>{/each}</div>
          <div class="zone-details">{#each zones as z}<div class="zone-row"><span class="zone-dot" style="background:{z.color}"></span><div class="zone-info"><strong style="color:{z.color}">{z.name}</strong> — Layers {z.layers}<br><span class="zone-fn">{z.fn}</span></div></div>{/each}</div>
        {:else if subScreen === 'combos'}
          <h4 class="sub-h">Zone Combination Interpretations</h4>
          <div class="hyp-grid">
            <div class="hyp-card"><span class="hyp-pattern" style="color:#4ade80">GLU↑ NE↑ DA↑</span><span class="hyp-meaning">Novel input + attention + reward = breakthrough moment. Prime training candidate.</span></div>
            <div class="hyp-card"><span class="hyp-pattern" style="color:#a78bfa">GABA↑ 5-HT↑ DA↓</span><span class="hyp-meaning">Heavy filtering + integration. Model consolidating, not learning new.</span></div>
            <div class="hyp-card"><span class="hyp-pattern" style="color:#fbbf24">ACh↑ NE↑</span><span class="hyp-meaning">Memory + attention: encoding something important. Watch for DA follow-up.</span></div>
            <div class="hyp-card"><span class="hyp-pattern" style="color:#f87171">All low</span><span class="hyp-meaning">Minimal processing. Stale prompt — model has nothing to work with.</span></div>
            <div class="hyp-card"><span class="hyp-pattern" style="color:#22d3ee">GLU↑ only</span><span class="hyp-meaning">Raw input activation without deeper processing. May need more context.</span></div>
            <div class="hyp-card"><span class="hyp-pattern" style="color:#f472b6">DA↑ 5-HT↓</span><span class="hyp-meaning">Learning without integration — novel but potentially incoherent output.</span></div>
          </div>
        {/if}

      <!-- ════ LAYERS ════ -->
      {:else if activeScreen === 'layers'}
        {#if subScreen === 'table'}
          {#if turns.length === 0}<div class="guidance"><h4>Layer Table</h4><p>Shows per-layer activation means across all 80 layers. Generate turns to populate.</p></div>{/if}
          <LayerReport {turns} />
        {:else if subScreen === 'by-zone'}
          <h4 class="sub-h">Layers Grouped by Zone</h4>
          {#if turns.length === 0}
            <div class="guidance"><h4>Layers by Zone</h4>
              <p>Groups the 80 transformer layers by neurotransmitter zone and shows per-layer activation means. Lets you see which specific layers within each zone are most active.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='table'}>→ Full Layer Table</button>
                <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='model';}}>→ Zone Map</button>
              </div></div>
          {:else}<div class="zone-layers-grid">{#each zones as z}{@const range = z.layers.split('–').map(Number)}<div class="zone-layer-group"><div class="zone-layer-header" style="color:{z.color}">{z.nt} — Layers {z.layers} — {z.fn}</div>
            <div class="turn-table">{#each Object.entries(lastTurn?.layer_stats || {}).filter(([k]) => { const n = parseInt(k); return n >= range[0] && n <= range[1]; }).sort((a,b) => b[1].mean - a[1].mean) as [layerIdx, stat]}<div class="turn-row"><span class="turn-idx">L{layerIdx}</span><span class="turn-da">mean {stat.mean.toFixed(4)}</span></div>{:else}<div class="sub-empty">No active layers in this zone.</div>{/each}</div></div>{/each}</div>{/if}
        {:else if subScreen === 'extremes'}
          <h4 class="sub-h">Hottest & Coldest Layers</h4>
          {#if turns.length === 0 || !lastTurn}
            <div class="guidance"><h4>Layer Extremes</h4>
              <p>Shows the 10 highest and 10 lowest activation layers. Hot layers are where the model is doing the most computation — useful for identifying which zones are driving behavior.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='table'}>→ Full Layer Table</button>
                <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='combos';}}>→ Zone Combinations</button>
              </div></div>
          {:else}{@const sorted = Object.entries(lastTurn.layer_stats || {}).sort((a,b) => b[1].mean - a[1].mean)}
            <div class="dash">
              <div><h5 class="sub-h" style="color:#4ade80">Top 10 — Highest Activation</h5>
                <div class="turn-table">{#each sorted.slice(0, 10) as [idx, s]}<div class="turn-row"><span class="turn-idx">L{idx}</span><span class="turn-da high">{s.mean.toFixed(4)}</span></div>{/each}</div></div>
              <div><h5 class="sub-h" style="color:#f87171">Bottom 10 — Lowest Activation</h5>
                <div class="turn-table">{#each sorted.slice(-10).reverse() as [idx, s]}<div class="turn-row"><span class="turn-idx">L{idx}</span><span class="turn-da">{s.mean.toFixed(4)}</span></div>{/each}</div></div>
            </div>
          {/if}
        {/if}

      <!-- ════ RESEARCH ════ -->
      {:else if activeScreen === 'research'}
        {#if subScreen === 'lab'}
          <ResearchPanel {turns} on:configApplied={() => refreshAll()} />
        {:else if subScreen === 'formula'}
          <h4 class="sub-h">DA Computation Formula</h4>
          <div class="cards-grid">
            <div class="formula-card"><div class="formula">DA = 0.5 &times; Quality + 0.25 &times; Novelty + 0.25 &times; Coherence</div>
              {#if lastTurn}<div class="formula-live">= 0.5×{(lastTurn.signals?.quality||0).toFixed(3)} + 0.25×{(lastTurn.signals?.novelty||0).toFixed(3)} + 0.25×{(lastTurn.signals?.coherence||0).toFixed(3)} = <strong>{lastTurn.da.toFixed(4)}</strong></div>{:else}<div class="formula-live">Generate turns to see live computation.</div>{/if}</div>
            <div class="formula-card"><h4>Threshold Gate</h4><div class="formula">candidate = DA ≥ τ = {threshold.toFixed(2)}</div><div class="formula-live">{highCount} of {turns.length} turns qualify. Healthy range: 15–35% candidate rate.</div></div>
          </div>
        {:else if subScreen === 'method'}
          <h4 class="sub-h">The Scientific Method for Signal Research</h4>
          <ol class="guidance-steps">
            <li><strong>Observe</strong> — Generate turns, watch signal patterns in SIGNALS and ZONES</li>
            <li><strong>Hypothesize</strong> — Use HYPOTHESES to identify which pattern you're seeing</li>
            <li><strong>Test</strong> — Change one variable (mind, topic, prompt style) and generate more turns</li>
            <li><strong>Analyze</strong> — Compare DA before/after in RESULTS. Did your change help?</li>
            <li><strong>Act</strong> — If DA improved, TRAIN to capture the learning as a LoRA adapter</li>
          </ol>
          <div class="action-grid" style="margin-top:12px">
            <button class="action-btn" on:click={() => { activeScreen = 'da-tuner'; subScreen = 'patterns'; }}>→ HYPOTHESES</button>
            <button class="action-btn" on:click={() => { activeScreen = 'signals'; subScreen = 'timeline'; }}>→ SIGNALS</button>
            <button class="action-btn" on:click={() => { activeScreen = 'candidates'; subScreen = 'queue'; }}>→ RESULTS</button>
            <button class="action-btn" on:click={() => { activeScreen = 'algorithms'; subScreen = 'layer'; }}>→ ALL 30 FORMULAS</button>
            <button class="action-btn" on:click={() => { activeScreen = 'theories'; subScreen = 'shannon'; }}>→ SIGNAL FRAMES</button>
          </div>
        {/if}

      <!-- ════ DA TUNER ════ -->
      {:else if activeScreen === 'da-tuner'}
        {#if subScreen === 'formula'}
          <h4 class="sub-h">DA Detection — Statistical Thresholding</h4>
          {#if daConfig}
            <div class="dash">
              <div>
                <div class="formula-card"><div class="formula">Train when DA z-score &gt; {daConfig.k_factor?.toFixed(1)}σ (min {daConfig.min_turns} turns)</div></div>
                <div class="threshold-inline" style="margin-top:8px">
                  <span class="ctrl-label">Sensitivity (k-factor)</span>
                  <div class="threshold-row"><input type="range" min="0.5" max="3.0" step="0.1" bind:value={daConfig.k_factor} class="thr-slider" /><span class="thr-value">{daConfig.k_factor?.toFixed(1)}σ</span></div>
                </div>
                <div class="threshold-inline" style="margin-top:6px">
                  <span class="ctrl-label">Min Turns for Baseline</span>
                  <div class="threshold-row"><input type="range" min="2" max="10" step="1" bind:value={daConfig.min_turns} class="thr-slider" /><span class="thr-value">{daConfig.min_turns}</span></div>
                </div>
              </div>
              <div>
                <div class="action-grid">
                  <button class="action-btn" on:click={async () => { try { daPreview = await ttPreviewDa(daConfig); } catch(e) { notify('Preview failed: '+e,'error'); } }}>Preview Z-Scores</button>
                  <button class="action-btn" on:click={async () => { try { await ttSetDaConfig(daConfig); await ttRecomputeDa(); notify('DA config applied & recomputed','success'); await refreshAll(); } catch(e) { notify('Apply failed: '+e,'error'); } }}>Apply & Recompute</button>
                </div>
                {#if daPreview}
                  <div class="formula-card" style="margin-top:8px"><h4>Preview</h4>
                    {#each daPreview as p}
                      <div class="formula-live">Turn {p.turn_idx}: DA={p.da.toFixed(6)} z={p.da_z.toFixed(1)}σ {p.da_z > (daConfig.k_factor || 1.5) ? 'TRAIN' : ''}</div>
                    {/each}
                  </div>
                {/if}
              </div>
            </div>
          {:else}
            <div class="guidance"><h4>DA Detection</h4>
              <p>Raw DA zone mean (layers 70-80) is the learning signal. Training uses statistical significance: train when a turn's DA z-score exceeds the k-factor threshold.</p>
              <p>Lower k-factor = more sensitive (more training candidates). Higher = stricter (only exceptional turns train).</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadDaTuner}>Load Config</button>
                <button class="action-btn" on:click={() => {activeScreen='research';subScreen='formula';}}>→ Research Panel</button>
                <button class="action-btn" on:click={() => {activeScreen='session';subScreen='overview';}}>→ Session Overview</button>
              </div></div>
          {/if}
        {:else if subScreen === 'preview'}
          <h4 class="sub-h">DA Reclassification Preview</h4>
          {#if daPreview}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{daPreview.before_count ?? '—'}</span><span class="result-label">Before</span></div>
              <div class="result-card"><span class="result-val">{daPreview.after_count ?? '—'}</span><span class="result-label">After</span></div>
              <div class="result-card"><span class="result-val">{daPreview.avg_da?.toFixed(4) ?? '—'}</span><span class="result-label">New Avg DA</span></div>
            </div>
          {:else}<p class="sub-empty">Adjust weights in FORMULA tab, then click Preview to see reclassification.</p>{/if}
        {:else if subScreen === 'patterns'}
          <div class="inline-screen">
            <p class="hyp-intro">Each signal pattern tells a story. Use these to form hypotheses, then test by changing discourse variables.</p>
            <div class="hyp-grid">
              <div class="hyp-card"><span class="hyp-pattern" style="color:#f87171">Quality drop</span><span class="hyp-meaning">Prompt misalignment. <em>Try:</em> simplify prompt or switch mind.</span></div>
              <div class="hyp-card"><span class="hyp-pattern" style="color:#4ade80">Novelty spike</span><span class="hyp-meaning">New territory. <em>Try:</em> follow up — breakthroughs happen here.</span></div>
              <div class="hyp-card"><span class="hyp-pattern" style="color:#a78bfa">Coherence drop</span><span class="hyp-meaning">Mind switch disruption. <em>Try:</em> stay with one mind longer.</span></div>
              <div class="hyp-card"><span class="hyp-pattern" style="color:#f472b6">DA sustained high</span><span class="hyp-meaning">Deep learning window. <em>Action:</em> these become LoRA candidates.</span></div>
              <div class="hyp-card"><span class="hyp-pattern" style="color:#fbbf24">All flat</span><span class="hyp-meaning">Stale discourse. <em>Try:</em> cross domains or provoke.</span></div>
              <div class="hyp-card"><span class="hyp-pattern" style="color:#22d3ee">Quality↑ Novelty↓</span><span class="hyp-meaning">Known territory. <em>Try:</em> push toward model's edge.</span></div>
            </div>
          </div>
        {/if}

      <!-- ════ THEORIES (3 Signal Frames) ════ -->
      {:else if activeScreen === 'theories'}
        {#if subScreen === 'shannon'}
          <h4 class="sub-h">Shannon Frame — Information Theory</h4>
          <p class="sub-desc">6 formulas from <code>signals_legacy.rs:1274–1350</code>. Treats the transformer as a communication channel.</p>
          <div class="cards-grid">
            <div class="formula-card"><h4>Bandwidth (Shannon Entropy)</h4>
              <div class="formula">H = −Σ pᵢ log₂(pᵢ)</div>
              <div class="formula-live">Computed over early layers [0, n/4). pᵢ = mean_abs_v[i] / Σ mean_abs_v. Measures input information capacity.</div></div>
            <div class="formula-card"><h4>Information Compression</h4>
              <div class="formula">C = 1 − H_late / H_early</div>
              <div class="formula-live">Late layers [3n/4, n) entropy vs early layers. High compression = model distilling input to essentials.</div></div>
            <div class="formula-card"><h4>Channel Utilization</h4>
              <div class="formula">U = 1 − mean(sparsity)</div>
              <div class="formula-live">Inverse of average sparsity across all layers. 1.0 = every neuron firing, 0.0 = dead network.</div></div>
            <div class="formula-card"><h4>Signal-to-Noise (dB)</h4>
              <div class="formula">SNR = 20 log₁₀(peak / mean)</div>
              <div class="formula-live">Peak activation vs mean activation across all layers. Higher SNR = cleaner signal separation.</div></div>
            <div class="formula-card"><h4>Novelty (KL Divergence)</h4>
              <div class="formula">N = |Σ pᵢ ln(pᵢ/qᵢ)| / (10n)</div>
              <div class="formula-live">KL divergence between current and previous layer distributions. Clamped [0,1]. First turn defaults to 0.5.</div></div>
            <div class="formula-card"><h4>Redundancy</h4>
              <div class="formula">R = 1 − Novelty</div>
              <div class="formula-live">How much of the current response repeats the previous. High redundancy = stale discourse.</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => subScreen='thermo'}>→ THERMO FRAME</button>
            <button class="action-btn" on:click={() => subScreen='topo'}>→ TOPOLOGY FRAME</button>
            <button class="action-btn" on:click={() => {activeScreen='algorithms';subScreen='layer';}}>→ LAYER STATS</button>
          </div>
        {:else if subScreen === 'thermo'}
          <h4 class="sub-h">Thermodynamic Frame — Energy & Flow</h4>
          <p class="sub-desc">7 formulas from <code>signals_legacy.rs:1385–1451</code>. Treats layers as a heat engine.</p>
          <div class="cards-grid">
            <div class="formula-card"><h4>Layer Energy</h4>
              <div class="formula">E[i] = mean_abs_v[i]² + std_dev[i]²</div>
              <div class="formula-live">Kinetic analog — combines magnitude and variance. Computed per-layer.</div></div>
            <div class="formula-card"><h4>Heat Input</h4>
              <div class="formula">Q_in = Σ E[i] for i ∈ [0, n/4)</div>
              <div class="formula-live">Total energy in early (input) layers. Measures how much the model is "excited" by the prompt.</div></div>
            <div class="formula-card"><h4>Temperature</h4>
              <div class="formula">T = mean(E) across all layers</div>
              <div class="formula-live">Average energy. High T = globally activated network. Low T = quiet, minimal processing.</div></div>
            <div class="formula-card"><h4>Pressure</h4>
              <div class="formula">P = T / V where V = mean(1 − sparsity)</div>
              <div class="formula-live">Energy density. High pressure = lots of energy in few active neurons. Concentrated processing.</div></div>
            <div class="formula-card"><h4>Cooling Rate</h4>
              <div class="formula">dQ = E_mid(prev) − E_mid(curr)</div>
              <div class="formula-live">Mid-layer [n/4, 3n/4) energy change between turns. Positive = model settling. Requires previous snapshot.</div></div>
            <div class="formula-card"><h4>Work Output</h4>
              <div class="formula">W = E_late(curr) − E_late(prev)</div>
              <div class="formula-live">Late-layer [3n/4, n) energy change. Positive = model producing more output energy. The "useful work."</div></div>
            <div class="formula-card"><h4>Equilibrium Distance</h4>
              <div class="formula">d = √(Σ(E[i] − T)² / n)</div>
              <div class="formula-live">Standard deviation of energy distribution. Low = uniform activation (equilibrium). High = uneven processing.</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => subScreen='shannon'}>→ SHANNON FRAME</button>
            <button class="action-btn" on:click={() => subScreen='topo'}>→ TOPOLOGY FRAME</button>
            <button class="action-btn" on:click={() => {activeScreen='layers';subScreen='extremes';}}>→ HOT/COLD LAYERS</button>
          </div>
        {:else if subScreen === 'topo'}
          <h4 class="sub-h">Topological Frame — Manifold Geometry</h4>
          <p class="sub-desc">6 formulas from <code>signals_legacy.rs:1485–1573</code>. Treats the layer-wise std_dev profile as a manifold.</p>
          <div class="cards-grid">
            <div class="formula-card"><h4>Expansion Rate</h4>
              <div class="formula">exp = (σ[n/3] − σ[0]) / (n/3)</div>
              <div class="formula-live">How fast representation space expands in early layers. High = model differentiating features.</div></div>
            <div class="formula-card"><h4>Contraction Rate</h4>
              <div class="formula">con = (σ[n] − σ[2n/3]) / (n/3)</div>
              <div class="formula-live">How fast representation collapses in late layers. Negative = converging to decision.</div></div>
            <div class="formula-card"><h4>Active Dimensions (Participation Ratio)</h4>
              <div class="formula">d_eff = (Σσ)² / (n · Σσ²)</div>
              <div class="formula-live">Effective dimensionality of processing. Low = few layers dominate. High = distributed processing.</div></div>
            <div class="formula-card"><h4>Curvature</h4>
              <div class="formula">κ = mean(|σ[i+1] − 2σ[i] + σ[i−1]|)</div>
              <div class="formula-live">Mean second derivative of std_dev profile. High curvature = sharp transitions between processing regimes.</div></div>
            <div class="formula-card"><h4>Attractor Shift (L2 Distance)</h4>
              <div class="formula">Δa = √(Σ(σ_curr[i] − σ_prev[i])²)</div>
              <div class="formula-live">How far the representation manifold moved between turns. Large shift = model exploring new territory.</div></div>
            <div class="formula-card"><h4>Basin Stability</h4>
              <div class="formula">β = 1 / (1 + std(σ))</div>
              <div class="formula-live">Inverse sensitivity. High stability = model in a deep attractor basin. Low = at a saddle point, easy to perturb.</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => subScreen='shannon'}>→ SHANNON FRAME</button>
            <button class="action-btn" on:click={() => subScreen='thermo'}>→ THERMO FRAME</button>
            <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='model';}}>→ ZONE MAP</button>
          </div>
        {/if}

      <!-- ════ ALGORITHMS (Real Computation Stack) ════ -->
      {:else if activeScreen === 'algorithms'}
        {#if subScreen === 'layer'}
          <h4 class="sub-h">Per-Layer Statistics — 5 Formulas</h4>
          <p class="sub-desc">From <code>signals_legacy.rs:363–403</code>. Computed for every layer on every turn from raw KV cache values.</p>
          <div class="cards-grid">
            <div class="formula-card"><h4>Mean Absolute Key</h4>
              <div class="formula">μ_k = Σ|k| / n_keys</div>
              <div class="formula-live">Average magnitude of key vectors. Measures how strongly the layer is encoding positional/content information.</div></div>
            <div class="formula-card"><h4>Mean Absolute Value</h4>
              <div class="formula">μ_v = Σ|v| / n_values</div>
              <div class="formula-live">Average magnitude of value vectors. The primary activation signal — used by zone aggregation.</div></div>
            <div class="formula-card"><h4>Maximum Absolute</h4>
              <div class="formula">M = max(|x|) for all k, v</div>
              <div class="formula-live">Peak activation across all key-value entries. Used by NE (Norepinephrine) zone as attention signal.</div></div>
            <div class="formula-card"><h4>Sparsity</h4>
              <div class="formula">S = count(|x| &lt; 0.01) / (n_k + n_v)</div>
              <div class="formula-live">Fraction of near-zero elements. High sparsity = many dead neurons. Used by ACh zone (1 − S = attention).</div></div>
            <div class="formula-card"><h4>Standard Deviation</h4>
              <div class="formula">σ = √(Σx²/n − (Σx/n)²)</div>
              <div class="formula-live">Spread of activations. Used by topological frame (expansion, contraction, curvature, basin stability).</div></div>
            <div class="formula-card"><h4>DA Aggregate</h4>
              <div class="formula">DA = 0.5Q + 0.25N + 0.25C</div>
              <div class="formula-live">From <code>eigen-core/da.rs:25–28</code>. All components clamped [0,1]. {#if lastTurn}Current: <strong>{lastTurn.da.toFixed(4)}</strong>. {highCount}/{turns.length} above τ={threshold.toFixed(2)}.{:else}Generate turns to see live values.{/if}</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => subScreen='zones'}>→ ZONE FORMULAS</button>
            <button class="action-btn" on:click={() => {activeScreen='layers';subScreen='table';}}>→ LAYER DATA</button>
            <button class="action-btn" on:click={() => {activeScreen='theories';subScreen='shannon';}}>→ SHANNON FRAME</button>
          </div>
        {:else if subScreen === 'zones'}
          <h4 class="sub-h">Zone Aggregation — 5 Different Formulas</h4>
          <p class="sub-desc">From <code>signals_legacy.rs:1145–1250</code>. Each zone uses a different computation — not just averaging.</p>
          <div class="cards-grid">
            <div class="formula-card" style="border-left:3px solid #22d3ee"><h4 style="color:#22d3ee">GLU (Glutamate) — Sum</h4>
              <div class="formula">GLU = Σ μ_v[i] for i ∈ [0, n/8)</div>
              <div class="formula-live">Raw accumulation of early-layer value magnitudes. Higher = more input encoding activity.</div></div>
            <div class="formula-card" style="border-left:3px solid #4ade80"><h4 style="color:#4ade80">GABA — Delta</h4>
              <div class="formula">GABA = mean(μ_v, curr) − mean(μ_v, prev)</div>
              <div class="formula-live">Change in layers [n/8, n/4) between turns. Positive = increasing inhibition. First turn: −|mean(μ_v)|.</div></div>
            <div class="formula-card" style="border-left:3px solid #fbbf24"><h4 style="color:#fbbf24">ACh — Inverse Sparsity</h4>
              <div class="formula">ACh = 1 − mean(S[i]) for i ∈ [n/4, 5n/8)</div>
              <div class="formula-live">Inverse of average sparsity. High ACh = dense activation in memory layers = strong attention/focus.</div></div>
            <div class="formula-card" style="border-left:3px solid #f87171"><h4 style="color:#f87171">NE — Peak</h4>
              <div class="formula">NE = max(M[i]) for i ∈ [5n/8, 7n/8)</div>
              <div class="formula-live">Maximum of maximum absolutes across amplification layers. A single extreme activation = arousal spike.</div></div>
            <div class="formula-card" style="border-left:3px solid #f472b6"><h4 style="color:#f472b6">DA (Dopamine) — Delta</h4>
              <div class="formula">DA_zone = mean(μ_v, curr) − mean(μ_v, prev)</div>
              <div class="formula-live">Change in layers [7n/8, n) between turns. Positive = model producing more output-layer energy. First turn: mean(μ_v).</div></div>
            <div class="formula-card"><h4>Zone Boundaries (Dynamic)</h4>
              <div class="formula">zones = [0,n/8), [n/8,n/4), [n/4,5n/8), [5n/8,7n/8), [7n/8,n)</div>
              <div class="formula-live">From <code>eigen-core/zones.rs:66–79</code>. Scales proportionally to any model size (8B→80 layers, 70B→80 layers, etc).</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => subScreen='layer'}>→ LAYER STATS</button>
            <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='model';}}>→ ZONE MAP</button>
            <button class="action-btn" on:click={() => {activeScreen='zones';subScreen='combos';}}>→ ZONE COMBOS</button>
          </div>
        {:else if subScreen === 'routing'}
          <h4 class="sub-h">Mind Routing — 6 Algorithms</h4>
          <p class="sub-desc">From <code>minds/router.rs:268–420</code> and <code>math.rs:3–12</code>. Selects which of {MINDS.length} expert minds to activate.</p>
          <div class="cards-grid">
            <div class="formula-card"><h4>1. Query Embedding</h4>
              <div class="formula">q[32] = keyword_map(text)</div>
              <div class="formula-live">Maps input text to 32-dim vector via keyword lookup table. Special detectors: "?" → questioning, "why" → deep questioning, "how to" → builder mode.</div></div>
            <div class="formula-card"><h4>2. Dot Product Scoring</h4>
              <div class="formula">score[i] = Σ q[d] × mind_i[d]</div>
              <div class="formula-live">Raw dot product (NOT normalized — magnitude matters). Each mind has a hand-tuned 32-dim parameter vector.</div></div>
            <div class="formula-card"><h4>3. Softmax with Temperature</h4>
              <div class="formula">P[i] = exp(s[i]/τ) / Σ exp(s[j]/τ)</div>
              <div class="formula-live">Converts scores to probabilities. τ=1.0 default. Higher τ = more uniform distribution = more exploration.</div></div>
            <div class="formula-card"><h4>4. Interaction Effects</h4>
              <div class="formula">a'[i] += Σ M[i,j] × a[j] × w_int</div>
              <div class="formula-live">Mind-mind interaction matrix. Some minds amplify each other, some suppress. w_int=0.3. Renormalized after.</div></div>
            <div class="formula-card"><h4>5. Diversity Bonus</h4>
              <div class="formula">bonus = (1 − mean(cos_sim)) × w_div</div>
              <div class="formula-live">Minds dissimilar to already-selected get boosted. w_div=0.2. Prevents clustering in one domain.</div></div>
            <div class="formula-card"><h4>6. Cosine Similarity</h4>
              <div class="formula">cos(a,b) = (a·b) / (‖a‖ × ‖b‖)</div>
              <div class="formula-live">From <code>math.rs</code>. Universal similarity metric. Clamped [−1,1]. Returns 0 if either norm &lt; 1e-8.</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={() => {activeScreen='minds';subScreen='roster';}}>→ MIND ROSTER ({MINDS.length})</button>
            <button class="action-btn" on:click={() => {activeScreen='minds';subScreen='strategy';}}>→ MIND STRATEGY</button>
            <button class="action-btn" on:click={() => {activeScreen='config';subScreen='lora';}}>→ LoRA CONFIG</button>
          </div>
        {/if}

      <!-- ════ CALIBRATION ════ -->
      {:else if activeScreen === 'calibration'}
        {#if subScreen === 'overview'}
          <h4 class="sub-h">Calibration Dashboard</h4>
          {#if calReadiness}
            <div class="results-grid">
              <div class="result-card"><span class="result-val" style="color:{calReadiness.ready ? '#4ade80' : '#f87171'}">{calReadiness.ready ? 'Ready' : 'Not Ready'}</span><span class="result-label">Readiness</span></div>
              <div class="result-card"><span class="result-val">{calStatus?.sample_count ?? calStatus?.total_samples ?? 0}</span><span class="result-label">Samples</span></div>
              <div class="result-card"><span class="result-val">{calStatus?.ece != null ? calStatus.ece.toFixed(4) : calStatus?.expected_calibration_error != null ? calStatus.expected_calibration_error.toFixed(4) : '—'}</span><span class="result-label">ECE</span></div>
              <div class="result-card"><span class="result-val">{calStatus?.roc_auc?.toFixed(4) ?? '—'}</span><span class="result-label">ROC-AUC</span></div>
            </div>
            {#if calReadiness.message || calReadiness.messages?.length}
              <div class="formula-card"><h4>Readiness Report</h4><div class="formula-live">{calReadiness.message || calReadiness.messages?.join(' • ') || ''}</div></div>
            {/if}
            {#if !calReadiness.ready}
              <div class="guidance" style="border-left-color:#f87171">
                <h4>How to Reach "Ready"</h4>
                <p>Calibration needs prediction/outcome pairs to measure whether the system's confidence scores match reality. Here's how to generate them:</p>
                <ol class="guidance-steps">
                  <li><strong>Run discourse turns</strong> — each turn produces a DA score (the system's prediction of learning quality)</li>
                  <li><strong>Train on high-DA candidates</strong> — this creates a before/after benchmark delta (the actual outcome)</li>
                  <li><strong>Repeat</strong> — the calibrator compares predicted DA vs actual improvement. Once mutual information exceeds threshold, it becomes "usable"</li>
                </ol>
                <div class="guidance-cols">
                  <div class="guidance-col">
                    <h5>Contract Calibration</h5>
                    <p>Binary: "Did learning happen?" Needs {calReadiness.contracts_usable ? '✓ enough' : 'more'} prediction samples. Records (predicted_probability, actual_binary_outcome) pairs.</p>
                  </div>
                  <div class="guidance-col">
                    <h5>Learning Calibration</h5>
                    <p>Continuous: "How much learning?" Needs {calReadiness.learning_usable ? '✓ enough' : 'more'} improvement measurements. Records (predicted_improvement, actual_improvement) pairs.</p>
                  </div>
                </div>
                <div class="guidance-action">Start: Run 10+ discourse turns → Train LoRA → Run 10 more turns → Check readiness again</div>
              </div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ Generate Candidates</button>
                <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ Adjust Threshold</button>
                <button class="action-btn" on:click={loadCalibration}>Refresh</button>
              </div>
            {:else}
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='contracts'}>→ Contract Details</button>
                <button class="action-btn" on:click={() => subScreen='learning'}>→ Learning Details</button>
                <button class="action-btn" on:click={loadCalibration}>Refresh</button>
              </div>
            {/if}
          {:else}<p class="sub-empty">Loading calibration data... <button class="action-btn" on:click={loadCalibration}>Retry</button></p>{/if}
        {:else if subScreen === 'contracts'}
          <h4 class="sub-h">Contract Benchmark — Binary Prediction Calibration</h4>
          <div class="results-grid">
            <div class="result-card"><span class="result-val">{calStatus?.expected_calibration_error?.toFixed(4) ?? calStatus?.ece?.toFixed(4) ?? '—'}</span><span class="result-label">ECE</span></div>
            <div class="result-card"><span class="result-val">{calStatus?.brier_score?.toFixed(4) ?? '—'}</span><span class="result-label">Brier Score</span></div>
            <div class="result-card"><span class="result-val">{calStatus?.roc_auc?.toFixed(4) ?? '—'}</span><span class="result-label">ROC-AUC</span></div>
            <div class="result-card"><span class="result-val">{calStatus?.total_samples ?? '—'}</span><span class="result-label">Samples</span></div>
          </div>
          {#if calContractDetails}
            <div class="results-grid">
              <div class="result-card"><span class="result-val" style="color:#4ade80">{calContractDetails.precision != null ? calContractDetails.precision.toFixed(4) : '—'}</span><span class="result-label">Precision (τ=0.5)</span></div>
              <div class="result-card"><span class="result-val" style="color:#22d3ee">{calContractDetails.recall != null ? calContractDetails.recall.toFixed(4) : '—'}</span><span class="result-label">Recall (τ=0.5)</span></div>
              <div class="result-card"><span class="result-val" style="color:#a78bfa">{calContractDetails.f1 != null ? calContractDetails.f1.toFixed(4) : '—'}</span><span class="result-label">F1 (τ=0.5)</span></div>
              <div class="result-card"><span class="result-val" style="color:#fbbf24">{calContractDetails.optimalThreshold != null ? calContractDetails.optimalThreshold.toFixed(3) : '—'}</span><span class="result-label">Optimal Threshold</span></div>
            </div>
            {#if calContractDetails.optimalF1 != null}
              <div class="formula-card"><h4>Optimal Operating Point</h4><div class="formula">τ* = {calContractDetails.optimalThreshold?.toFixed(3)} → F1 = {calContractDetails.optimalF1?.toFixed(4)}</div><div class="formula-live">The threshold that maximizes F1. Current threshold ({threshold.toFixed(2)}) {Math.abs(threshold - (calContractDetails.optimalThreshold ?? 0.5)) < 0.05 ? 'is near optimal' : 'could be adjusted'}.</div></div>
            {/if}
          {:else}
            <p class="sub-empty">Loading contract metrics... <button class="action-btn" on:click={loadCalibration}>Retry</button></p>
          {/if}
          <div class="dash" style="margin-top:8px">
            <div class="formula-card"><h4>What These Metrics Mean</h4>
              <div class="formula-live"><strong>ECE</strong> — Expected Calibration Error. Lower is better. 0.0 = perfectly calibrated, predictions match reality.<br><strong>Brier Score</strong> — Mean squared error of predictions. Lower is better. 0.0 = perfect, 0.25 = random.<br><strong>ROC-AUC</strong> — Area under ROC curve. Higher is better. 1.0 = perfect discrimination, 0.5 = random.</div></div>
            <div class="formula-card"><h4>Precision / Recall / F1</h4>
              <div class="formula-live"><strong>Precision</strong> — Of predicted positives, how many were correct? High = few false alarms.<br><strong>Recall</strong> — Of actual positives, how many were found? High = few misses.<br><strong>F1</strong> — Harmonic mean of precision and recall. Balanced measure of classification quality.</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={loadCalibration}>Refresh All Metrics</button>
            <button class="action-btn" on:click={() => subScreen='learning'}>→ Learning Calibration</button>
            <button class="action-btn" on:click={() => subScreen='overview'}>→ Overview</button>
          </div>
        {:else if subScreen === 'learning'}
          <h4 class="sub-h">Learning Calibration — Continuous Predictions</h4>
          {#if calLearningDetails}
            <div class="results-grid">
              <div class="result-card">
                <span class="result-val" style="color:{(calLearningDetails.correlation ?? 0) > 0.5 ? '#4ade80' : (calLearningDetails.correlation ?? 0) > 0.2 ? '#fbbf24' : '#f87171'}">{calLearningDetails.correlation != null ? calLearningDetails.correlation.toFixed(4) : '—'}</span>
                <span class="result-label">Pearson Correlation</span>
              </div>
              <div class="result-card"><span class="result-val">{typeof calLearningDetails.mae === 'number' ? calLearningDetails.mae.toFixed(4) : '—'}</span><span class="result-label">MAE</span></div>
              <div class="result-card"><span class="result-val">{calLearningDetails.status?.total_samples ?? '—'}</span><span class="result-label">Samples</span></div>
              <div class="result-card"><span class="result-val" style="color:{calLearningDetails.status?.is_usable ? '#4ade80' : '#f87171'}">{calLearningDetails.status?.is_usable ? 'Usable' : 'Not Usable'}</span><span class="result-label">Status</span></div>
            </div>
            {#if calLearningDetails.status?.mutual_information != null}
              <div class="results-grid">
                <div class="result-card"><span class="result-val">{calLearningDetails.status.mutual_information.toFixed(4)}</span><span class="result-label">Mutual Info</span></div>
                <div class="result-card"><span class="result-val">{calLearningDetails.status.brier_score?.toFixed(4) ?? '—'}</span><span class="result-label">Brier Score</span></div>
                <div class="result-card"><span class="result-val">{calLearningDetails.status.confidence_level?.toFixed(2) ?? '—'}</span><span class="result-label">Confidence</span></div>
              </div>
            {/if}
          {:else}
            <p class="sub-empty">Loading learning calibration... <button class="action-btn" on:click={loadCalibration}>Retry</button></p>
          {/if}
          <div class="dash" style="margin-top:8px">
            <div class="formula-card"><h4>Interpretation</h4>
              <div class="formula-live"><strong>Correlation &gt; 0.7</strong> — Predicted improvements strongly match actual. Signal is reliable.<br><strong>Correlation 0.3–0.7</strong> — Moderate relationship. Predictions directionally correct but noisy.<br><strong>Correlation &lt; 0.3</strong> — Weak signal. Predictions not tracking reality well. Need more data or better features.<br><strong>MAE</strong> — Average magnitude of prediction error. Lower = more accurate continuous predictions.</div></div>
            <div class="formula-card"><h4>How It Works</h4>
              <div class="formula-live">Record (predicted_improvement, actual_improvement) pairs after each training run. The system tracks how well DA-predicted learning matches real benchmark deltas. Once mutual information exceeds threshold, the calibrator is marked "usable."</div></div>
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={loadCalibration}>Refresh</button>
            <button class="action-btn" on:click={() => subScreen='contracts'}>→ Contract Calibration</button>
          </div>
        {/if}

      <!-- ════ COMPETITION ════ -->
      {:else if activeScreen === 'competition'}
        {#if subScreen === 'status'}
          <h4 class="sub-h">Predictor Competition Status</h4>
          {#if competitionData}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{competitionData.best ?? 'None'}</span><span class="result-label">Best Predictor</span></div>
              <div class="result-card"><span class="result-val">{competitionData.total_predictions ?? 0}</span><span class="result-label">Predictions</span></div>
              <div class="result-card"><span class="result-val">{competitionData.predictor_count ?? 0}</span><span class="result-label">Predictors</span></div>
            </div>
          {:else}
            <div class="guidance">
              <h4>Competition Not Initialized</h4>
              <p>The predictor competition pits 5 different signal theories against each other to see which best predicts genuine learning. To get started:</p>
              <ol class="guidance-steps">
                <li><strong>Create a competition</strong> — initializes 5 predictors (biological, information, thermodynamic, topological, architectural)</li>
                <li><strong>Run discourse turns</strong> — each turn generates signals that all 5 predictors evaluate</li>
                <li><strong>Evaluate</strong> — compare which predictor's predictions best matched actual outcomes</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { await competitionCreate(); notify('Competition created','success'); await loadCompetition(); } catch(e) { notify(''+e,'error'); } }}>Create Competition</button>
                <button class="action-btn" on:click={loadCompetition}>Retry Load</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'predictors'}
          <h4 class="sub-h">All Predictors</h4>
          {#if competitionData?.predictors?.length > 0}
            <div class="turn-table">
              {#each competitionData.predictors as p}
                <div class="turn-row"><span class="turn-idx">{p.name}</span><span class="turn-da" class:high={p.accuracy > 0.6}>{(p.accuracy ?? 0).toFixed(3)}</span><span class="turn-sig">Predictions: {p.count ?? 0}</span></div>
              {/each}
            </div>
          {:else}
            <div class="guidance">
              <h4>No Predictor Data Yet</h4>
              <p>Predictors need a competition to be created first, then discourse turns to generate predictions.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { await competitionCreate(); notify('Competition created','success'); await loadCompetition(); } catch(e) { notify(''+e,'error'); } }}>Create Competition</button>
                <button class="action-btn" on:click={() => subScreen='status'}>→ Check Status</button>
              </div>
            </div>
          {/if}
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={async () => { try { await competitionCreate(); notify('Competition created','success'); await loadCompetition(); } catch(e) { notify(''+e,'error'); } }}>Create Competition</button>
            <button class="action-btn" on:click={async () => { try { await competitionClear(); notify('Competition cleared','success'); await loadCompetition(); } catch(e) { notify(''+e,'error'); } }}>Clear</button>
          </div>
        {:else if subScreen === 'compare'}
          <h4 class="sub-h">Head-to-Head Predictor Evaluation</h4>
          <div class="action-grid" style="margin-bottom:8px">
            <button class="action-btn" on:click={async () => { try { competitionEvaluation = await competitionEvaluate(); notify('Evaluation complete: '+competitionEvaluation.evaluations?.length+' predictors','success'); } catch(e) { notify(''+e,'error'); } }}>Run Full Evaluation</button>
            <button class="action-btn" on:click={loadCompetition}>Refresh Status</button>
          </div>
          {#if competitionEvaluation?.evaluations?.length > 0}
            <div class="turn-table">
              <div class="turn-row header">
                <span class="turn-idx">Predictor</span>
                <span class="turn-da">AUC</span>
                <span class="turn-da">Acc</span>
                <span class="turn-da">Prec</span>
                <span class="turn-da">Rec</span>
                <span class="turn-da">F1</span>
                <span class="turn-sig">Cal Error</span>
              </div>
              {#each competitionEvaluation.evaluations.sort((a,b) => (b.auc_roc||0) - (a.auc_roc||0)) as ev, i}
                <div class="turn-row" class:accent-green={i===0}>
                  <span class="turn-idx" class:c-green={i===0}>{i===0?'★ ':''}{ev.predictor_name}</span>
                  <span class="turn-da" style="color:{ev.auc_roc > 0.7 ? '#4ade80' : ev.auc_roc > 0.5 ? '#fbbf24' : '#f87171'}">{(ev.auc_roc??0).toFixed(3)}</span>
                  <span class="turn-da">{(ev.accuracy??0).toFixed(3)}</span>
                  <span class="turn-da">{(ev.precision??0).toFixed(3)}</span>
                  <span class="turn-da">{(ev.recall??0).toFixed(3)}</span>
                  <span class="turn-da">{(ev.f1??0).toFixed(3)}</span>
                  <span class="turn-sig">{(ev.calibration_error??0).toFixed(4)}</span>
                </div>
              {/each}
            </div>
            <div class="formula-card" style="margin-top:8px"><h4>Results ({competitionEvaluation.turn_count} turns evaluated)</h4><div class="formula-live">★ marks the best predictor by AUC-ROC. Green = strong (>0.7), yellow = moderate (>0.5), red = weak. Lower calibration error = better probability estimates.</div></div>
          {:else}
            <div class="guidance"><h4>5 Competing Learning Predictors</h4>
              <p>Each predictor uses a different signal theory to predict whether learning occurred:</p>
              <div class="guidance-cols"><div class="guidance-col"><h5>The Competitors</h5><ul>
                <li><strong>Biological</strong> — NT zone ratios (GLU/GABA, DA/5-HT)</li>
                <li><strong>Information</strong> — Shannon entropy, compression, SNR</li>
                <li><strong>Thermodynamic</strong> — Energy flow, heat/work balance</li></ul></div>
              <div class="guidance-col"><h5>continued</h5><ul>
                <li><strong>Topological</strong> — Manifold curvature, expansion/contraction</li>
                <li><strong>Architectural</strong> — Layer statistics, sparsity patterns</li></ul></div></div>
              <p>Click <strong>Run Full Evaluation</strong> after recording turns to see which theory best predicts actual learning.</p></div>
          {/if}
        {/if}

      <!-- ════ BENCHMARK ════ -->
      {:else if activeScreen === 'benchmark'}
        {#if subScreen === 'summary'}
          <h4 class="sub-h">Benchmark Summary</h4>
          {#if benchmarkData?.stats}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{benchmarkData.count}</span><span class="result-label">Benchmarks</span></div>
              {#each Object.entries(benchmarkData.stats) as [key, val]}
                <div class="result-card"><span class="result-val">{typeof val === 'number' ? val.toFixed(3) : val ?? '—'}</span><span class="result-label">{key}</span></div>
              {/each}
            </div>
          {:else}
            <div class="guidance">
              <h4>No Benchmarks Recorded</h4>
              <p>Benchmarks track session-level signal quality over time. They accumulate as you run discourse and train.</p>
              <ol class="guidance-steps">
                <li><strong>Run discourse turns</strong> — generates signal data that gets benchmarked</li>
                <li><strong>Train on candidates</strong> — creates before/after deltas that are recorded as benchmarks</li>
                <li><strong>Return here</strong> — view percentiles, grades, trends, and outlier detection</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ Generate Candidates</button>
                <button class="action-btn" on:click={loadBenchmark}>Refresh</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'grades'}
          <h4 class="sub-h">Benchmark Grades</h4>
          {#if benchmarkData?.list?.length > 0}
            <div class="turn-table">
              {#each benchmarkData.list as b}
                <div class="turn-row"><span class="turn-idx">{b.name || b.id}</span><span class="turn-da">{b.score?.toFixed(3) ?? '—'}</span><span class="turn-sig">{b.grade ?? ''}</span></div>
              {/each}
            </div>
          {:else}
            <div class="guidance">
              <h4>No Grades Yet</h4>
              <p>Grades are assigned once benchmarks are recorded. Run discourse and train to generate benchmark data, then return here for A–F grading.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='summary'}>→ Check Summary</button>
                <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ Generate Candidates</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'outliers'}
          <h4 class="sub-h">Outlier Detection — Anomalous Turns</h4>
          <div class="action-grid" style="margin-bottom:8px">
            <button class="action-btn" disabled={turns.length < 3} on:click={async () => { try { benchmarkOutlierData = await benchmarkDetectOutliers(turns.map(t => t.da)); notify('Found '+benchmarkOutlierData.count+' outliers','success'); } catch(e) { notify(''+e,'error'); } }}>Detect DA Outliers ({turns.length} turns)</button>
            <button class="action-btn" on:click={() => benchmarkOutlierData = null}>Clear</button>
          </div>
          {#if benchmarkOutlierData}
            <div class="results-grid">
              <div class="result-card"><span class="result-val" style="color:{benchmarkOutlierData.count > 0 ? '#fbbf24' : '#4ade80'}">{benchmarkOutlierData.count}</span><span class="result-label">Outliers Found</span></div>
              <div class="result-card"><span class="result-val">{benchmarkOutlierData.q1?.toFixed(3) ?? '—'}</span><span class="result-label">Q1 (25th)</span></div>
              <div class="result-card"><span class="result-val">{benchmarkOutlierData.q3?.toFixed(3) ?? '—'}</span><span class="result-label">Q3 (75th)</span></div>
              <div class="result-card"><span class="result-val">{benchmarkOutlierData.iqr?.toFixed(3) ?? '—'}</span><span class="result-label">IQR</span></div>
            </div>
            <div class="dash">
              <div class="formula-card"><h4>Fences</h4>
                <div class="formula">Lower: {benchmarkOutlierData.lower_fence?.toFixed(4) ?? '—'} | Upper: {benchmarkOutlierData.upper_fence?.toFixed(4) ?? '—'}</div>
                <div class="formula-live">Values outside [Q1 − 1.5×IQR, Q3 + 1.5×IQR] are flagged as outliers.</div></div>
              <div>
                {#if benchmarkOutlierData.count > 0 && benchmarkOutlierData.indices?.length > 0}
                  <h4 class="sub-h">Outlier Turns</h4>
                  <div class="turn-table">{#each benchmarkOutlierData.indices as idx}{@const t = turns[idx]}{#if t}<div class="turn-row accent-yellow"><span class="turn-idx">#{t.turn_idx}</span><span class="turn-da c-yellow">{t.da.toFixed(3)}</span><span class="turn-sig">Q:{(t.signals?.quality||0).toFixed(2)} N:{(t.signals?.novelty||0).toFixed(2)} C:{(t.signals?.coherence||0).toFixed(2)}</span><span class="turn-tag">{t.da > benchmarkOutlierData.upper_fence ? '↑ HIGH' : '↓ LOW'}</span></div>{/if}{/each}</div>
                {:else}<p class="sub-empty">No outlier turns found — all DA values are within normal range.</p>{/if}
              </div>
            </div>
          {:else}
            <div class="guidance"><h4>IQR-Based Outlier Detection</h4>
              <p>Identifies turns whose DA score falls outside the interquartile range. Outliers may indicate:</p>
              <div class="guidance-cols"><div class="guidance-col"><h5>High Outliers (↑)</h5><ul>
                <li>Breakthrough moments — genuine learning spikes</li>
                <li>Prompt artifacts — unusually good by chance</li>
                <li>Mind synergy — complementary perspectives clicked</li></ul></div>
              <div class="guidance-col"><h5>Low Outliers (↓)</h5><ul>
                <li>Model confusion — badly misaligned prompt</li>
                <li>Mind mismatch — wrong expert for the topic</li>
                <li>System noise — temporary inference degradation</li></ul></div></div>
              <p style="margin-top:6px">{turns.length < 3 ? 'Need at least 3 turns to run outlier detection.' : 'Click "Detect DA Outliers" to analyze.'}</p></div>
          {/if}
        {/if}

      <!-- ════ METACOG ════ -->
      {:else if activeScreen === 'metacog'}
        {#if subScreen === 'metrics'}
          <h4 class="sub-h">Metacognition Assessment</h4>
          <div class="action-grid" style="margin-bottom:8px">
            <button class="action-btn" disabled={!lastTurn} on:click={async () => { try { metacogEvaluation = await metacogEvaluate(lastTurn?.response || ''); notify('Evaluated: Level '+metacogEvaluation.level,'success'); } catch(e) { notify(''+e,'error'); } }}>Evaluate Last Turn</button>
            <button class="action-btn" on:click={() => metacogEvaluation = null}>Clear</button>
          </div>
          {#if metacogEvaluation}
            {@const lvl = metacogEvaluation.level || 'ABSENT'}
            {@const lvlColor = lvl === 'RECURSIVE' ? '#a78bfa' : lvl === 'STRONG' ? '#4ade80' : lvl === 'DEVELOPING' ? '#22d3ee' : lvl === 'EMERGING' ? '#fbbf24' : lvl === 'MINIMAL' ? '#f97316' : '#f87171'}
            <div class="results-grid">
              <div class="result-card bordered" style="--accent:{lvlColor}"><span class="result-val" style="color:{lvlColor}">{lvl}</span><span class="result-label">Level</span></div>
              <div class="result-card"><span class="result-val">{(metacogEvaluation.aggregate ?? 0).toFixed(3)}</span><span class="result-label">Aggregate</span></div>
            </div>
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{(metacogEvaluation.self_modeling ?? 0).toFixed(2)}</span><span class="result-label">Self-Modeling</span></div>
              <div class="result-card"><span class="result-val">{(metacogEvaluation.epistemic ?? 0).toFixed(2)}</span><span class="result-label">Epistemic</span></div>
              <div class="result-card"><span class="result-val">{(metacogEvaluation.learning ?? 0).toFixed(2)}</span><span class="result-label">Learning</span></div>
              <div class="result-card"><span class="result-val">{(metacogEvaluation.uncertainty ?? 0).toFixed(2)}</span><span class="result-label">Uncertainty</span></div>
              <div class="result-card"><span class="result-val">{(metacogEvaluation.recursive ?? 0).toFixed(2)}</span><span class="result-label">Recursive</span></div>
            </div>
            <div class="dash" style="margin-top:4px">
              <div class="formula-card"><h4>Quality Flags</h4><div class="formula-live">
                Coherent: <span style="color:{metacogEvaluation.coherent?'#4ade80':'#f87171'}">{metacogEvaluation.coherent?'Yes':'No'}</span> |
                Specific: <span style="color:{metacogEvaluation.specific?'#4ade80':'#f87171'}">{metacogEvaluation.specific?'Yes':'No'}</span> |
                Deflection: <span style="color:{metacogEvaluation.deflection?'#f87171':'#4ade80'}">{metacogEvaluation.deflection?'Yes':'No'}</span> |
                Generic: <span style="color:{metacogEvaluation.generic_response?'#f87171':'#4ade80'}">{metacogEvaluation.generic_response?'Yes':'No'}</span>
              </div></div>
              <div class="formula-card"><h4>Level Scale</h4><div class="formula-live">
                <span style="color:#f87171">INCOHERENT</span> → <span style="color:#f87171">ABSENT</span> → <span style="color:#f97316">MINIMAL</span> → <span style="color:#fbbf24">EMERGING</span> → <span style="color:#22d3ee">DEVELOPING</span> → <span style="color:#4ade80">STRONG</span> → <span style="color:#a78bfa">RECURSIVE</span>
              </div></div>
            </div>
          {:else}
            <div class="guidance"><h4>5 Metacognitive Dimensions</h4>
              <p>Each response is scored on 5 markers of cognitive self-awareness:</p>
              <div class="guidance-cols"><div class="guidance-col"><ul>
                <li><strong>Self-Modeling</strong> — Does the model reference its own processing?</li>
                <li><strong>Epistemic</strong> — Does it distinguish what it knows vs. doesn't?</li>
                <li><strong>Learning</strong> — Does it recognize when it learned something new?</li></ul></div>
              <div class="guidance-col"><ul>
                <li><strong>Uncertainty</strong> — Does it calibrate confidence appropriately?</li>
                <li><strong>Recursive</strong> — Does it reference its own metacognition?</li></ul></div></div>
              <p>{lastTurn ? 'Click "Evaluate Last Turn" to analyze the most recent response.' : 'Generate discourse turns first, then evaluate responses here.'}</p></div>
          {/if}
        {:else if subScreen === 'probes'}
          <h4 class="sub-h">Metacognitive Probes</h4>
          {#if metacogProbes}
            {#each Object.entries(metacogProbes) as [category, probes]}
              <div class="formula-card" style="margin-bottom:6px"><h4>{category}</h4>
                <div class="formula-live">{#each probes as probe}<div style="margin-bottom:4px">{probe.name}: <em>{probe.description || probe.prompt || ''}</em></div>{/each}</div>
              </div>
            {/each}
          {:else}
            <div class="guidance"><h4>Metacognitive Probes</h4>
              <p>Probes are structured tests that measure specific aspects of metacognition — self-modeling, epistemic awareness, uncertainty calibration, learning recognition, and recursive self-reference.</p>
              <p>Run probes against the model's responses to see how well it tracks its own cognitive processes.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadMetacog}>Load Probes</button>
                <button class="action-btn" on:click={() => subScreen='metrics'}>→ Evaluate a Turn</button>
              </div></div>
          {/if}
        {:else if subScreen === 'empirical'}
          <h4 class="sub-h">Empirical Validation Sessions</h4>
          <div class="results-grid" style="margin-bottom:8px">
            <div class="result-card"><span class="result-val" style="color:{empiricalSessionActive?'#4ade80':'#f87171'}">{empiricalSessionActive?'Active':'Inactive'}</span><span class="result-label">Session</span></div>
            <div class="result-card"><span class="result-val">{metacogEmpiricalStatus?.turn_count ?? '—'}</span><span class="result-label">Rated Turns</span></div>
          </div>
          <div class="action-grid" style="margin-bottom:8px">
            <button class="action-btn" disabled={empiricalSessionActive} on:click={async () => { try { const id = await empiricalInitSession(); empiricalSessionActive = true; metacogEmpiricalStatus = await empiricalGetStatus(); notify('Session started: '+id,'success'); } catch(e) { notify(''+e,'error'); } }}>Start Session</button>
            <button class="action-btn" disabled={!empiricalSessionActive} on:click={async () => { try { empiricalComparison = await empiricalCompareTurns(); notify('Compared '+empiricalComparison?.length+' turns','success'); } catch(e) { notify(''+e,'error'); } }}>Compare Turns</button>
            <button class="action-btn" disabled={!empiricalSessionActive} on:click={async () => { try { await empiricalExportSession(); notify('Session exported','success'); } catch(e) { notify(''+e,'error'); } }}>Export</button>
            <button class="action-btn" disabled={!empiricalSessionActive} on:click={async () => { try { await empiricalClearSession(); empiricalSessionActive = false; empiricalComparison = null; notify('Session cleared','success'); } catch(e) { notify(''+e,'error'); } }}>Clear Session</button>
          </div>
          {#if empiricalComparison?.length > 0}
            <h4 class="sub-h">Turn Comparisons</h4>
            <div class="turn-table">
              <div class="turn-row header">
                <span class="turn-idx">Turn</span>
                <span class="turn-da">LoRA Δ</span>
                <span class="turn-da">K Enrg</span>
                <span class="turn-da">V Enrg</span>
                <span class="turn-da">Metacog</span>
                <span class="turn-sig">Level</span>
              </div>
              {#each empiricalComparison as tc}
                <div class="turn-row">
                  <span class="turn-idx">#{tc.turn}</span>
                  <span class="turn-da">{(tc.total_lora_magnitude??0).toFixed(3)}</span>
                  <span class="turn-da">{(tc.avg_k_energy??0).toFixed(3)}</span>
                  <span class="turn-da">{(tc.avg_v_energy??0).toFixed(3)}</span>
                  <span class="turn-da">{(tc.metacog_aggregate??0).toFixed(3)}</span>
                  <span class="turn-sig">{tc.metacog_level || '—'}</span>
                </div>
              {/each}
            </div>
          {:else}
            <div class="guidance"><h4>Human-in-the-Loop Validation</h4>
              <p>Empirical sessions let you rate turns manually and compare your subjective assessment with automated metrics. The discrepancy reveals measurement blind spots.</p>
              <div class="guidance-cols"><div class="guidance-col"><h5>Workflow</h5><ol>
                <li>Start a session</li>
                <li>Run discourse turns</li>
                <li>Rate each turn (was it good? did the model learn?)</li>
                <li>Compare your ratings with automated DA/metacog scores</li></ol></div>
              <div class="guidance-col"><h5>What to Look For</h5><ul>
                <li><strong>Agreement</strong> — automated scores match your intuition → system is well-calibrated</li>
                <li><strong>False positives</strong> — high DA but you rated low → measurement noise</li>
                <li><strong>False negatives</strong> — low DA but you rated high → missed learning signal</li></ul></div></div></div>
          {/if}
        {/if}

      <!-- ════ CANDIDATES ════ -->
      {:else if activeScreen === 'candidates'}
        {#if subScreen === 'queue'}
          <h4 class="sub-h">Training Candidate Queue</h4>
          {#if turns.length === 0}
            <div class="guidance">
              <h4>No Turns Yet</h4>
              <p>Training candidates come from discourse turns with DA scores above threshold ({threshold.toFixed(2)}). Connect to the MLX server and run discourse to generate turns.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='server';subScreen='panel';}}>→ Connect Server</button>
                <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ Set Threshold</button>
              </div>
            </div>
          {:else}
            <div class="results-grid" style="margin-bottom:8px">
              <div class="result-card"><span class="result-val">{highCount}</span><span class="result-label">Candidates</span></div>
              <div class="result-card"><span class="result-val">{turns.length}</span><span class="result-label">Total Turns</span></div>
              <div class="result-card"><span class="result-val" style="color:{trainingBatchReady?'#4ade80':'#f87171'}">{trainingBatchReady?'Ready':'Not Ready'}</span><span class="result-label">Batch</span></div>
              <div class="result-card"><span class="result-val">{threshold.toFixed(2)}</span><span class="result-label">Threshold</span></div>
            </div>
            <div class="turn-table">{#each turns.filter(t => t.da >= threshold) as t}<div class="turn-row"><span class="turn-idx">#{t.turn_idx}</span><span class="turn-da high">{t.da.toFixed(3)}</span><span class="turn-sig">Q:{(t.signals?.quality||0).toFixed(2)} N:{(t.signals?.novelty||0).toFixed(2)} C:{(t.signals?.coherence||0).toFixed(2)}</span></div>{/each}</div>
          {/if}
        {:else if subScreen === 'batch'}
          <h4 class="sub-h">Batch Configuration & Preview</h4>
          <div class="dash">
            <div>
              <div class="threshold-inline">
                <span class="ctrl-label">Batch Size</span>
                <div class="threshold-row"><input type="range" min="1" max="32" step="1" value={trainingLoopAdvanced?.batch_size || 8} on:input={e => trainingLoopSetBatchSize(parseInt(e.target.value))} class="thr-slider" /><span class="thr-value">{trainingLoopAdvanced?.batch_size || 8}</span></div>
              </div>
              <div class="threshold-inline" style="margin-top:6px">
                <span class="ctrl-label">Variance Factor</span>
                <div class="threshold-row"><input type="range" min="0" max="2" step="0.1" value={1.0} on:input={e => trainingLoopSetVarianceFactor(parseFloat(e.target.value))} class="thr-slider" /><span class="thr-value">1.0</span></div>
              </div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { trainingBatchData = await trainingLoopGetBatch(); notify('Batch loaded: '+(trainingBatchData?.length??0)+' items','success'); } catch(e) { notify(''+e,'error'); } }}>Inspect Batch</button>
                <button class="action-btn" on:click={loadCandidates}>Refresh</button>
              </div>
            </div>
            <div>
              <div class="results-grid">
                <div class="result-card"><span class="result-val" style="color:{trainingBatchReady?'#4ade80':'#f87171'}">{trainingBatchReady?'Ready':'Not Ready'}</span><span class="result-label">Batch Status</span></div>
                <div class="result-card"><span class="result-val">{highCount}</span><span class="result-label">Candidates</span></div>
              </div>
              {#if trainingBatchData?.length > 0}
                <h4 class="sub-h">Batch Preview ({trainingBatchData.length} items)</h4>
                <div class="turn-table">{#each trainingBatchData.slice(0, 20) as item, i}<div class="turn-row"><span class="turn-idx">#{i+1}</span><span class="turn-da high">{typeof item === 'object' ? (item.da ?? item.score ?? '').toString().slice(0,6) : String(item).slice(0,20)}</span></div>{/each}</div>
                {#if trainingBatchData.length > 20}<p class="sub-empty">Showing 20 of {trainingBatchData.length} batch items.</p>{/if}
              {:else if trainingBatchData}
                <div class="guidance">
                  <h4>Batch Empty</h4>
                  <p>Not enough high-DA turns to fill a batch. You need at least {trainingLoopAdvanced?.batch_size || 8} candidates above threshold ({threshold.toFixed(2)}).</p>
                  <div class="action-grid" style="margin-top:8px">
                    <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ Lower Threshold</button>
                    <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ View Queue</button>
                  </div>
                </div>
              {/if}
            </div>
          </div>
        {:else if subScreen === 'actions'}
          <h4 class="sub-h">Training Actions</h4>
          {#if trainingReadiness}
            <div class="results-grid" style="margin-bottom:8px">
              <div class="result-card"><span class="result-val" style="color:{trainingReadiness.ready?'#4ade80':'#f87171'}">{trainingReadiness.ready?'Ready':'Not Ready'}</span><span class="result-label">Readiness</span></div>
              {#if trainingReadiness.candidate_count != null}<div class="result-card"><span class="result-val">{trainingReadiness.candidate_count}</span><span class="result-label">Candidates</span></div>{/if}
              {#if trainingReadiness.message}<div class="result-card span-full"><span class="result-val" style="font-size:12px">{trainingReadiness.message}</span><span class="result-label">Status</span></div>{/if}
            </div>
            {#if !trainingReadiness.ready}
              <div class="guidance" style="border-left-color:#f87171;margin-bottom:8px">
                <h4>Not Ready to Train</h4>
                <p>Training requires candidates (turns with DA above threshold) and a connected MLX server. To get ready:</p>
                <ol class="guidance-steps">
                  <li>Connect to the MLX server</li>
                  <li>Run discourse turns to generate DA signals</li>
                  <li>Accumulate enough high-DA candidates (currently {highCount})</li>
                </ol>
                <div class="action-grid" style="margin-top:8px">
                  <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ View Candidates</button>
                  <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ Adjust Threshold</button>
                  <button class="action-btn" on:click={async () => { try { trainingReadiness = await trainingLoopReadiness(); } catch(e) { notify(''+e,'error'); } }}>Re-check Readiness</button>
                </div>
              </div>
            {/if}
          {:else}
            <div class="guidance">
              <h4>Check Training Readiness</h4>
              <p>Click below to check whether the system has enough data to train a LoRA adapter or extract a steering vector.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { trainingReadiness = await trainingLoopReadiness(); } catch(e) { notify(''+e,'error'); } }}>Check Readiness</button>
                <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ View Candidates</button>
              </div>
            </div>
          {/if}
          <div class="dash">
            <div>
              <h4 class="sub-h" style="color:#4ade80">Primary Actions</h4>
              <div class="action-grid">
                <button class="action-btn" on:click={handleTrain} disabled={highCount===0||!connected}>► Train LoRA ({highCount} candidates)</button>
                <button class="action-btn" on:click={handleSteer} disabled={highCount===0||!connected}>► Extract Steering ({highCount} sources)</button>
                <button class="action-btn" on:click={async () => { try { await trainingLoopSaveModel(); notify('Model saved','success'); } catch(e) { notify(''+e,'error'); } }}>Save Model</button>
                <button class="action-btn" on:click={async () => { try { trainingReadiness = await trainingLoopReadiness(); } catch(e) { notify(''+e,'error'); } }}>Check Readiness</button>
              </div>
            </div>
            <div>
              <h4 class="sub-h" style="color:#fbbf24">Data Management</h4>
              <div class="action-grid">
                <button class="action-btn" on:click={async () => { try { const data = await trainingLoopExport(); const blob = new Blob([JSON.stringify(data,null,2)], {type:'application/json'}); const url = URL.createObjectURL(blob); const a = document.createElement('a'); a.href = url; a.download = 'training-candidates.json'; a.click(); URL.revokeObjectURL(url); notify('Exported training candidates','success'); } catch(e) { notify(''+e,'error'); } }}>Export as JSON</button>
                <button class="action-btn" on:click={async () => { if(confirm('Clear all training candidates?')) { try { await trainingLoopClear(); notify('Candidates cleared','success'); await refreshAll(); } catch(e) { notify(''+e,'error'); } } }}>Clear Candidates</button>
              </div>
              <div class="formula-card" style="margin-top:8px"><h4>Quick Guide</h4><div class="formula-live"><strong>Train</strong> — Creates a LoRA adapter from high-DA candidates. Modifies model weights.<br><strong>Steer</strong> — Extracts a 32-dim identity vector. Modulates behavior without weight changes.<br><strong>Save</strong> — Persists current model state to disk.</div></div>
            </div>
          </div>
        {/if}

      <!-- ════ CONSOLIDATION ════ -->
      {:else if activeScreen === 'consolidation'}
        {#if subScreen === 'modes'}
          <h4 class="sub-h">Consolidation Modes</h4>
          <div class="cards-grid">
            {#each [
              { id: 'signal_modulated', name: 'Signal Modulated', desc: 'NT signals modulate training weights per-layer' },
              { id: 'da_weighted', name: 'DA Weighted', desc: 'Weight examples by DA score — higher DA = more influence' },
              { id: 'uniform', name: 'Uniform', desc: 'Equal weight for all examples above threshold' },
              { id: 'gaba_gated', name: 'GABA Gated', desc: 'Only train when GABA (inhibition) is low — avoid noise' },
              { id: 'zone_specific', name: 'Zone Specific', desc: 'Train specific layer zones based on signal patterns' },
              { id: 'three_phase', name: 'Three Phase', desc: 'Acquisition → Consolidation → Refinement lifecycle' },
            ] as mode}
              <button class="mode-card" class:selected={consolidationMode===mode.id} on:click={() => { consolidationMode = mode.id; }}>
                <h4>{mode.name} {consolidationMode===mode.id?'●':''}</h4>
                <div class="mode-desc">{mode.desc}</div>
              </button>
            {/each}
          </div>
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={async () => { try { await setConsolidationMode(consolidationMode, consolidationThreshold, consolidationGabaGate); notify('Mode set: '+consolidationMode,'success'); } catch(e) { notify(''+e,'error'); } }}>Apply Mode</button>
          </div>
        {:else if subScreen === 'weights'}
          <h4 class="sub-h">NT Training Weights</h4>
          {#each Object.entries(ntWeights) as [nt, weight]}
            <div class="threshold-inline" style="margin-bottom:6px">
              <span class="ctrl-label">{nt.toUpperCase()}</span>
              <div class="threshold-row"><input type="range" min="0" max="2" step="0.1" bind:value={ntWeights[nt]} class="thr-slider" /><span class="thr-value">{weight.toFixed(1)}</span></div>
            </div>
          {/each}
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={async () => { try { await setNtWeights(ntWeights); notify('NT weights applied','success'); } catch(e) { notify(''+e,'error'); } }}>Apply Weights</button>
          </div>
        {:else if subScreen === 'run'}
          <h4 class="sub-h">Run Consolidation</h4>
          <div class="dash">
            <div>
              <div class="results-grid">
                <div class="result-card"><span class="result-val" style="color:{consolidationRunning?'#fbbf24':'#4ade80'}">{consolidationRunning?'Running':'Idle'}</span><span class="result-label">Status</span></div>
                <div class="result-card"><span class="result-val">{consolidationMode}</span><span class="result-label">Mode</span></div>
              </div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" disabled={consolidationRunning} on:click={async () => { try { await triggerConsolidation('default', 'workbench-adapter'); notify('Consolidation started','success'); consolidationRunning = true; } catch(e) { notify(''+e,'error'); } }}>► Trigger Consolidation</button>
                <button class="action-btn" on:click={loadConsolidation}>Refresh Status</button>
              </div>
            </div>
            <div>
              <div class="threshold-inline">
                <span class="ctrl-label">Learning Phase</span>
                <div class="action-grid">
                  {#each ['acquisition', 'consolidation', 'refinement'] as phase}
                    <button class="action-btn" on:click={async () => { try { await setLearningPhase(phase, true); notify('Phase: '+phase,'success'); } catch(e) { notify(''+e,'error'); } }}>{phase}</button>
                  {/each}
                </div>
              </div>
            </div>
          </div>
        {/if}

      <!-- ════ ADAPTERS ════ -->
      {:else if activeScreen === 'adapters'}
        {#if subScreen === 'manage'}
          {#if turns.length === 0}<div class="guidance"><h4>Adapter Management</h4><p>No training candidates yet. Generate discourse turns with DA ≥ {threshold.toFixed(2)} to create candidates, then use TRAIN to produce adapters.</p></div>
          {:else}<AdapterSteering {connected} {turns} {threshold} {status} />{/if}
        {:else if subScreen === 'lifecycle'}
          <h4 class="sub-h">Adapter Lifecycle</h4>
          <div class="formula-steps">
            <div class="step"><strong>1. Discourse</strong> — Expert minds generate turns, each producing DA signals</div>
            <div class="step"><strong>2. Threshold</strong> — Turns with DA ≥ τ ({threshold.toFixed(2)}) become training candidates</div>
            <div class="step"><strong>3. Steering</strong> — STEER extracts a 32-dim identity vector from candidate turns</div>
            <div class="step"><strong>4. LoRA</strong> — TRAIN decomposes the vector into low-rank weight deltas (ΔW = B × A)</div>
            <div class="step"><strong>5. Load</strong> — Adapter is applied to the model, shifting behavior without changing base weights</div>
            <div class="step"><strong>6. Evaluate</strong> — Run more turns to see if the adapter improved discourse quality</div>
          </div>
        {:else if subScreen === 'create'}
          <h4 class="sub-h">Creating Training Candidates</h4>
          <div class="dash">
            <div>
              <div class="results-grid">
                <div class="result-card"><span class="result-val">{threshold.toFixed(2)}</span><span class="result-label">Threshold τ</span></div>
                <div class="result-card"><span class="result-val" style="color:{highCount > 0 ? '#4ade80' : '#f87171'}">{highCount}</span><span class="result-label">Candidates</span></div>
                <div class="result-card"><span class="result-val">{turns.length}</span><span class="result-label">Total Turns</span></div>
                <div class="result-card"><span class="result-val">{turns.length > 0 ? (highCount/turns.length*100).toFixed(1) : 0}%</span><span class="result-label">Rate</span></div>
              </div>
              {#if highCount === 0}
                <div class="guidance" style="margin-top:8px"><p>No candidates yet. To create them:</p><ul>
                  <li>Generate discourse turns with high-quality, novel responses</li>
                  <li>Turns with DA ≥ {threshold.toFixed(2)} automatically become candidates</li>
                  <li>If no turns qualify, try lowering the threshold</li>
                </ul></div>
              {/if}
            </div>
            <div>
              <div class="action-grid">
                <button class="action-btn" on:click={handleTrain} disabled={highCount===0||!connected}>► TRAIN NOW</button>
                <button class="action-btn" on:click={handleSteer} disabled={highCount===0||!connected}>► STEER NOW</button>
                <button class="action-btn" on:click={() => {activeScreen='config';subScreen='threshold';}}>→ ADJUST THRESHOLD</button>
                <button class="action-btn" on:click={() => {activeScreen='algorithms';subScreen='routing';}}>→ ROUTING MATH</button>
                <button class="action-btn" on:click={() => subScreen='lifecycle'}>→ ADAPTER LIFECYCLE</button>
                <button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ VIEW RESULTS</button>
              </div>
            </div>
          </div>
        {/if}

      <!-- ════ CONFIG ════ -->
      {:else if activeScreen === 'config'}
        {#if subScreen === 'threshold'}
          <h4 class="sub-h">DA Threshold (τ)</h4>
          <div class="dash">
            <div class="threshold-inline">
              <div class="threshold-row"><input type="range" min="0.10" max="1.00" step="0.01" value={threshold} on:input={handleThresholdSlider} class="thr-slider" /><span class="thr-value">{threshold.toFixed(2)}</span><span class="thr-stat">{highCount}/{turns.length} above</span></div>
              <div class="results-grid" style="margin-top:12px">
                <div class="result-card"><span class="result-val">{threshold.toFixed(2)}</span><span class="result-label">Threshold τ</span></div>
                <div class="result-card"><span class="result-val">{highCount}</span><span class="result-label">Candidates</span></div>
                <div class="result-card"><span class="result-val">{turns.length > 0 ? (highCount/turns.length*100).toFixed(1) : 0}%</span><span class="result-label">Rate</span></div>
              </div>
            </div>
            <div class="formula-card"><h4>Interpretation</h4>
              <div class="formula-live">Candidate rate: {turns.length > 0 ? (highCount/turns.length*100).toFixed(1) : 0}% — {highCount/Math.max(turns.length,1) < 0.1 ? 'Very selective (may be too strict)' : highCount/Math.max(turns.length,1) > 0.5 ? 'Very permissive (noise risk)' : 'Healthy range (15–35% ideal)'}</div>
              <div class="formula-live" style="margin-top:8px"><strong>Guidelines:</strong><br>&lt;10% — lower τ or improve prompt quality<br>15–35% — optimal training signal<br>&gt;50% — raise τ to select only best turns</div>
              <div class="action-grid" style="margin-top:10px"><button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='queue';}}>→ RESULTS</button><button class="action-btn" on:click={() => subScreen='lora'}>→ LoRA CONFIG</button></div>
            </div>
          </div>
        {:else if subScreen === 'lora'}
          <TrainingConfig />
        {:else if subScreen === 'reference'}
          <h4 class="sub-h">Parameter Reference</h4>
          <div class="cards-grid">
            <div class="formula-card"><h4>Learning Rate</h4><div class="formula">η = 1e-4 (default)</div><div class="formula-live">Controls adaptation speed. Too high → unstable, too low → no change.</div></div>
            <div class="formula-card"><h4>LoRA Rank (r)</h4><div class="formula">r ∈ {'{'}4, 8, 16{'}'}</div><div class="formula-live">Dimensionality of weight deltas. r=4: minimal, r=16: expressive, r=64: overkill.</div></div>
            <div class="formula-card"><h4>Alpha (α)</h4><div class="formula">effective = α / r</div><div class="formula-live">Scaling factor for LoRA output. Higher α → stronger adaptation effect.</div></div>
            <div class="formula-card"><h4>Dropout</h4><div class="formula">p = 0.05–0.10</div><div class="formula-live">Regularization during training. Prevents overfitting to small candidate sets.</div></div>
          </div>
        {/if}

      <!-- ════ 65TH MIND (Emergent) ════ -->
      {:else if activeScreen === 'emergent'}
        {#if subScreen === 'stats'}
          <h4 class="sub-h">Emergent Identity Model Stats</h4>
          {#if emergentModelStats}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{emergentModelStats.turn_count ?? 0}</span><span class="result-label">Turns</span></div>
              <div class="result-card"><span class="result-val">{emergentModelStats.active_concepts ?? 0}</span><span class="result-label">Concepts</span></div>
              <div class="result-card"><span class="result-val">{emergentModelStats.active_dimensions ?? 0}</span><span class="result-label">Dimensions</span></div>
              <div class="result-card"><span class="result-val">{(emergentModelStats.confidence ?? 0).toFixed(3)}</span><span class="result-label">Confidence</span></div>
              <div class="result-card"><span class="result-val">{(emergentModelStats.learning_rate ?? 0).toFixed(4)}</span><span class="result-label">Learning Rate</span></div>
              <div class="result-card"><span class="result-val">{(emergentModelStats.exploration_rate ?? 0).toFixed(4)}</span><span class="result-label">Exploration</span></div>
            </div>
          {:else}
            <div class="guidance">
              <h4>65th Mind — Emergent Identity Model</h4>
              <p>The 41K-parameter emergent model builds an identity from discourse. Concepts and dimensions aren't predefined — they emerge as the model processes turns.</p>
              <ol class="guidance-steps">
                <li><strong>Run discourse</strong> — each turn feeds the emergent model, which discovers concepts and builds dimensions</li>
                <li><strong>Watch concepts emerge</strong> — recurring themes become concept nodes with growing strength</li>
                <li><strong>Extract steering</strong> — the model's learned identity becomes a vector that can steer the LLM</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadEmergent}>Retry Load</button>
                <button class="action-btn" on:click={() => {activeScreen='concepts';subScreen='list';}}>→ View Concepts</button>
                <button class="action-btn" on:click={() => {activeScreen='steering';subScreen='apply';}}>→ Steering</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'sessions'}
          <h4 class="sub-h">Emergent Model Sessions</h4>
          {#if emergentSessions.length > 0}
            <div class="turn-table">
              {#each emergentSessions as s}
                <div class="turn-row"><span class="turn-idx">{s.name || s.id}</span><span class="turn-da">{s.turn_count ?? 0} turns</span></div>
              {/each}
            </div>
          {:else}
            <div class="guidance">
              <h4>No Sessions Yet</h4>
              <p>Sessions track emergent model evolution across discourse runs. Create a new session to start tracking, or the system creates one automatically when processing turns.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { const id = await emergentNewSession(); notify('New session: '+id,'success'); await loadEmergent(); } catch(e) { notify(''+e,'error'); } }}>Create New Session</button>
                <button class="action-btn" on:click={() => subScreen='stats'}>→ Check Stats</button>
              </div>
            </div>
          {/if}
          <div class="action-grid" style="margin-top:8px">
            <button class="action-btn" on:click={async () => { try { const id = await emergentNewSession(); notify('New session: '+id,'success'); await loadEmergent(); } catch(e) { notify(''+e,'error'); } }}>New Session</button>
            <button class="action-btn" on:click={async () => { try { const id = await emergentSessionId(); notify('Current: '+id,'info'); } catch(e) { notify(''+e,'error'); } }}>Current ID</button>
          </div>
        {:else if subScreen === 'controls'}
          <h4 class="sub-h">Model Controls</h4>
          <div class="dash">
            <div>
              <div class="threshold-inline">
                <span class="ctrl-label">Learning Rate</span>
                <div class="threshold-row"><input type="range" min="0.001" max="0.1" step="0.001" bind:value={emergentLearningRate} class="thr-slider" /><span class="thr-value">{emergentLearningRate.toFixed(3)}</span></div>
              </div>
              <div class="threshold-inline" style="margin-top:6px">
                <span class="ctrl-label">Exploration Rate</span>
                <div class="threshold-row"><input type="range" min="0" max="0.5" step="0.01" bind:value={emergentExplorationRate} class="thr-slider" /><span class="thr-value">{emergentExplorationRate.toFixed(2)}</span></div>
              </div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { await emergentSetLearningRate(emergentLearningRate); notify('LR set: '+emergentLearningRate,'success'); } catch(e) { notify(''+e,'error'); } }}>Apply LR</button>
                <button class="action-btn" on:click={async () => { try { await emergentSetExplorationRate(emergentExplorationRate); notify('Exploration set','success'); } catch(e) { notify(''+e,'error'); } }}>Apply Exploration</button>
              </div>
            </div>
            <div>
              <div class="action-grid">
                <button class="action-btn" on:click={async () => { try { await emergentSave(); notify('Model saved','success'); } catch(e) { notify(''+e,'error'); } }}>Save Model</button>
                <button class="action-btn" on:click={async () => { try { await emergentReplay(); notify('Replay complete','success'); await loadEmergent(); } catch(e) { notify(''+e,'error'); } }}>Replay All Turns</button>
                <button class="action-btn" on:click={async () => { try { await emergentPrune(); notify('Pruned','success'); await loadEmergent(); } catch(e) { notify(''+e,'error'); } }}>Prune Dimensions</button>
                <button class="action-btn" on:click={async () => { try { await emergentOrthogonalize(); notify('Orthogonalized','success'); } catch(e) { notify(''+e,'error'); } }}>Orthogonalize</button>
                <button class="action-btn" on:click={async () => { if(confirm('Reset emergent model to empty state?')) { try { await emergentReset(); notify('Model reset','success'); await loadEmergent(); } catch(e) { notify(''+e,'error'); } } }}>Reset Model</button>
              </div>
            </div>
          </div>
        {/if}

      <!-- ════ GENIUS ════ -->
      {:else if activeScreen === 'genius'}
        {#if subScreen === 'overview'}
          <h4 class="sub-h">Genius Matrix Overview</h4>
          {#if geniusMatrixStats}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{geniusMatrixStats.mind_count ?? 64}</span><span class="result-label">Minds</span></div>
              <div class="result-card"><span class="result-val">{geniusMatrixStats.dimension_count ?? 64}</span><span class="result-label">Dimensions</span></div>
              <div class="result-card"><span class="result-val">{geniusMatrixStats.total_elements ?? '—'}</span><span class="result-label">Matrix Elements</span></div>
            </div>
          {:else}
            <div class="guidance">
              <h4>Genius Matrix</h4>
              <p>The 64x64 matrix maps expert minds to cognitive dimensions. Each mind has a hand-tuned parameter vector that defines its strengths.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadGenius}>Retry Load</button>
                <button class="action-btn" on:click={() => subScreen='query'}>→ Query by Dimensions</button>
                <button class="action-btn" on:click={() => {activeScreen='minds';subScreen='roster';}}>→ Mind Roster</button>
              </div>
            </div>
          {/if}
          {#if geniusDimensions.length > 0}
            <h4 class="sub-h" style="margin-top:12px">Top Dimensions</h4>
            <div class="turn-table">{#each geniusDimensions.slice(0,10) as d}<div class="turn-row"><span class="turn-idx">{d.name}</span><span class="turn-da">{d.description || ''}</span></div>{/each}</div>
          {/if}
        {:else if subScreen === 'matrix'}
          <h4 class="sub-h">All {geniusMinds.length} Minds</h4>
          {#if geniusMinds.length > 0}
            <div class="minds-grid">{#each geniusMinds as mind}<div class="mind-card" style="border-left:3px solid #f472b6"><span class="mind-name">{mind.name || mind.slug}</span><span class="mind-domain">{mind.domain || ''}</span></div>{/each}</div>
          {:else}
            <div class="guidance"><h4>Mind Roster</h4>
              <p>The Genius Matrix maps 64 expert minds to 64 cognitive dimensions. Each mind has a hand-tuned parameter vector defining its strengths across dimensions like mathematical rigor, creative synthesis, and systems thinking.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadGenius}>Load Minds</button>
                <button class="action-btn" on:click={() => {activeScreen='minds';subScreen='roster';}}>→ Mind Roster</button>
                <button class="action-btn" on:click={() => subScreen='query'}>→ Query by Dimensions</button>
              </div></div>
          {/if}
        {:else if subScreen === 'query'}
          <h4 class="sub-h">Query the Genius Matrix</h4>
          <div class="dash">
            <div>
              <div class="formula-card"><h4>Dimension Weights</h4><div class="formula-live">Set weights for dimensions you care about. Higher weight = more important. Query finds minds whose parameter vectors best match your weights.</div></div>
              {#if geniusDimensions.length > 0}
                <div class="scroll-col">
                  {#each geniusDimensions.slice(0, 16) as dim}
                    <div class="threshold-inline" style="padding:4px 8px;margin-bottom:2px">
                      <div class="threshold-row">
                        <span class="ctrl-label" style="width:120px;margin:0;flex-shrink:0">{dim.name || dim.id}</span>
                        <input type="range" min="0" max="1" step="0.1" value={geniusQueryWeights[dim.name || dim.id] || 0} on:input={e => { geniusQueryWeights[dim.name || dim.id] = parseFloat(e.target.value); geniusQueryWeights = geniusQueryWeights; }} class="thr-slider" />
                        <span class="thr-value" style="width:28px">{(geniusQueryWeights[dim.name || dim.id] || 0).toFixed(1)}</span>
                      </div>
                    </div>
                  {/each}
                </div>
              {:else}
                <div class="guidance"><h4>Loading Dimensions</h4>
                  <p>Dimension data comes from the Genius Matrix. Each dimension represents a cognitive axis (e.g., mathematical_rigor, creative_synthesis).</p>
                  <div class="action-grid" style="margin-top:8px">
                    <button class="action-btn" on:click={loadGenius}>Load Dimensions</button>
                    <button class="action-btn" on:click={() => subScreen='overview'}>→ Matrix Overview</button>
                  </div></div>
              {/if}
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={async () => { try { geniusQueryResults = await geniusQuery(geniusQueryWeights, 10); notify('Found '+geniusQueryResults?.length+' matches','success'); } catch(e) { notify(''+e,'error'); } }}>Query (Top 10)</button>
                <button class="action-btn" on:click={() => { geniusQueryWeights = {}; geniusQueryResults = null; }}>Reset Weights</button>
              </div>
            </div>
            <div>
              {#if geniusQueryResults?.length > 0}
                <h4 class="sub-h">Best Matching Minds</h4>
                <div class="turn-table">
                  {#each geniusQueryResults as r, i}
                    <div class="turn-row" class:accent-pink={i===0}>
                      <span class="turn-idx" class:c-pink={i===0}>{i+1}</span>
                      <span class="turn-sig" style="font-weight:600;color:var(--text-primary)">{r.name || r.slug}</span>
                      <span class="turn-da high">{r.score?.toFixed(3) ?? '—'}</span>
                    </div>
                  {/each}
                </div>
              {:else}
                <div class="guidance"><h4>How It Works</h4>
                  <p>The Genius Matrix is a 64×64 matrix where rows are expert minds and columns are cognitive dimensions (e.g., mathematical_rigor, creative_synthesis, systems_thinking).</p>
                  <p>Set dimension weights on the left to describe what kind of thinking you need. The query computes a dot product between your weight vector and each mind's 64-dim parameter vector, returning the best matches.</p>
                  <p><strong>Example:</strong> Set "mathematical_rigor" high + "creative_synthesis" high → finds minds strong in both.</p></div>
              {/if}
            </div>
          </div>
        {/if}

      <!-- ════ CONCEPTS ════ -->
      {:else if activeScreen === 'concepts'}
        {#if subScreen === 'list'}
          <h4 class="sub-h">Emerged Concepts ({emergentConcepts.length})</h4>
          {#if emergentConcepts.length > 0}
            {@const activeConcepts = emergentConcepts.filter(c => c.active)}
            <div class="results-grid" style="margin-bottom:8px">
              <div class="result-card"><span class="result-val">{emergentConcepts.length}</span><span class="result-label">Total</span></div>
              <div class="result-card"><span class="result-val" style="color:#4ade80">{activeConcepts.length}</span><span class="result-label">Active</span></div>
              <div class="result-card"><span class="result-val">{emergentConcepts.length - activeConcepts.length}</span><span class="result-label">Inactive</span></div>
              <div class="result-card"><span class="result-val">{activeConcepts.length > 0 ? (activeConcepts.reduce((s,c) => s + (c.strength??0), 0) / activeConcepts.length).toFixed(3) : '—'}</span><span class="result-label">Avg Strength</span></div>
            </div>
            <div class="turn-table">{#each emergentConcepts.sort((a,b) => (b.strength??0) - (a.strength??0)) as c}<div class="turn-row" class:accent-green={c.active}><span class="turn-idx">{c.bigram || c.id}</span><span class="turn-da" class:high={c.active}>{(c.strength ?? 0).toFixed(3)}</span><span class="turn-sig">{c.active ? '● active' : '○ inactive'}</span></div>{/each}</div>
          {:else}
            <div class="guidance"><h4>What Are Concepts?</h4>
              <p>Concepts emerge from discourse — they are not predefined. Each concept is identified by a bigram (two-word pair) and has a strength value that grows as the concept appears in more discourse turns.</p>
              <p>Process turns through the emergent model (65th Mind) to see concepts appear here. Concepts represent recurring themes, patterns, or ideas that the model discovers on its own.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='emergent';subScreen='stats';}}>→ 65th Mind</button>
                <button class="action-btn" on:click={loadConcepts}>Refresh</button>
              </div></div>
          {/if}
        {:else if subScreen === 'dimensions'}
          <h4 class="sub-h">Emerged Dimensions ({emergentDimensions.length})</h4>
          {#if emergentDimensions.length > 0}
            {@const activeDims = emergentDimensions.filter(d => d.active)}
            <div class="results-grid" style="margin-bottom:8px">
              <div class="result-card"><span class="result-val">{emergentDimensions.length}</span><span class="result-label">Total</span></div>
              <div class="result-card"><span class="result-val" style="color:#4ade80">{activeDims.length}</span><span class="result-label">Active</span></div>
              <div class="result-card"><span class="result-val">{activeDims.length > 0 ? (activeDims.reduce((s,d) => s + (d.utility??0), 0) / activeDims.length).toFixed(3) : '—'}</span><span class="result-label">Avg Utility</span></div>
            </div>
            <div class="turn-table">{#each emergentDimensions.sort((a,b) => (b.utility??0) - (a.utility??0)) as d}<div class="turn-row" class:accent-pink={d.active}><span class="turn-idx">{d.id}</span><span class="turn-da" class:high={d.active}>{(d.utility ?? 0).toFixed(3)}</span><span class="turn-sig">{d.active ? '● active' : '○ inactive'}{d.description ? ' — '+d.description : ''}</span></div>{/each}</div>
          {:else}
            <div class="guidance"><h4>What Are Dimensions?</h4>
              <p>Dimensions are the axes along which the emergent model organizes its understanding. Unlike concepts (which are content), dimensions are structural — they define how concepts relate to each other.</p>
              <p>Dimensions emerge as the model processes discourse. Each has a utility score indicating how useful it is for predicting and organizing experience. Low-utility dimensions are candidates for pruning.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => {activeScreen='emergent';subScreen='controls';}}>→ Prune Dimensions</button>
                <button class="action-btn" on:click={loadConcepts}>Refresh</button>
              </div></div>
          {/if}
        {:else if subScreen === 'weights'}
          <h4 class="sub-h">Concept→Dimension Connection Weights</h4>
          {#if connectionWeights?.length > 0}
            <div class="results-grid" style="margin-bottom:8px">
              <div class="result-card"><span class="result-val">{connectionWeights.length}</span><span class="result-label">Connections</span></div>
              <div class="result-card"><span class="result-val">{(connectionWeights.reduce((s,w) => s + Math.abs(w.weight), 0) / connectionWeights.length).toFixed(4)}</span><span class="result-label">Avg |Weight|</span></div>
              <div class="result-card"><span class="result-val">{connectionWeights.filter(w => w.weight > 0).length}</span><span class="result-label">Excitatory (+)</span></div>
              <div class="result-card"><span class="result-val">{connectionWeights.filter(w => w.weight < 0).length}</span><span class="result-label">Inhibitory (−)</span></div>
            </div>
            <div class="turn-table">{#each connectionWeights.sort((a,b) => Math.abs(b.weight) - Math.abs(a.weight)).slice(0,50) as w}<div class="turn-row" class:accent-green={w.weight > 0} class:accent-red={w.weight < 0}><span class="turn-idx">C{w.concept_id} → D{w.dimension_id}</span><span class="turn-da" class:c-green={w.weight > 0} class:c-red={w.weight < 0}>{w.weight > 0 ? '+' : ''}{w.weight.toFixed(4)}</span></div>{/each}</div>
            {#if connectionWeights.length > 50}<p class="sub-empty">Showing top 50 by magnitude of {connectionWeights.length} connections.</p>{/if}
          {:else}
            <div class="guidance"><h4>Connection Weight Matrix</h4>
              <p>This sparse matrix shows how concepts connect to dimensions. Positive weights mean a concept excites a dimension; negative weights mean it inhibits. The weight magnitudes indicate connection strength.</p>
              <p>This is the core of the 41K-parameter emergent model — the learned associations between what the model has experienced (concepts) and how it organizes that experience (dimensions).</p>
              <div class="action-grid" style="margin-top:8px"><button class="action-btn" on:click={loadConcepts}>Load Weights</button></div></div>
          {/if}
        {/if}

      <!-- ════ STEERING ════ -->
      {:else if activeScreen === 'steering'}
        {#if subScreen === 'current'}
          <h4 class="sub-h">Current Steering Vector</h4>
          {#if steeringVector}
            <div class="results-grid">
              <div class="result-card"><span class="result-val">{steeringVector.values?.length ?? 0}</span><span class="result-label">Dimensions</span></div>
              <div class="result-card"><span class="result-val">{(steeringVector.confidence ?? 0).toFixed(3)}</span><span class="result-label">Confidence</span></div>
              <div class="result-card"><span class="result-val">{steeringVector.source || '—'}</span><span class="result-label">Source</span></div>
            </div>
          {:else}
            <div class="guidance">
              <h4>No Steering Vector Active</h4>
              <p>A steering vector modulates the LLM's behavior without changing its weights. It's computed from the emergent model's learned identity.</p>
              <ol class="guidance-steps">
                <li><strong>Go to APPLY tab</strong> — enter a prompt describing the cognitive style you want</li>
                <li><strong>Compute</strong> — the 65th Mind converts your prompt into a steering vector</li>
                <li><strong>Apply to MLX</strong> — the vector biases attention patterns during generation</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='apply'}>→ Apply Steering</button>
                <button class="action-btn" on:click={() => {activeScreen='emergent';subScreen='stats';}}>→ 65th Mind Stats</button>
                <button class="action-btn" on:click={loadSteering}>Refresh</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'apply'}
          <h4 class="sub-h">Apply Steering Vector</h4>
          <div class="dash">
            <div>
              <div class="formula-card"><h4>Compute from Prompt</h4>
                <div class="formula-live">Enter a prompt to compute a steering vector from the emergent model. The vector captures what the 65th Mind learned about this kind of thinking.</div>
                <textarea bind:value={steerPrompt} placeholder="Describe the cognitive style to steer toward..." rows="3" class="wb-textarea"></textarea>
                <div class="action-grid" style="margin-top:8px">
                  <button class="action-btn" disabled={!steerPrompt} on:click={async () => { try { const sv = await emergentSteer(steerPrompt); steeringVector = sv; notify('Steering vector computed','success'); } catch(e) { notify(''+e,'error'); } }}>Compute Vector</button>
                </div>
              </div>
              <div class="formula-card" style="margin-top:8px"><h4>Apply / Remove</h4>
                <div class="action-grid">
                  <button class="action-btn" on:click={async () => { try { await trainingLoopApplySteering('default'); steeringStatus = await getSteeringStatus(); notify('Steering applied to MLX','success'); } catch(e) { notify(''+e,'error'); } }}>Apply to MLX Server</button>
                  <button class="action-btn" on:click={async () => { try { await trainingLoopRemoveSteering(); steeringStatus = await getSteeringStatus(); notify('Steering removed','success'); } catch(e) { notify(''+e,'error'); } }}>Remove Steering</button>
                </div>
              </div>
            </div>
            <div>
              <div class="formula-card"><h4>How Steering Works</h4>
                <div class="formula-live"><strong>1. Compute</strong> — The emergent model converts a prompt into a 32-dim (or 256-dim) identity vector based on its learned concepts and dimensions.<br><br><strong>2. Apply</strong> — The vector is sent to the MLX server which uses it to bias attention patterns during generation. No base weights are modified.<br><br><strong>3. Effect</strong> — Responses shift toward the cognitive style captured in the vector. A "mathematical rigor" vector produces more precise, formal output. A "creative synthesis" vector produces more novel combinations.<br><br><strong>4. Remove</strong> — Instantly removes the steering effect, returning to baseline behavior.</div></div>
              {#if steeringVector}
                <div class="formula-card" style="margin-top:8px"><h4>Active Vector</h4>
                  <div class="formula-live">{steeringVector.values?.length ?? 0} dims | Confidence: {(steeringVector.confidence ?? 0).toFixed(3)} | Source: {steeringVector.source || 'unknown'}</div></div>
              {/if}
            </div>
          </div>
        {:else if subScreen === 'history'}
          <h4 class="sub-h">Steering Status & History</h4>
          {#if steeringStatus}
            <div class="results-grid">
              <div class="result-card"><span class="result-val" style="color:{steeringStatus.active || steeringStatus.applied ? '#4ade80' : '#f87171'}">{steeringStatus.active || steeringStatus.applied ? 'Active' : 'Inactive'}</span><span class="result-label">Steering</span></div>
              {#if steeringStatus.source}<div class="result-card"><span class="result-val" style="font-size:14px">{steeringStatus.source}</span><span class="result-label">Source</span></div>{/if}
              {#if steeringStatus.confidence != null}<div class="result-card"><span class="result-val">{steeringStatus.confidence.toFixed(3)}</span><span class="result-label">Confidence</span></div>{/if}
              {#if steeringStatus.strength != null}<div class="result-card"><span class="result-val">{steeringStatus.strength.toFixed(3)}</span><span class="result-label">Strength</span></div>{/if}
            </div>
            {#if steeringStatus.dimensions || steeringStatus.vector_length}<div class="formula-card"><h4>Vector Details</h4><div class="formula-live">Dimensions: {steeringStatus.dimensions || steeringStatus.vector_length || '—'}</div></div>{/if}
            {#if steeringStatus.applied_at || steeringStatus.timestamp}<div class="formula-card"><h4>Applied At</h4><div class="formula-live">{steeringStatus.applied_at || steeringStatus.timestamp || '—'}</div></div>{/if}
            <!-- Show any additional fields -->
            {#each Object.entries(steeringStatus).filter(([k]) => !['active','applied','source','confidence','strength','dimensions','vector_length','applied_at','timestamp'].includes(k)) as [key, val]}
              {#if val != null && val !== ''}
                <div class="formula-card"><h4>{key.replace(/_/g, ' ')}</h4><div class="formula-live">{typeof val === 'object' ? JSON.stringify(val) : val}</div></div>
              {/if}
            {/each}
          {:else}
            <div class="guidance"><h4>No Steering Data</h4>
              <p>No steering vector has been applied yet. Go to the <strong>APPLY</strong> tab to compute and apply a steering vector.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadSteering}>Refresh</button>
                <button class="action-btn" on:click={() => subScreen='apply'}>→ Apply Steering</button>
              </div></div>
          {/if}
        {/if}

      <!-- ════ MINDS ════ -->
      {:else if activeScreen === 'minds'}
        {#if subScreen === 'roster'}
          <div class="minds-grid">{#each MINDS as mind}<div class="mind-card" style="border-left:3px solid {mind.color}" title={mind.description}><span class="mind-name">{mind.shortName}</span><span class="mind-domain">{mind.domain}</span></div>{/each}</div>
        {:else if subScreen === 'by-domain'}
          <h4 class="sub-h">Minds by Domain</h4>
          {#each Object.entries(mindsByDomain) as [domain, minds]}
            <div class="domain-group"><div class="domain-label">{domain} ({minds.length})</div>
              <div class="minds-grid">{#each minds as mind}<div class="mind-card" style="border-left:3px solid {mind.color}"><span class="mind-name">{mind.shortName}</span></div>{/each}</div></div>
          {/each}
        {:else if subScreen === 'strategy'}
          <h4 class="sub-h">Mind Selection Strategy</h4>
          <div class="guidance-cols"><div class="guidance-col"><h5>When to Switch Minds</h5><ul>
            <li><strong>DA flatlining</strong> — current mind exhausted, try adjacent domain</li>
            <li><strong>Novelty dropping</strong> — conversation too familiar, introduce divergent perspective</li>
            <li><strong>After 5+ turns</strong> — diminishing returns from single perspective</li></ul></div>
          <div class="guidance-col"><h5>Pairing Strategies</h5><ul>
            <li><strong>Complementary</strong> — Shannon (theory) → Feynman (intuition) → Turing (formalism)</li>
            <li><strong>Dialectical</strong> — pair minds that disagree (theory vs. practice)</li>
            <li><strong>Domain crossing</strong> — combine physics + biology + computing perspectives</li></ul></div></div>
          <div class="action-grid" style="margin-top:8px"><button class="action-btn" on:click={() => subScreen='roster'}>→ ROSTER ({MINDS.length} minds)</button><button class="action-btn" on:click={() => subScreen='by-domain'}>→ BY DOMAIN ({Object.keys(mindsByDomain).length} domains)</button><button class="action-btn" on:click={() => {activeScreen='da-tuner';subScreen='patterns';}}>→ SIGNAL PATTERNS</button><button class="action-btn" on:click={() => {activeScreen='research';subScreen='lab';}}>→ RESEARCH LAB</button></div>
        {/if}

      <!-- ════ SERVER (renamed from EXPLORE) ════ -->
      {:else if activeScreen === 'server'}
        {#if subScreen === 'panel'}
          <ExplorePanel {connected} {serverUrl} />
        {:else if subScreen === 'status'}
          <h4 class="sub-h">Connection Status</h4>
          <div class="dash">
            <div>
              <div class="results-grid">
                <div class="result-card"><span class="result-val" style="color:{connected?'#4ade80':'#f87171'}">{connected?'Online':'Offline'}</span><span class="result-label">Connection</span></div>
                <div class="result-card"><span class="result-val">{modelName||'—'}</span><span class="result-label">Model</span></div>
                <div class="result-card"><span class="result-val">{sessionId?.slice(0,8)||'—'}</span><span class="result-label">Session ID</span></div>
                <div class="result-card"><span class="result-val">{turns.length}</span><span class="result-label">Turns</span></div>
              </div>
            </div>
            <div>
              <div class="formula-card"><h4>Server URL</h4><div class="formula">{serverUrl || 'Not configured'}</div></div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='panel'}>→ SERVER PANEL</button>
                <button class="action-btn" on:click={() => refreshAll()} disabled={!connected}>Refresh Data</button>
              </div>
            </div>
          </div>
        {:else if subScreen === 'about'}
          <h4 class="sub-h">About the MLX Server</h4>
          <div class="dash">
            <div>
              <div class="formula-card"><h4>Architecture</h4>
                <div class="formula-live">The MLX Server is a Python process running Apple's MLX framework for GPU-accelerated inference on Apple Silicon. It loads transformer models (Mistral, Qwen) and exposes an HTTP API for the Rust backend to call.</div></div>
              <div class="formula-card"><h4>Signal Pipeline</h4>
                <div class="formula-live"><strong>Prompt</strong> → MLX forward pass → <strong>KV Cache extraction</strong> → Rust signal computation → <strong>6 NT analogs</strong> → DA aggregate → Training decision<br><br>Every generation call returns both the response text AND the raw KV cache tensors. The Rust backend computes per-layer statistics from these tensors, maps them to neurotransmitter zones, and derives the DA learning signal.</div></div>
              <div class="formula-card"><h4>Supported Models</h4>
                <div class="formula-live">Mistral 7B (2411/Fp16) | Qwen 72B | Qwen 32B<br>Models loaded from HuggingFace cache. MLX handles quantization and memory management.</div></div>
            </div>
            <div>
              <div class="formula-card"><h4>Key Endpoints</h4>
                <div class="formula-live"><strong>/v1/completions</strong> — Generate text with KV cache return<br><strong>/v1/chat/completions</strong> — Chat-format generation<br><strong>/v1/embeddings</strong> — Text embeddings<br><strong>/health</strong> — Server health check<br><strong>/model/info</strong> — Current model details<br><strong>/signals/zones</strong> — Zone configuration<br><strong>/signals/verify</strong> — Raw signal verification</div></div>
              <div class="formula-card"><h4>Network</h4>
                <div class="formula-live"><strong>MLX Server</strong>: port 8080 (model inference)<br><strong>Socratic Server</strong>: port 8081 (signal processing)<br><strong>Host</strong>: {serverUrl || '127.0.0.1'}<br><strong>Protocol</strong>: HTTP (local only, no auth needed)</div></div>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='panel'}>→ Server Panel</button>
                <button class="action-btn" on:click={() => subScreen='status'}>→ Connection Status</button>
                <button class="action-btn" on:click={() => {activeScreen='candle';subScreen='status';}}>→ Candle (Rust inference)</button>
              </div>
            </div>
          </div>
        {/if}

      <!-- ════ CANDLE ════ -->
      {:else if activeScreen === 'candle'}
        {#if subScreen === 'status'}
          <h4 class="sub-h">Candle Inference Engine</h4>
          {#if candleEngineStatus}
            <div class="results-grid">
              <div class="result-card"><span class="result-val" style="color:{candleEngineStatus.available?'#4ade80':'#f87171'}">{candleEngineStatus.available?'Available':'Unavailable'}</span><span class="result-label">Engine</span></div>
              <div class="result-card"><span class="result-val" style="color:{candleEngineStatus.model_loaded?'#4ade80':'#f87171'}">{candleEngineStatus.model_loaded?'Loaded':'None'}</span><span class="result-label">Model</span></div>
              <div class="result-card"><span class="result-val">{candleEngineStatus.device || '—'}</span><span class="result-label">Device</span></div>
              {#if candleEngineStatus.model_info}<div class="result-card"><span class="result-val">{candleEngineStatus.model_info.id || '—'}</span><span class="result-label">Model ID</span></div>{/if}
            </div>
            {#if candleZones.length > 0}
              <h4 class="sub-h" style="margin-top:12px">Zone Configuration ({candleZones.length} zones)</h4>
              <div class="turn-table">{#each candleZones as z}<div class="turn-row"><span class="turn-idx">{z.neurotransmitter}</span><span class="turn-da">L{z.start_layer}–{z.end_layer}</span><span class="turn-sig">{z.description || z.name}</span></div>{/each}</div>
            {/if}
          {:else}
            <div class="guidance">
              <h4>Candle Inference Engine</h4>
              <p>Candle is the Rust-native inference backend — no Python required. It runs GGUF-quantized models directly on your hardware.</p>
              <ol class="guidance-steps">
                <li><strong>Check availability</strong> — Candle needs to be compiled and the engine initialized</li>
                <li><strong>Load a model</strong> — go to MODELS tab to select a GGUF model from HuggingFace cache</li>
                <li><strong>Generate</strong> — use the GENERATE tab for inference with signal extraction</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadCandle}>Retry Load</button>
                <button class="action-btn" on:click={() => subScreen='models'}>→ Browse Models</button>
                <button class="action-btn" on:click={() => {activeScreen='server';subScreen='panel';}}>→ MLX Server (alternative)</button>
              </div>
            </div>
          {/if}
        {:else if subScreen === 'models'}
          <h4 class="sub-h">Available GGUF Models</h4>
          {#if candleModels.length > 0}
            <div class="turn-table">{#each candleModels as m}<div class="turn-row">
              <span class="turn-idx">{m.id || m.name}</span>
              <span class="turn-da">{m.size_label || ''}</span>
              <span class="turn-sig" style="color:{m.ready?'#4ade80':'#f87171'}">{m.ready?'● ready':'○ not ready'}</span>
              <button class="action-btn sm" disabled={!m.ready} on:click={async () => { try { await candleLoadModelById(m.id); notify('Loaded: '+m.id,'success'); await loadCandle(); } catch(e) { notify(''+e,'error'); } }}>Load</button>
            </div>{/each}</div>
          {:else}
            <div class="guidance">
              <h4>No GGUF Models Found</h4>
              <p>Candle uses GGUF-quantized models from your HuggingFace cache. To get models:</p>
              <ol class="guidance-steps">
                <li>Download a GGUF model: <code>huggingface-cli download TheBloke/Mistral-7B-v0.1-GGUF</code></li>
                <li>The model will appear in <code>~/.cache/huggingface/</code></li>
                <li>Refresh this page to see it listed</li>
              </ol>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={loadCandle}>Refresh</button>
                <button class="action-btn" on:click={() => {activeScreen='server';subScreen='panel';}}>→ Use MLX Instead</button>
              </div>
            </div>
          {/if}
          {#if candleEngineStatus?.model_loaded}
            <div class="action-grid" style="margin-top:8px">
              <button class="action-btn" on:click={async () => { try { await candleUnloadModel(); notify('Model unloaded','success'); await loadCandle(); } catch(e) { notify(''+e,'error'); } }}>Unload Model</button>
            </div>
          {/if}
        {:else if subScreen === 'generate'}
          <h4 class="sub-h">Candle Generate</h4>
          {#if !candleEngineStatus?.model_loaded}
            <div class="guidance">
              <h4>No Model Loaded</h4>
              <p>Load a GGUF model before generating. Go to the MODELS tab to select and load one.</p>
              <div class="action-grid" style="margin-top:8px">
                <button class="action-btn" on:click={() => subScreen='models'}>→ Load a Model</button>
                <button class="action-btn" on:click={() => subScreen='status'}>→ Check Engine Status</button>
              </div>
            </div>
          {:else}
            <div class="dash">
              <div>
                <textarea bind:value={candlePrompt} placeholder="Enter prompt..." rows="4" class="wb-textarea"></textarea>
                <div class="action-grid" style="margin-top:8px">
                  <button class="action-btn" disabled={candleGenerating||!candlePrompt} on:click={async () => {
                    candleGenerating = true;
                    try {
                      const result = await import('../lib/api.js').then(m => m.candleGenerate([{role:'user',content:candlePrompt}]));
                      candleOutput = result.text;
                      notify(`Generated ${result.token_count} tokens at ${result.tokens_per_second?.toFixed(1)} tok/s`,'success');
                    } catch(e) { notify(''+e,'error'); }
                    finally { candleGenerating = false; }
                  }}>{candleGenerating ? 'Generating...' : '► Generate'}</button>
                </div>
              </div>
              <div>
                {#if candleOutput}
                  <div class="formula-card"><h4>Output</h4><div class="formula-live" style="white-space:pre-wrap">{candleOutput}</div></div>
                {:else}<div class="formula-card"><h4>Output</h4><div class="formula-live">Enter a prompt and click Generate.</div></div>{/if}
              </div>
            </div>
          {/if}
        {/if}

      <!-- ════ LOGS ════ -->
      {:else if activeScreen === 'logs'}
        {#if subScreen === 'all'}
          {#if eventLog.length === 0}<div class="dash"><div class="guidance"><h4>Event Log</h4><p>All system actions are recorded here — connections, training runs, steering extractions, saves, errors. Every interaction is timestamped.</p></div>
            <div class="action-grid"><button class="action-btn" on:click={() => refreshAll()} disabled={!connected}>Refresh Data</button><button class="action-btn" on:click={handleSave} disabled={!connected||turns.length===0}>Export Session</button><button class="action-btn" on:click={() => {activeScreen='session';subScreen='actions';}}>→ SESSION ACTIONS</button><button class="action-btn" on:click={() => {activeScreen='server';subScreen='status';}}>→ CONNECTION STATUS</button></div></div>
          {:else}<div class="log-list">{#each eventLog as evt}<div class="log-entry {evt.type}"><span class="log-time">{evt.ts.toLocaleTimeString('en-US',{hour12:false})}</span><span class="log-type">{evt.type.toUpperCase()}</span><span class="log-msg">{evt.msg}</span></div>{/each}</div>{/if}
        {:else if subScreen === 'errors'}
          <h4 class="sub-h">Errors Only</h4>
          {@const errors = eventLog.filter(e => e.type === 'error')}
          {#if errors.length === 0}<div class="guidance"><h4>No Errors</h4><p>No errors recorded this session. Errors appear when API calls fail, model loading fails, or training encounters issues.</p><div class="action-grid" style="margin-top:8px"><button class="action-btn" on:click={() => subScreen='all'}>→ All Events</button></div></div>
          {:else}<div class="log-list">{#each errors as evt}<div class="log-entry error"><span class="log-time">{evt.ts.toLocaleTimeString('en-US',{hour12:false})}</span><span class="log-type">ERROR</span><span class="log-msg">{evt.msg}</span></div>{/each}</div>{/if}
        {:else if subScreen === 'success'}
          <h4 class="sub-h">Successful Actions</h4>
          {@const successes = eventLog.filter(e => e.type === 'success')}
          {#if successes.length === 0}<div class="guidance"><h4>No Successes Yet</h4><p>Successful actions appear here: training completions, steering applications, model saves, exports.</p><div class="action-grid" style="margin-top:8px"><button class="action-btn" on:click={() => {activeScreen='session';subScreen='actions';}}>→ Session Actions</button><button class="action-btn" on:click={() => {activeScreen='candidates';subScreen='actions';}}>→ Training Actions</button></div></div>
          {:else}<div class="log-list">{#each successes as evt}<div class="log-entry success"><span class="log-time">{evt.ts.toLocaleTimeString('en-US',{hour12:false})}</span><span class="log-type">SUCCESS</span><span class="log-msg">{evt.msg}</span></div>{/each}</div>{/if}
        {/if}
      {/if}

    </div>

  {:else}
    <!-- ═══════ MISSION CONTROL GRID ═══════ -->
    <StatusBar
      {connected} {connecting} {modelName} {sessionId}
      {serverUrl} {turns} {threshold} {status} {saving} {resetting}
      on:connect={connect}
      on:urlChange={handleUrlChange}
      on:refresh={() => refreshAll()}
      on:save={handleSave}
      on:reset={resetSession}
    />

    <div class="mission-control">
      {#each categories as cat}
        <div class="cat-strip" style="--cat: {cat.color}">
          <span class="cat-name">{cat.name}</span>
        </div>
        <div class="tile-row">
          {#each cat.tiles as tile}
            <button
              class="tile"
              class:action-tile={tile.action}
              class:ready={tile.action && highCount > 0 && connected}
              class:flash={flashTile === tile.id}
              style="--cat: {cat.color}"
              disabled={tile.action && (highCount === 0 || !connected)}
              on:click={() => handleTile(tile)}
            >
              <span class="tile-icon">{tile.icon}</span>
              <span class="tile-title">{tile.title}</span>
              <span class="tile-desc">{tile.desc}</span>
              <span class="tile-metric">{metrics[tile.id]}</span>
            </button>
          {/each}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .workbench {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary);
    position: relative;
  }

  /* ── Connect screen ──────────────────────────────────────── */
  .connect-screen { flex: 1; display: flex; align-items: center; justify-content: center; }
  .connect-card { text-align: center; padding: 40px 60px; }
  .connect-icon { font-size: 48px; color: var(--accent-primary); margin-bottom: 12px; }
  .connect-icon.pulsing { animation: slowPulse 3s ease-in-out infinite; }
  @keyframes slowPulse { 0%, 100% { opacity: 0.4; } 50% { opacity: 1; } }
  .connect-card h2 { margin: 0; font-size: 20px; font-weight: 500; color: var(--text-primary); }
  .connect-card p { margin: 8px 0 20px; font-size: 13px; color: var(--text-muted); }
  .connect-btn {
    padding: 10px 32px; border: 1px solid var(--accent-primary);
    border-radius: 8px; background: transparent; color: var(--accent-primary);
    font-size: 14px; font-weight: 600; cursor: pointer; transition: all 0.2s;
  }
  .connect-btn:hover { background: rgba(var(--accent-primary-rgb, 99,102,241), 0.1); }
  .connect-url { display: block; margin-top: 12px; font-size: 11px; font-family: monospace; color: var(--text-disabled); }

  /* ── Mission Control Grid ───────────────────────────────── */
  .mission-control {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--border-primary, #1a1a24);
    gap: 1px;
  }

  .cat-strip {
    flex-shrink: 0;
    padding: 3px 10px;
    background: var(--bg-tertiary, #1a1a24);
    display: flex;
    align-items: center;
  }

  .cat-name {
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--cat);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .tile-row {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1px;
    min-height: 0;
  }

  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 12px 8px;
    background: var(--bg-secondary, #16161e);
    border: none;
    border-top: 2px solid transparent;
    cursor: pointer;
    transition: all 0.15s ease;
    overflow: hidden;
  }

  .tile:hover:not(:disabled) {
    background: var(--bg-tertiary, #1e1e2a);
    border-top-color: var(--cat);
  }

  .tile:active:not(:disabled) {
    background: var(--bg-primary, #0d0d12);
  }

  .tile:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .tile-icon {
    font-size: 26px;
    color: var(--cat);
    line-height: 1;
    transition: transform 0.15s;
  }

  .tile:hover:not(:disabled) .tile-icon {
    transform: scale(1.15);
  }

  .tile-title {
    font-size: 10px;
    font-weight: 800;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--text-muted, #888);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .tile:hover:not(:disabled) .tile-title {
    color: var(--text-primary, #eee);
  }

  .tile-desc {
    font-size: 9px;
    color: var(--text-muted, #777);
    text-align: center;
    line-height: 1.3;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tile-metric {
    font-size: 9px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    color: var(--text-disabled, #555);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  /* Action tiles pulse when candidates available */
  .tile.action-tile.ready {
    animation: readyPulse 2.5s ease-in-out infinite;
  }

  .tile.action-tile.ready .tile-title {
    color: var(--cat);
  }

  @keyframes readyPulse {
    0%, 100% { background: var(--bg-secondary, #16161e); }
    50% { background: rgba(74, 222, 128, 0.06); }
  }

  /* Flash on action tile click */
  .tile.flash {
    animation: tileFlash 0.4s ease-out !important;
  }

  @keyframes tileFlash {
    0% { background: rgba(74, 222, 128, 0.25); }
    100% { background: var(--bg-secondary, #16161e); }
  }

  /* ── Subscreen ──────────────────────────────────────────── */
  .screen-header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px;
    background: var(--bg-tertiary, #1a1a24);
    border-bottom: 2px solid var(--sc);
    flex-shrink: 0;
    min-height: 34px;
  }

  .back-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 3px 10px;
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.1s;
  }

  .back-btn:hover {
    background: var(--bg-secondary);
    color: var(--text-primary);
  }

  .back-arrow { font-size: 14px; line-height: 1; }
  .back-label { font-weight: 500; }

  .screen-title {
    font-size: 14px;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: 0.3px;
  }

  .screen-badge {
    font-size: 10px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    margin-left: auto;
  }

  .screen-body {
    flex: 1;
    overflow-y: auto;
    padding: 6px 8px;
    background: var(--bg-secondary, #16161e);
  }

  /* ── Inline screen common ───────────────────────────────── */
  .inline-screen { width: 100%; }

  .empty-state {
    padding: 32px 12px;
    color: var(--text-disabled, #555);
    font-size: 12px;
    text-align: center;
    font-style: italic;
  }

  /* ── Guidance panels (rich empty states) ─────────────────── */
  .guidance {
    padding: 14px 16px;
    margin-bottom: 12px;
    background: var(--bg-primary, #0d0d12);
    border-radius: 6px;
    border-left: 3px solid var(--text-muted, #555);
  }
  .guidance h4 {
    font-size: 13px; font-weight: 700; color: var(--text-primary);
    margin: 0 0 8px; letter-spacing: 0.3px;
  }
  .guidance h5 {
    font-size: 11px; font-weight: 700; color: var(--text-secondary);
    margin: 0 0 6px; text-transform: uppercase; letter-spacing: 0.5px;
  }
  .guidance p {
    font-size: 12px; color: var(--text-muted); line-height: 1.6; margin: 0 0 10px;
  }
  .guidance ul, .guidance ol {
    margin: 0; padding-left: 18px; font-size: 11px;
    color: var(--text-secondary); line-height: 1.7;
  }
  .guidance li { margin-bottom: 3px; }
  .guidance strong { color: var(--text-primary); }
  .guidance-cols {
    display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin: 10px 0;
  }
  .guidance-col { min-width: 0; }
  .guidance-action {
    font-size: 11px; font-weight: 600; color: var(--accent-primary, #6366f1);
    margin: 10px 0 0; padding: 8px 10px;
    background: rgba(99, 102, 241, 0.06); border-radius: 4px;
  }
  .guidance-steps {
    margin: 0; padding-left: 18px; font-size: 12px;
    color: var(--text-secondary); line-height: 1.8;
  }
  .guidance-steps li { margin-bottom: 4px; }

  @media (max-width: 900px) {
    .guidance-cols { grid-template-columns: 1fr; }
  }

  /* ── Hypotheses ─────────────────────────────────────────── */
  .hyp-intro { font-size: 12px; color: var(--text-muted); line-height: 1.5; margin: 0 0 4px; }
  .hyp-section { margin-bottom: 18px; }
  .signal-bars { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .sig-row { display: flex; align-items: center; gap: 10px; }
  .sig-name { font-size: 11px; font-weight: 600; color: var(--text-muted); width: 70px; flex-shrink: 0; }
  .sig-track { flex: 1; height: 14px; background: var(--bg-primary, #0d0d12); border-radius: 5px; overflow: hidden; }
  .sig-fill { height: 100%; border-radius: 5px; transition: width 0.3s; }
  .sig-val { font-size: 10px; font-family: 'SF Mono', monospace; color: var(--text-secondary); width: 44px; text-align: right; }

  .hyp-verdict {
    margin-top: 10px; padding: 8px 12px; border-radius: 4px;
    font-size: 12px; font-weight: 600; font-family: 'SF Mono', monospace;
  }
  .hyp-verdict.above { background: rgba(74, 222, 128, 0.1); color: #4ade80; }
  .hyp-verdict.below { background: rgba(248, 113, 113, 0.1); color: #f87171; }

  .hyp-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .hyp-card {
    padding: 10px 12px; background: var(--bg-primary, #0d0d12);
    border-radius: 4px; display: flex; flex-direction: column; gap: 4px;
  }
  .hyp-pattern { font-size: 12px; font-weight: 700; }
  .hyp-meaning { font-size: 10px; color: var(--text-muted); line-height: 1.4; }

  .trend-summary {
    font-size: 12px; color: var(--text-secondary);
    font-family: 'SF Mono', monospace; padding: 10px 12px;
    background: var(--bg-primary); border-radius: 4px;
  }
  .trend-dir { font-weight: 700; }

  /* ── Theories ───────────────────────────────────────────── */
  .theory-intro { font-size: 12px; color: var(--text-muted); margin: 0 0 14px; line-height: 1.5; }

  .zone-bar {
    display: flex; gap: 1px; margin-bottom: 18px; border-radius: 4px; overflow: hidden;
  }
  .zone-segment {
    display: flex; flex-direction: column; align-items: center;
    justify-content: center; padding: 14px 4px; gap: 3px; min-height: 56px;
  }
  .zone-nt { font-size: 12px; font-weight: 800; letter-spacing: 0.5px; }
  .zone-range { font-size: 9px; color: var(--text-muted); font-family: 'SF Mono', monospace; }

  .zone-details { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 14px; }
  .zone-row { display: flex; align-items: flex-start; gap: 10px; }
  .zone-dot { width: 10px; height: 10px; border-radius: 50%; flex-shrink: 0; margin-top: 3px; }
  .zone-info { font-size: 12px; color: var(--text-secondary); line-height: 1.5; }
  .zone-fn { color: var(--text-muted); }

  .theory-note {
    font-size: 11px; color: var(--text-muted); padding: 10px 12px;
    background: var(--bg-primary); border-radius: 4px; line-height: 1.5;
  }

  /* ── Algorithms ─────────────────────────────────────────── */
  .formula-card {
    margin-bottom: 12px; padding: 12px 14px;
    background: var(--bg-primary, #0d0d12); border-radius: 4px;
  }
  .formula-card h4 {
    font-size: 12px; font-weight: 700; color: var(--text-primary);
    margin: 0 0 8px; letter-spacing: 0.3px;
  }
  .formula {
    font-size: 14px; font-family: 'SF Mono', 'Fira Code', monospace;
    color: #a78bfa; font-weight: 600; padding: 4px 0;
  }
  .formula-live {
    font-size: 11px; font-family: 'SF Mono', monospace;
    color: var(--text-muted); margin-top: 6px; line-height: 1.5;
  }
  .formula-steps { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .step {
    font-size: 11px; color: var(--text-secondary); padding: 8px 12px;
    border-left: 2px solid var(--border-secondary);
    background: var(--bg-primary, #0d0d12); border-radius: 0 4px 4px 0;
  }

  /* ── Config threshold ───────────────────────────────────── */
  .config-wrap { display: flex; flex-direction: column; gap: 12px; }
  .threshold-inline {
    padding: 10px 12px; background: var(--bg-primary, #0d0d12); border-radius: 4px;
  }
  .ctrl-label {
    font-size: 9px; font-weight: 700; letter-spacing: 0.8px;
    text-transform: uppercase; color: var(--text-disabled); display: block; margin-bottom: 6px;
  }
  .threshold-row { display: flex; align-items: center; gap: 10px; }
  .thr-slider {
    flex: 1; height: 4px; -webkit-appearance: none; appearance: none;
    background: var(--border-secondary); border-radius: 2px; outline: none; cursor: pointer;
  }
  .thr-slider::-webkit-slider-thumb {
    -webkit-appearance: none; width: 14px; height: 14px; border-radius: 50%;
    background: #a78bfa; border: 1px solid rgba(167,139,250,0.6); cursor: pointer;
  }
  .thr-value {
    font-size: 14px; font-weight: 700; font-family: 'SF Mono', monospace;
    color: var(--text-primary); width: 36px;
  }
  .thr-stat { font-size: 11px; font-family: 'SF Mono', monospace; color: #4ade80; }

  /* ── Minds grid ─────────────────────────────────────────── */
  .minds-grid {
    display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 4px;
  }
  .mind-card {
    padding: 8px 10px; background: var(--bg-primary, #0d0d12);
    border-radius: 3px; display: flex; flex-direction: column; gap: 3px;
    transition: background 0.1s;
  }
  .mind-card:hover { background: var(--bg-tertiary, #1e1e2a); }
  .mind-name { font-size: 12px; font-weight: 700; color: var(--text-primary); }
  .mind-domain { font-size: 10px; color: var(--text-muted); }

  /* ── Event log ──────────────────────────────────────────── */
  .log-list { display: flex; flex-direction: column; gap: 2px; }
  .log-entry {
    display: flex; align-items: baseline; gap: 10px;
    padding: 5px 10px; border-radius: 3px; font-size: 11px;
    background: var(--bg-primary, #0d0d12);
  }
  .log-time { font-family: 'SF Mono', monospace; color: var(--text-disabled); flex-shrink: 0; }
  .log-type { font-weight: 700; font-size: 9px; letter-spacing: 0.5px; flex-shrink: 0; width: 48px; }
  .log-entry.success .log-type { color: #4ade80; }
  .log-entry.error .log-type { color: #f87171; }
  .log-entry.info .log-type { color: var(--text-muted); }
  .log-msg { color: var(--text-secondary); }

  /* ── Training results ───────────────────────────────────── */
  .results-grid {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(130px, 1fr)); gap: 8px; margin-bottom: 14px;
  }
  .result-card {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px;
    padding: 14px 8px; background: var(--bg-primary, #0d0d12); border-radius: 4px;
    min-height: 64px;
  }
  .result-val {
    font-size: 18px; font-weight: 700; font-family: 'SF Mono', monospace;
    color: var(--text-primary); word-break: break-word; text-align: center;
  }
  /* Large hero numbers */
  .result-val.lg { font-size: 26px; }
  .result-label {
    font-size: 9px; font-weight: 600; letter-spacing: 0.5px;
    text-transform: uppercase; color: var(--text-muted); text-align: center;
  }
  .result-card.span-full { grid-column: 1 / -1; }
  .result-card.bordered { border-top: 3px solid var(--accent, #a78bfa); }
  .last-turn-card {
    padding: 12px 14px; background: var(--bg-primary); border-radius: 4px;
  }
  .lt-signals { font-size: 11px; font-family: 'SF Mono', monospace; color: var(--text-secondary); }

  /* ── Responsive ─────────────────────────────────────────── */
  @media (max-width: 900px) {
    .tile-row { grid-template-columns: repeat(2, 1fr); }
    .hyp-grid { grid-template-columns: 1fr; }
    .results-grid { grid-template-columns: repeat(2, 1fr); }
  }

  /* ── Toasts ─────────────────────────────────────────────── */
  .toast-stack {
    position: absolute; top: 8px; right: 16px; z-index: 100;
    display: flex; flex-direction: column; gap: 6px; max-width: 380px;
  }
  .toast {
    padding: 6px 12px; border-radius: 6px;
    font-size: 11px; cursor: pointer;
    animation: slideIn 0.25s ease-out;
    backdrop-filter: blur(12px); border: 1px solid;
  }
  .toast.success { background: rgba(74,222,128,0.12); border-color: rgba(74,222,128,0.3); color: #4ade80; }
  .toast.error { background: rgba(248,113,113,0.12); border-color: rgba(248,113,113,0.3); color: #f87171; }
  .toast.info { background: rgba(255,255,255,0.06); border-color: var(--border-secondary); color: var(--text-muted); }
  .toast-icon { font-weight: bold; margin-right: 4px; }
  @keyframes slideIn { from { opacity: 0; transform: translateX(20px); } to { opacity: 1; transform: translateX(0); } }

  /* ── Dashboard layout utilities ────────────────────────── */
  .dash {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    align-items: start;
    align-content: start;
  }

  .dash-3 {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    gap: 8px;
    align-items: start;
    align-content: start;
  }

  .dash-full { grid-column: 1 / -1; }

  .cards-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    align-items: start;
  }

  /* ── Sub-navigation (fractal level-2) ─────────────────── */
  .sub-nav {
    display: flex;
    gap: 1px;
    background: var(--border-primary, #1a1a24);
    flex-shrink: 0;
  }

  .sub-tile {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 6px 8px;
    background: var(--bg-tertiary, #1a1a24);
    border: none;
    border-bottom: 2px solid transparent;
    cursor: pointer;
    transition: all 0.12s;
    min-height: 28px;
  }

  .sub-tile:hover {
    background: var(--bg-secondary, #16161e);
  }

  .sub-tile.active {
    background: var(--bg-secondary, #16161e);
    border-bottom-color: var(--sc);
  }

  .sub-icon {
    font-size: 12px;
    color: var(--text-disabled, #555);
    line-height: 1;
  }

  .sub-tile.active .sub-icon {
    color: var(--sc);
  }

  .sub-title {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--text-muted, #888);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .sub-tile.active .sub-title {
    color: var(--text-primary, #eee);
  }

  /* ── Sub-content typography ───────────────────────────── */
  .sub-h {
    font-size: 13px;
    font-weight: 700;
    color: var(--text-primary);
    margin: 0 0 10px;
    letter-spacing: 0.3px;
  }

  .sub-empty {
    font-size: 12px;
    color: var(--text-disabled, #555);
    font-style: italic;
    padding: 8px 0;
  }

  .sub-desc {
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.5;
    margin: 0 0 10px;
  }

  .mono {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  }

  /* ── Turn table (compact data rows) ──────────────────── */
  .turn-table {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .turn-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 10px;
    background: var(--bg-primary, #0d0d12);
    border-radius: 2px;
    font-size: 11px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  }

  .turn-row:hover {
    background: var(--bg-tertiary, #1e1e2a);
  }

  .turn-idx {
    color: var(--text-disabled, #555);
    width: 100px;
    flex-shrink: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .turn-da {
    font-weight: 600;
    color: var(--text-secondary);
    width: 56px;
    flex-shrink: 0;
    text-align: right;
  }

  .turn-da.high {
    color: #4ade80;
  }

  .turn-sig {
    font-size: 10px;
    color: var(--text-muted, #777);
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .turn-tag {
    font-size: 9px;
    font-weight: 600;
    color: #4ade80;
    flex-shrink: 0;
    min-width: 60px;
    text-align: right;
  }

  /* ── Table header row ─────────────────────────────────── */
  .turn-row.header {
    font-weight: 700;
    color: var(--text-primary);
    background: var(--bg-tertiary, #1a1a24);
    border-bottom: 1px solid var(--border-secondary);
    position: sticky;
    top: 0;
    z-index: 1;
  }

  /* ── Row accent (left border highlight) ────────────────── */
  .turn-row.accent-green { border-left: 3px solid #4ade80; }
  .turn-row.accent-yellow { border-left: 3px solid #fbbf24; }
  .turn-row.accent-pink { border-left: 3px solid #f472b6; }
  .turn-row.accent-red { border-left: 2px solid #f87171; }
  .turn-row.accent-teal { border-left: 2px solid #14b8a6; }

  /* ── Action grid (cross-navigation) ──────────────────── */
  .action-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 6px;
  }

  .action-btn {
    padding: 14px 16px;
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    background: var(--bg-primary, #0d0d12);
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.12s;
    white-space: nowrap;
    text-align: center;
  }

  .action-btn:hover:not(:disabled) {
    background: var(--bg-tertiary, #1e1e2a);
    color: var(--text-primary);
    border-color: var(--text-muted);
  }

  .action-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  /* Inline variant for action buttons inside text */
  .action-btn.inline {
    padding: 4px 10px;
    font-size: 11px;
    display: inline-flex;
    vertical-align: middle;
  }

  /* Small action button for table rows */
  .action-btn.sm {
    padding: 2px 8px;
    font-size: 10px;
  }

  /* ── Textarea ─────────────────────────────────────────── */
  .wb-textarea {
    width: 100%;
    margin-top: 8px;
    background: var(--bg-secondary, #16161e);
    color: var(--text-primary);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    padding: 8px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 11px;
    resize: vertical;
    outline: none;
    transition: border-color 0.15s;
  }
  .wb-textarea:focus {
    border-color: var(--text-muted);
  }

  /* ── Spacing utilities ──────────────────────────────────── */
  .mt-sm { margin-top: 6px; }
  .mt { margin-top: 8px; }
  .mt-md { margin-top: 12px; }
  .mb-sm { margin-bottom: 6px; }
  .mb { margin-bottom: 8px; }

  /* ── Color utility classes ─────────────────────────────── */
  .c-green { color: #4ade80; }
  .c-red { color: #f87171; }
  .c-yellow { color: #fbbf24; }
  .c-teal { color: #22d3ee; }
  .c-purple { color: #a78bfa; }
  .c-pink { color: #f472b6; }
  .c-orange { color: #f97316; }

  /* ── Domain groups (minds by domain) ─────────────────── */
  .domain-group {
    margin-bottom: 14px;
  }

  .domain-label {
    font-size: 11px;
    font-weight: 700;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 6px;
  }

  /* ── Zone signal rows ────────────────────────────────── */
  .zone-signal-grid {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    gap: 6px;
  }

  .zone-signal-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    background: var(--bg-primary, #0d0d12);
    border-radius: 4px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  /* ── Layer groups by zone ────────────────────────────── */
  .zone-layers-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .zone-layer-group {
    background: var(--bg-primary, #0d0d12);
    border-radius: 4px;
    padding: 8px;
  }

  .zone-layer-header {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.3px;
    margin-bottom: 6px;
    padding: 4px 0;
  }

  /* ── Mode picker cards ──────────────────────────────────── */
  .mode-card {
    padding: 12px 14px;
    background: var(--bg-primary, #0d0d12);
    border-radius: 4px;
    border-left: 3px solid transparent;
    cursor: pointer;
    transition: all 0.12s;
    text-align: left;
    border-top: none;
    border-right: none;
    border-bottom: none;
    color: var(--text-primary);
  }
  .mode-card:hover { background: var(--bg-tertiary, #1e1e2a); }
  .mode-card.selected { border-left-color: #4ade80; }
  .mode-card h4 {
    font-size: 12px; font-weight: 700; margin: 0 0 4px;
    letter-spacing: 0.3px;
  }
  .mode-card.selected h4 { color: #4ade80; }
  .mode-card .mode-desc {
    font-size: 11px; font-family: 'SF Mono', monospace;
    color: var(--text-muted); line-height: 1.4;
  }

  /* ── Scrollable column ─────────────────────────────────── */
  .scroll-col {
    max-height: 300px;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--border-secondary) transparent;
  }
  .scroll-col::-webkit-scrollbar { width: 6px; }
  .scroll-col::-webkit-scrollbar-track { background: transparent; }
  .scroll-col::-webkit-scrollbar-thumb { background: var(--border-secondary); border-radius: 3px; }

  @media (max-width: 900px) {
    .sub-nav { flex-wrap: wrap; }
    .dash, .cards-grid, .zone-details, .formula-steps, .zone-signal-grid, .zone-layers-grid { grid-template-columns: 1fr; }
    .dash-3, .hyp-grid { grid-template-columns: 1fr 1fr; }
    .action-grid { grid-template-columns: 1fr 1fr; }
  }
</style>
