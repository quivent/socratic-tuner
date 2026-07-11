<script>
  /**
   * PacketExplorer — Full-page 3D signal packet explorer.
   *
   * Every field, every layer, every signal type visible as discrete bars.
   * Zone labels on ground, layer ticks, field labels on Z axis.
   * Hover shows column highlight + tooltip. Click zooms + opens drill panel.
   * Drill panel: all fields + neighbor sparklines + cross-signal context.
   * Auto-loads latest session + turn on mount.
   *
   * No particles. No auto-rotate. No fog. No bloom. Data only.
   */
  import { onMount, onDestroy, tick } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
  import { ttListPacketSessions, ttListPackets, ttLoadPacket } from '../lib/torchTunerApi.js';
  import { ZONE_COLORS, ZONE_RANGES, ZONE_ORDER, zoneForLayer } from '../lib/zoneConstants.js';

  const SIGNAL_SECTIONS = [
    { key: 'layer_stats',        label: 'KV Cache',      color: '#4ade80', short: 'KV',   alias: null },
    { key: 'attn_stats',         label: 'Attention',      color: '#fb923c', short: 'Attn', alias: 'attention_stats' },
    { key: 'residual_stats',     label: 'Residual',       color: '#a78bfa', short: 'Res',  alias: null },
    { key: 'gate_stats',         label: 'MLP Gate',       color: '#2dd4bf', short: 'Gate', alias: null },
    { key: 'rmsnorm_stats',      label: 'RMS Norm',       color: '#94a3b8', short: 'RMS',  alias: null },
    { key: 'q_proj_stats',       label: 'Q Projection',   color: '#60a5fa', short: 'QPrj', alias: null },
    { key: 'logit_lens_stats',   label: 'Logit Lens',     color: '#fbbf24', short: 'LgL',  alias: null },
    { key: 'entropy_lens_stats', label: 'Entropy Lens',   color: '#e879f9', short: 'EL',   alias: null },
    { key: 'spectral_stats',     label: 'Spectral',       color: '#38bdf8', short: 'Spec', alias: null },
  ];

  // ── Data state ────────────────────────────────────────────────────────
  let sessions = [];
  let loading = false;
  let error = null;
  let selectedSessionId = null;
  let turns = [];
  let loadingTurns = false;
  let selectedTurnIdx = null;
  let selectedTurnMeta = null;
  let loadedInternals = null;
  let loadingPacket = false;

  // ── View state ────────────────────────────────────────────────────────
  let view = 'terrain';
  let selectedSignalType = null;
  let expandedSections = {};
  let sidebarCollapsed = false;

  // ── Drill panel ───────────────────────────────────────────────────────
  let drillData = null;

  // ── Heatmap state ─────────────────────────────────────────────────────
  let heatmapCanvas;
  let heatmapHover = null;

  // ── Profiles state ────────────────────────────────────────────────────
  let profilesEl;
  let profileHoverLayer = -1;

  // ── THREE.js terrain state ────────────────────────────────────────────
  let terrainCanvas;
  let tRenderer, tScene, tCamera, tControls;
  let tAnimId;
  let tInitialized = false;
  let terrainGroup;
  let tPillars = [];
  let tHoveredMesh = null;
  let tSelectedMesh = null;
  let hoverColumnLine = null;
  let tTerrainTotalZ = 0;
  let cameraAnimFrame = null;
  let tTooltipVisible = false;
  let tTooltipText = '';
  let tTooltipX = 0;
  let tTooltipY = 0;
  let tHoverRafPending = false;
  let pendingTerrainEvent = null;
  const tRaycaster = new THREE.Raycaster();
  const tMouse = new THREE.Vector2();

  // Terrain geometry constants
  const LAYER_SP = 0.5;
  const FIELD_ROW_SP = 0.55;
  const SECTION_GAP = 1.8;
  const MAX_H = 6.0;

  const zoneThreeColors = {};
  for (const [name, hex] of Object.entries(ZONE_COLORS)) {
    zoneThreeColors[name] = new THREE.Color(parseInt(hex.slice(1), 16));
  }

  // ── Format helpers ────────────────────────────────────────────────────
  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (typeof v !== 'number') return String(v);
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.01) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(6);
    return v.toExponential(2);
  }
  function fmtBytes(bytes) {
    if (bytes == null) return '\u2014';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1048576) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / 1048576).toFixed(1)} MB`;
  }
  function fmtDate(ts) {
    if (!ts) return '';
    try {
      const d = new Date(ts);
      return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
        + ' ' + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
    } catch { return ts; }
  }
  function fmtDuration(s) {
    if (s == null) return '\u2014';
    return s < 60 ? `${s.toFixed(1)}s` : `${Math.floor(s/60)}m ${(s%60).toFixed(0)}s`;
  }
  function truncate(s, max) { return !s ? '' : s.length > max ? s.slice(0, max) + '\u2026' : s; }
  function fmtCompact(v) {
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 1) return v.toFixed(2);
    if (abs >= 0.01) return v.toFixed(3);
    if (abs >= 0.001) return v.toFixed(4);
    return v.toExponential(1);
  }
  function hexToRgb(hex) {
    const m = hex.match(/^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i);
    return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [96, 165, 250];
  }

  // ── Sprite helper ─────────────────────────────────────────────────────
  function makeTextSprite(text, color, fontSize, w, h) {
    const c = document.createElement('canvas');
    c.width = w; c.height = h;
    const ctx = c.getContext('2d');
    ctx.font = `bold ${fontSize}px monospace`;
    ctx.fillStyle = color;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, w / 2, h / 2);
    const tex = new THREE.CanvasTexture(c);
    return new THREE.SpriteMaterial({ map: tex, transparent: true, depthTest: false });
  }

  // ── Data loading ──────────────────────────────────────────────────────
  async function loadSessions() {
    loading = true; error = null;
    try { sessions = await ttListPacketSessions(); }
    catch (e) { error = e.toString(); sessions = []; }
    finally { loading = false; }
  }

  async function selectSession(sid) {
    selectedSessionId = sid;
    selectedTurnIdx = null; loadedInternals = null; selectedTurnMeta = null;
    expandedSections = {}; selectedSignalType = null; drillData = null;
    loadingTurns = true;
    try { turns = await ttListPackets(sid); }
    catch (e) { error = e.toString(); turns = []; }
    finally { loadingTurns = false; }
  }

  async function selectTurn(turn) {
    if (selectedTurnIdx === turn.turn_idx) return;
    selectedTurnIdx = turn.turn_idx;
    selectedTurnMeta = turn;
    loadingPacket = true; expandedSections = {}; drillData = null;
    try {
      loadedInternals = await ttLoadPacket(selectedSessionId, turn.turn_idx);
      const p = presentSections(loadedInternals);
      if (p.length > 0 && !selectedSignalType) selectedSignalType = p[0].key;
    }
    catch (e) { error = e.toString(); loadedInternals = null; }
    finally { loadingPacket = false; }
  }

  // ── Signal introspection ──────────────────────────────────────────────
  function presentSections(data) {
    if (!data) return [];
    return SIGNAL_SECTIONS.filter(s => {
      const arr = data[s.key] || (s.alias && data[s.alias]);
      return Array.isArray(arr) && arr.length > 0;
    });
  }
  function sectionData(data, section) {
    if (!data || !section) return [];
    const s = typeof section === 'string' ? SIGNAL_SECTIONS.find(x => x.key === section) : section;
    if (!s) return [];
    return data[s.key] || (s.alias && data[s.alias]) || [];
  }
  function discoverColumns(arr) {
    if (!arr || arr.length === 0) return [];
    return Object.keys(arr[0]).filter(k => typeof arr[0][k] === 'number' && k !== 'layer_idx');
  }
  function zoneRowBg(li) {
    if (li == null) return 'transparent';
    const c = ZONE_COLORS[zoneForLayer(li)];
    return c ? c + '0a' : 'transparent';
  }

  // ══════════════════════════════════════════════════════════════════════
  // THREE.js TERRAIN
  // ══════════════════════════════════════════════════════════════════════

  function initTerrainDeferred() {
    if (tInitialized || !terrainCanvas) return;
    if (!terrainCanvas.clientWidth || !terrainCanvas.clientHeight) {
      const ro = new ResizeObserver(() => {
        if (terrainCanvas.clientWidth > 0 && terrainCanvas.clientHeight > 0) {
          ro.disconnect();
          doInitTerrain();
        }
      });
      ro.observe(terrainCanvas);
      return;
    }
    doInitTerrain();
  }

  function doInitTerrain() {
    if (tInitialized) return;
    tInitialized = true;
    initTerrainScene();
    if (loadedInternals) buildTerrain();
    animateTerrain();
    window.addEventListener('resize', onTerrainResize);
  }

  function initTerrainScene() {
    const w = terrainCanvas.clientWidth;
    const h = terrainCanvas.clientHeight;

    tScene = new THREE.Scene();
    tScene.background = new THREE.Color(0x0a0a10);

    tCamera = new THREE.PerspectiveCamera(45, w / h, 0.1, 500);
    tCamera.position.set(28, 12, 28);

    tRenderer = new THREE.WebGLRenderer({ canvas: terrainCanvas, antialias: true, alpha: false });
    tRenderer.setSize(w, h);
    tRenderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    tRenderer.toneMapping = THREE.NoToneMapping;

    tControls = new OrbitControls(tCamera, terrainCanvas);
    tControls.enableDamping = true;
    tControls.dampingFactor = 0.08;
    tControls.target.set(20, 1, 8);
    tControls.minDistance = 3;
    tControls.maxDistance = 120;
    tControls.maxPolarAngle = Math.PI * 0.85;

    // Clean functional lighting — high ambient for readable edges
    tScene.add(new THREE.AmbientLight(0xdddde8, 0.7));
    const dir = new THREE.DirectionalLight(0xffffff, 0.6);
    dir.position.set(15, 35, 25);
    tScene.add(dir);
    const dir2 = new THREE.DirectionalLight(0x8888cc, 0.2);
    dir2.position.set(-10, 20, -10);
    tScene.add(dir2);

    terrainGroup = new THREE.Group();
    tScene.add(terrainGroup);
  }

  function clearTerrainGroup() {
    if (!terrainGroup) return;
    terrainGroup.traverse(obj => {
      if (obj.geometry) obj.geometry.dispose();
      if (obj.material) {
        if (Array.isArray(obj.material)) obj.material.forEach(m => m.dispose());
        else obj.material.dispose();
      }
    });
    terrainGroup.clear();
    tPillars = [];
    tHoveredMesh = null;
    tSelectedMesh = null;
    hoverColumnLine = null;
  }

  function buildTerrain() {
    clearTerrainGroup();
    const sections = presentSections(loadedInternals);
    if (sections.length === 0) return;

    // Compute Z layout: each section gets rows for its fields, with gaps between sections
    let zCursor = 0;
    const sectionLayouts = [];
    for (const section of sections) {
      const arr = sectionData(loadedInternals, section);
      const cols = discoverColumns(arr);
      const zStart = zCursor;
      sectionLayouts.push({ section, cols, zStart, fieldCount: cols.length });
      zCursor += cols.length * FIELD_ROW_SP + SECTION_GAP;
    }
    tTerrainTotalZ = zCursor - SECTION_GAP;

    const totalX = 79 * LAYER_SP;
    const centerX = totalX / 2;
    const centerZ = tTerrainTotalZ / 2;

    // Camera positioned to see all data from a readable angle
    const camDist = Math.max(totalX, tTerrainTotalZ) * 0.6;
    tCamera.position.set(centerX + camDist * 0.3, camDist * 0.45, centerZ + camDist * 0.5);
    tControls.target.set(centerX, 0, centerZ);

    buildGroundPlane(totalX, tTerrainTotalZ, centerZ);
    buildZoneBoundaryLines(tTerrainTotalZ, centerZ);
    buildZoneLabels(centerZ);
    buildLayerAxis(centerZ);
    buildAllPillars(sectionLayouts);
    buildSectionLabelsAndFields(sectionLayouts);
    buildSectionDividers(sectionLayouts, totalX);
  }

  function buildGroundPlane(totalX, totalZ, centerZ) {
    for (const zone of ZONE_RANGES) {
      const x1 = zone.start * LAYER_SP;
      const width = (zone.end - zone.start) * LAYER_SP;
      const depth = totalZ + 4;
      const zc = zoneThreeColors[zone.name];

      const geom = new THREE.PlaneGeometry(width, depth);
      const mat = new THREE.MeshStandardMaterial({
        color: zc.clone().multiplyScalar(0.08),
        emissive: zc.clone().multiplyScalar(0.02),
        transparent: true, opacity: 0.4, side: THREE.DoubleSide,
      });
      const plane = new THREE.Mesh(geom, mat);
      plane.rotation.x = -Math.PI / 2;
      plane.position.set(x1 + width / 2, -0.01, centerZ);
      terrainGroup.add(plane);
    }
  }

  function buildZoneBoundaryLines(totalZ, centerZ) {
    for (const b of [10, 20, 50, 70]) {
      const x = b * LAYER_SP;
      const zc = zoneThreeColors[zoneForLayer(b)];
      const geom = new THREE.BufferGeometry().setFromPoints([
        new THREE.Vector3(x, 0, centerZ - totalZ / 2 - 1.5),
        new THREE.Vector3(x, 0, centerZ + totalZ / 2 + 1.5),
      ]);
      terrainGroup.add(new THREE.Line(geom,
        new THREE.LineBasicMaterial({ color: zc, transparent: true, opacity: 0.4 })));
    }
  }

  function buildZoneLabels(centerZ) {
    for (const zone of ZONE_RANGES) {
      const x = ((zone.start + zone.end) / 2) * LAYER_SP;
      const mat = makeTextSprite(zone.name, ZONE_COLORS[zone.name], 28, 128, 48);
      mat.opacity = 0.4;
      const sprite = new THREE.Sprite(mat);
      sprite.scale.set(3, 1, 1);
      sprite.position.set(x, 0.05, centerZ);
      terrainGroup.add(sprite);
    }
  }

  function buildLayerAxis(centerZ) {
    for (let l = 0; l <= 79; l += 10) {
      const x = l * LAYER_SP;
      // Tick line
      const geom = new THREE.BufferGeometry().setFromPoints([
        new THREE.Vector3(x, 0, -1),
        new THREE.Vector3(x, 0, -2),
      ]);
      terrainGroup.add(new THREE.Line(geom,
        new THREE.LineBasicMaterial({ color: 0x555555, transparent: true, opacity: 0.6 })));
      // Label
      const mat = makeTextSprite(String(l), '#777', 22, 64, 32);
      const sprite = new THREE.Sprite(mat);
      sprite.scale.set(1.2, 0.6, 1);
      sprite.position.set(x, 0.2, -2.5);
      terrainGroup.add(sprite);
    }
    // "Layer" axis label
    const axMat = makeTextSprite('Layer \u2192', '#555', 18, 128, 32);
    const axSprite = new THREE.Sprite(axMat);
    axSprite.scale.set(3, 0.8, 1);
    axSprite.position.set(79 * LAYER_SP / 2, 0.2, -3.5);
    terrainGroup.add(axSprite);
  }

  function buildSectionLabelsAndFields(sectionLayouts) {
    for (const { section, cols, zStart } of sectionLayouts) {
      // Section label (left side)
      const sectionZ = zStart + (cols.length - 1) * FIELD_ROW_SP / 2;
      const sMat = makeTextSprite(section.label, section.color, 22, 200, 40);
      sMat.opacity = 0.65;
      const sSprite = new THREE.Sprite(sMat);
      sSprite.scale.set(4.5, 0.9, 1);
      sSprite.position.set(-3, 0.3, sectionZ);
      terrainGroup.add(sSprite);

      // Field name labels (left side, smaller)
      for (let ci = 0; ci < cols.length; ci++) {
        const label = cols[ci].length > 10 ? cols[ci].slice(0, 10) : cols[ci];
        const fMat = makeTextSprite(label, '#666', 16, 160, 28);
        fMat.opacity = 0.5;
        const fSprite = new THREE.Sprite(fMat);
        fSprite.scale.set(3.2, 0.55, 1);
        fSprite.position.set(-6.5, 0.2, zStart + ci * FIELD_ROW_SP);
        terrainGroup.add(fSprite);
      }
    }
  }

  function buildSectionDividers(sectionLayouts, totalX) {
    for (let i = 1; i < sectionLayouts.length; i++) {
      const z = sectionLayouts[i].zStart - SECTION_GAP / 2;
      const geom = new THREE.BufferGeometry().setFromPoints([
        new THREE.Vector3(-1, 0, z),
        new THREE.Vector3(totalX + 1, 0, z),
      ]);
      terrainGroup.add(new THREE.Line(geom,
        new THREE.LineBasicMaterial({ color: 0x333344, transparent: true, opacity: 0.35 })));
    }
  }

  function buildAllPillars(sectionLayouts) {
    const barW = LAYER_SP * 0.82;
    const barD = FIELD_ROW_SP * 0.72;
    const barGeom = new THREE.BoxGeometry(barW, 1, barD);

    // Pre-create one material per section (reuse to reduce draw calls)
    const sectionMaterials = {};

    for (const { section, cols, zStart } of sectionLayouts) {
      const sColor = new THREE.Color(parseInt(section.color.slice(1), 16));
      const arr = sectionData(loadedInternals, section);
      if (cols.length === 0) continue;

      // Cap fields per section to prevent mesh explosion
      const maxFields = 6;
      const useCols = cols.length > maxFields ? cols.slice(0, maxFields) : cols;

      // Pre-create materials for each field index in this section
      if (!sectionMaterials[section.key]) sectionMaterials[section.key] = {};
      for (let ci = 0; ci < useCols.length; ci++) {
        const fieldColor = sColor.clone();
        const lumShift = (ci / Math.max(useCols.length - 1, 1)) * 0.15 - 0.075;
        fieldColor.offsetHSL(0, 0, lumShift);
        sectionMaterials[section.key][ci] = new THREE.MeshStandardMaterial({
          color: fieldColor.clone().multiplyScalar(0.5),
          emissive: fieldColor.clone().multiplyScalar(0.08),
          emissiveIntensity: 0.15,
          metalness: 0.06, roughness: 0.78,
        });
      }

      // Per-column normalization
      const ranges = {};
      for (const col of useCols) {
        const vals = arr.map(r => r[col]).filter(v => typeof v === 'number');
        if (vals.length === 0) continue;
        const mn = Math.min(...vals), mx = Math.max(...vals);
        ranges[col] = { min: mn, max: mx === mn ? mn + 1 : mx };
      }

      for (const row of arr) {
        const li = row.layer_idx;
        if (li == null) continue;
        const allFields = {};
        for (const c of useCols) { if (typeof row[c] === 'number') allFields[c] = row[c]; }

        for (let ci = 0; ci < useCols.length; ci++) {
          const col = useCols[ci];
          const v = row[col];
          if (typeof v !== 'number' || !ranges[col]) continue;

          const norm = (v - ranges[col].min) / (ranges[col].max - ranges[col].min);
          const h = 0.03 + norm * MAX_H;

          const mesh = new THREE.Mesh(barGeom, sectionMaterials[section.key][ci]);
          mesh.scale.y = h;
          mesh.position.set(li * LAYER_SP, h / 2, zStart + ci * FIELD_ROW_SP);

          mesh.userData = {
            layer: li, sectionIdx: 0, sectionKey: section.key,
            sectionLabel: section.label, sectionColor: section.color,
            value: v, col, fieldIdx: ci, norm,
            zone: zoneForLayer(li), allFields, cols: useCols,
          };

          terrainGroup.add(mesh);
          tPillars.push(mesh);
        }
      }
    }
  }

  // ── Terrain animation ─────────────────────────────────────────────────
  function animateTerrain() {
    tAnimId = requestAnimationFrame(animateTerrain);
    if (tControls) tControls.update();
    if (tRenderer && tScene && tCamera) tRenderer.render(tScene, tCamera);
  }

  function onTerrainResize() {
    if (!terrainCanvas || !tRenderer || !tCamera) return;
    const w = terrainCanvas.clientWidth;
    const h = terrainCanvas.clientHeight;
    if (!w || !h) return;
    tCamera.aspect = w / h;
    tCamera.updateProjectionMatrix();
    tRenderer.setSize(w, h);
  }

  // ── Terrain interaction ───────────────────────────────────────────────
  function handleTerrainMove(e) {
    pendingTerrainEvent = e;
    if (tHoverRafPending) return;
    tHoverRafPending = true;
    requestAnimationFrame(processTerrainHover);
  }

  function processTerrainHover() {
    tHoverRafPending = false;
    const e = pendingTerrainEvent;
    if (!e || !terrainCanvas || !tCamera) return;

    const rect = terrainCanvas.getBoundingClientRect();
    tMouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    tMouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    tRaycaster.setFromCamera(tMouse, tCamera);
    const intersects = tRaycaster.intersectObjects(tPillars);

    // Restore previous hover
    if (tHoveredMesh && tHoveredMesh !== tSelectedMesh) {
      const ud = tHoveredMesh.userData;
      tHoveredMesh.material.emissiveIntensity = 0.06 + (ud.norm || 0.5) * 0.3;
      tHoveredMesh.scale.x = 1;
      tHoveredMesh.scale.z = 1;
      tHoveredMesh = null;
    }

    // Remove old column highlight
    if (hoverColumnLine) {
      terrainGroup.remove(hoverColumnLine);
      hoverColumnLine.geometry.dispose();
      hoverColumnLine.material.dispose();
      hoverColumnLine = null;
    }

    if (intersects.length > 0) {
      const mesh = intersects[0].object;
      const ud = mesh.userData;

      // Highlight hovered bar
      if (mesh !== tSelectedMesh) {
        mesh.material.emissiveIntensity = 0.7;
        mesh.scale.x = 1.25;
        mesh.scale.z = 1.25;
        tHoveredMesh = mesh;
      }

      // Column highlight — vertical line at this layer across all Z
      const x = ud.layer * LAYER_SP;
      const zc = zoneThreeColors[ud.zone];
      const colGeom = new THREE.BufferGeometry().setFromPoints([
        new THREE.Vector3(x, 0, -1),
        new THREE.Vector3(x, MAX_H * 1.1, -1),
        new THREE.Vector3(x, MAX_H * 1.1, tTerrainTotalZ + 1),
        new THREE.Vector3(x, 0, tTerrainTotalZ + 1),
      ]);
      hoverColumnLine = new THREE.Line(colGeom,
        new THREE.LineBasicMaterial({ color: zc, transparent: true, opacity: 0.25 }));
      terrainGroup.add(hoverColumnLine);

      tTooltipText = `L${ud.layer} ${ud.zone} \u2502 ${ud.sectionLabel} \u2502 ${ud.col}: ${fmtSig(ud.value)}`;
      tTooltipX = e.clientX - rect.left;
      tTooltipY = e.clientY - rect.top;
      tTooltipVisible = true;
    } else {
      tTooltipVisible = false;
    }
  }

  function handleTerrainClick(e) {
    if (!terrainCanvas || !tCamera) return;
    const rect = terrainCanvas.getBoundingClientRect();
    tMouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    tMouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    tRaycaster.setFromCamera(tMouse, tCamera);
    const intersects = tRaycaster.intersectObjects(tPillars);

    // Deselect previous
    if (tSelectedMesh) {
      const ud = tSelectedMesh.userData;
      tSelectedMesh.material.emissiveIntensity = 0.06 + (ud.norm || 0.5) * 0.3;
      tSelectedMesh.scale.x = 1;
      tSelectedMesh.scale.z = 1;
      tSelectedMesh = null;
    }

    if (intersects.length > 0) {
      const mesh = intersects[0].object;
      const ud = mesh.userData;

      // Select this bar
      mesh.material.emissiveIntensity = 1.0;
      mesh.scale.x = 1.4;
      mesh.scale.z = 1.4;
      tSelectedMesh = mesh;

      // Smooth camera zoom toward clicked area
      animateCameraTo(
        new THREE.Vector3(ud.layer * LAYER_SP, 3, mesh.position.z),
        8
      );

      // Cross-signal context
      const crossSignal = [];
      for (const s of present) {
        const arr = sectionData(loadedInternals, s);
        const layerRow = arr.find(r => r.layer_idx === ud.layer);
        if (layerRow) {
          const cols = discoverColumns([layerRow]);
          const fields = {};
          for (const c of cols) { if (typeof layerRow[c] === 'number') fields[c] = layerRow[c]; }
          crossSignal.push({ key: s.key, label: s.label, short: s.short, color: s.color, fields });
        }
      }

      // Neighbor context: 5 layers around clicked layer for this signal type
      const sArr = sectionData(loadedInternals, ud.sectionKey);
      const neighbors = [];
      for (let nl = Math.max(0, ud.layer - 2); nl <= Math.min(79, ud.layer + 2); nl++) {
        const nr = sArr.find(r => r.layer_idx === nl);
        if (nr) neighbors.push(nr);
      }

      drillData = {
        layer: ud.layer, zone: ud.zone,
        sectionKey: ud.sectionKey, sectionLabel: ud.sectionLabel,
        sectionColor: ud.sectionColor, clickedField: ud.col,
        clickedValue: ud.value, fields: ud.allFields,
        crossSignal, neighbors, neighborCols: ud.cols || Object.keys(ud.allFields),
      };
    } else {
      drillData = null;
    }
  }

  function animateCameraTo(lookTarget, dist) {
    if (cameraAnimFrame) cancelAnimationFrame(cameraAnimFrame);
    const startPos = tCamera.position.clone();
    const startTarget = tControls.target.clone();
    const dir = new THREE.Vector3().subVectors(tCamera.position, lookTarget).normalize();
    const endPos = lookTarget.clone().add(dir.multiplyScalar(dist));
    endPos.y = Math.max(endPos.y, 4);
    let t = 0;
    function step() {
      t += 0.025;
      if (t > 1) t = 1;
      const ease = t * (2 - t);
      tCamera.position.lerpVectors(startPos, endPos, ease);
      tControls.target.lerpVectors(startTarget, lookTarget, ease);
      tControls.update();
      if (t < 1) cameraAnimFrame = requestAnimationFrame(step);
      else cameraAnimFrame = null;
    }
    step();
  }

  function handleTerrainLeave() {
    if (tHoveredMesh && tHoveredMesh !== tSelectedMesh) {
      const ud = tHoveredMesh.userData;
      tHoveredMesh.material.emissiveIntensity = 0.06 + (ud.norm || 0.5) * 0.3;
      tHoveredMesh.scale.x = 1;
      tHoveredMesh.scale.z = 1;
      tHoveredMesh = null;
    }
    if (hoverColumnLine) {
      terrainGroup.remove(hoverColumnLine);
      hoverColumnLine.geometry.dispose();
      hoverColumnLine.material.dispose();
      hoverColumnLine = null;
    }
    tTooltipVisible = false;
  }

  function destroyTerrain() {
    if (!tInitialized) return;
    window.removeEventListener('resize', onTerrainResize);
    if (cameraAnimFrame) cancelAnimationFrame(cameraAnimFrame);
    if (tAnimId) cancelAnimationFrame(tAnimId);
    if (tControls) tControls.dispose();
    if (tRenderer) { tRenderer.dispose(); tRenderer.forceContextLoss(); }
    if (tScene) {
      tScene.traverse(obj => {
        if (obj.geometry) obj.geometry.dispose();
        if (obj.material) {
          if (Array.isArray(obj.material)) obj.material.forEach(m => m.dispose());
          else obj.material.dispose();
        }
      });
    }
    tInitialized = false;
  }

  // ── Sparkline path for drill panel ────────────────────────────────────
  function neighborSparkPath(neighbors, field, w, h) {
    const vals = neighbors.map(r => r[field]).filter(v => typeof v === 'number');
    if (vals.length < 2) return '';
    const min = Math.min(...vals), max = Math.max(...vals);
    const range = max - min || 1;
    let d = '';
    for (let i = 0; i < vals.length; i++) {
      const x = (i / (vals.length - 1)) * w;
      const y = h - ((vals[i] - min) / range) * (h - 2) - 1;
      d += (i === 0 ? 'M' : 'L') + x.toFixed(1) + ',' + y.toFixed(1);
    }
    return d;
  }

  // ══════════════════════════════════════════════════════════════════════
  // HEATMAP
  // ══════════════════════════════════════════════════════════════════════

  const CELL_H = 6, CELL_W = 50, LABEL_LEFT = 36, LABEL_TOP = 18, ZONE_STRIP_W = 4;

  $: activeSection = SIGNAL_SECTIONS.find(s => s.key === selectedSignalType);
  $: activeArr = sectionData(loadedInternals, selectedSignalType);
  $: activeCols = discoverColumns(activeArr);

  $: colRanges = (() => {
    const ranges = {};
    for (const col of activeCols) {
      const vals = activeArr.map(r => r[col]).filter(v => typeof v === 'number');
      if (vals.length === 0) { ranges[col] = { min: 0, max: 1 }; continue; }
      const mn = Math.min(...vals), mx = Math.max(...vals);
      ranges[col] = { min: mn, max: mx === mn ? mn + 1 : mx };
    }
    return ranges;
  })();

  function drawHeatmap() {
    if (!heatmapCanvas || activeArr.length === 0 || activeCols.length === 0) return;
    const ctx = heatmapCanvas.getContext('2d');
    const nRows = activeArr.length, nCols = activeCols.length;
    const w = LABEL_LEFT + ZONE_STRIP_W + nCols * CELL_W + 2;
    const h = LABEL_TOP + nRows * CELL_H + 2;
    heatmapCanvas.width = w; heatmapCanvas.height = h;
    ctx.fillStyle = '#08080c'; ctx.fillRect(0, 0, w, h);
    ctx.font = '9px monospace'; ctx.fillStyle = '#888'; ctx.textAlign = 'center';
    for (let j = 0; j < nCols; j++) {
      ctx.save();
      ctx.translate(LABEL_LEFT + ZONE_STRIP_W + j * CELL_W + CELL_W / 2, LABEL_TOP - 3);
      ctx.fillText(activeCols[j].slice(0, 8), 0, 0);
      ctx.restore();
    }
    const [br, bg, bb] = hexToRgb(activeSection?.color || '#60a5fa');
    for (let i = 0; i < nRows; i++) {
      const row = activeArr[i], li = row.layer_idx, y = LABEL_TOP + i * CELL_H;
      ctx.font = '8px monospace'; ctx.fillStyle = '#666'; ctx.textAlign = 'right';
      ctx.fillText(li != null ? String(li) : '', LABEL_LEFT - 2, y + CELL_H - 1);
      ctx.fillStyle = li != null ? ZONE_COLORS[zoneForLayer(li)] : '#333';
      ctx.fillRect(LABEL_LEFT, y, ZONE_STRIP_W, CELL_H);
      for (let j = 0; j < nCols; j++) {
        const v = row[activeCols[j]], x = LABEL_LEFT + ZONE_STRIP_W + j * CELL_W, range = colRanges[activeCols[j]];
        if (typeof v === 'number' && range) {
          const norm = (v - range.min) / (range.max - range.min);
          ctx.fillStyle = `rgba(${br},${bg},${bb},${(0.08 + norm * 0.82).toFixed(2)})`;
          ctx.fillRect(x, y, CELL_W - 1, CELL_H - 1);
          if (CELL_W >= 40) {
            ctx.font = '7px monospace'; ctx.fillStyle = norm > 0.6 ? '#000' : '#ccc'; ctx.textAlign = 'center';
            ctx.fillText(fmtCompact(v), x + CELL_W / 2, y + CELL_H - 1.5);
          }
        } else { ctx.fillStyle = 'rgba(255,255,255,0.02)'; ctx.fillRect(x, y, CELL_W - 1, CELL_H - 1); }
      }
    }
  }

  function handleHeatmapMove(e) {
    if (!heatmapCanvas || activeArr.length === 0) { heatmapHover = null; return; }
    const rect = heatmapCanvas.getBoundingClientRect();
    const mx = (e.clientX - rect.left) * (heatmapCanvas.width / rect.width);
    const my = (e.clientY - rect.top) * (heatmapCanvas.height / rect.height);
    const col = Math.floor((mx - LABEL_LEFT - ZONE_STRIP_W) / CELL_W);
    const row = Math.floor((my - LABEL_TOP) / CELL_H);
    if (col >= 0 && col < activeCols.length && row >= 0 && row < activeArr.length) {
      const r = activeArr[row];
      heatmapHover = { x: e.clientX - rect.left, y: e.clientY - rect.top,
        layer: r.layer_idx, field: activeCols[col], value: r[activeCols[col]],
        zone: r.layer_idx != null ? zoneForLayer(r.layer_idx) : null };
    } else { heatmapHover = null; }
  }

  $: if (heatmapCanvas && activeArr && activeCols && view === 'heatmap') { tick().then(drawHeatmap); }

  // ══════════════════════════════════════════════════════════════════════
  // SVG PROFILES
  // ══════════════════════════════════════════════════════════════════════

  const PROF_W = 900, PROF_H = 320;
  const PROF_PAD = { l: 48, r: 12, t: 12, b: 24 };
  const PROF_PLOT_W = PROF_W - PROF_PAD.l - PROF_PAD.r;
  const PROF_PLOT_H = PROF_H - PROF_PAD.t - PROF_PAD.b;
  const FIELD_COLORS = ['#4ade80','#fb923c','#a78bfa','#60a5fa','#f87171','#2dd4bf','#fbbf24','#e879f9','#38bdf8','#94a3b8','#c084fc','#f472b6','#22d3ee','#a3e635','#d946ef'];

  function profLayerX(li) { return PROF_PAD.l + (li / Math.max(activeArr.length - 1, 1)) * PROF_PLOT_W; }

  $: profRanges = (() => {
    const ranges = {};
    for (const col of activeCols) {
      const vals = activeArr.map(r => r[col]).filter(v => typeof v === 'number');
      if (vals.length === 0) { ranges[col] = { min: 0, max: 1 }; continue; }
      const mn = Math.min(...vals), mx = Math.max(...vals);
      ranges[col] = { min: mn, max: mx === mn ? mn + 1 : mx };
    }
    return ranges;
  })();

  function profValueY(val, col) {
    const r = profRanges[col];
    if (!r) return PROF_PAD.t + PROF_PLOT_H;
    return PROF_PAD.t + PROF_PLOT_H - ((val - r.min) / (r.max - r.min)) * PROF_PLOT_H;
  }

  function profTracePath(col) {
    let d = '';
    for (let i = 0; i < activeArr.length; i++) {
      const v = activeArr[i][col];
      if (v == null) continue;
      d += (d ? 'L' : 'M') + profLayerX(i).toFixed(1) + ',' + profValueY(v, col).toFixed(1);
    }
    return d;
  }

  $: profZoneBands = ZONE_RANGES.map(z => {
    const x1 = PROF_PAD.l + (z.start / 79) * PROF_PLOT_W;
    const x2 = PROF_PAD.l + (Math.min(z.end - 1, 79) / 79) * PROF_PLOT_W;
    return { x: x1, width: x2 - x1, name: z.name, color: ZONE_COLORS[z.name], labelX: (x1 + x2) / 2 };
  });

  $: profYTicks = [0, 0.25, 0.5, 0.75, 1.0].map(v => ({
    y: PROF_PAD.t + PROF_PLOT_H - v * PROF_PLOT_H, label: v.toFixed(1)
  }));

  function handleProfileMove(e) {
    if (!profilesEl || activeArr.length === 0) { profileHoverLayer = -1; return; }
    const rect = profilesEl.getBoundingClientRect();
    const lx = ((e.clientX - rect.left) / rect.width * PROF_W - PROF_PAD.l) / PROF_PLOT_W;
    profileHoverLayer = Math.max(0, Math.min(activeArr.length - 1, Math.round(lx * (activeArr.length - 1))));
  }

  $: profHoverData = profileHoverLayer >= 0 ? activeArr[profileHoverLayer] : null;
  $: profHoverX = profileHoverLayer >= 0 ? profLayerX(profileHoverLayer) : 0;

  function toggleSection(key) { expandedSections = { ...expandedSections, [key]: !expandedSections[key] }; }

  // ── Computed ──────────────────────────────────────────────────────────
  $: present = presentSections(loadedInternals);
  $: totalScalars = (() => {
    if (!loadedInternals) return 0;
    let n = 0;
    for (const s of present) {
      const arr = sectionData(loadedInternals, s);
      for (const row of arr) n += discoverColumns([row]).length;
    }
    return n;
  })();

  $: zoneAggs = (() => {
    if (!loadedInternals) return [];
    const kvArr = sectionData(loadedInternals, 'layer_stats');
    if (kvArr.length === 0) return [];
    return ZONE_RANGES.map(z => {
      const layers = kvArr.filter(r => r.layer_idx != null && r.layer_idx >= z.start && r.layer_idx < z.end);
      const cols = discoverColumns(kvArr);
      const vals = layers.map(r => r[cols[0]]).filter(v => typeof v === 'number');
      const avg = vals.length > 0 ? vals.reduce((a, b) => a + b, 0) / vals.length : 0;
      return { name: z.name, start: z.start, end: z.end, avg, layers: layers.length, color: ZONE_COLORS[z.name] };
    });
  })();

  $: if (view === 'terrain' && terrainCanvas && !tInitialized) { initTerrainDeferred(); }
  $: if (tInitialized && loadedInternals) { setTimeout(() => buildTerrain(), 0); }

  onMount(async () => {
    await loadSessions();
    if (sessions.length > 0) {
      await selectSession(sessions[0].session_id);
      if (turns.length > 0) await selectTurn(turns[turns.length - 1]);
    }
  });
  onDestroy(() => { destroyTerrain(); });
</script>

<div class="explorer">
  <!-- ═══ SIDEBAR ═══ -->
  <div class="sidebar" class:collapsed={sidebarCollapsed}>
    <button class="sb-collapse" on:click={() => sidebarCollapsed = !sidebarCollapsed}>{sidebarCollapsed ? '\u25B6' : '\u25C0'}</button>
    {#if !sidebarCollapsed}
      <div class="sb-section">
        <div class="sb-header">
          <span class="sb-title">Sessions</span>
          <button class="sb-btn" on:click={loadSessions} disabled={loading}>{loading ? '\u22EF' : '\u21BB'}</button>
        </div>
        <div class="sb-scroll" style="max-height: 180px">
          {#if sessions.length === 0 && !loading}<div class="sb-empty">No packets yet</div>{/if}
          {#each sessions as s}
            <button class="sb-item" class:selected={s.session_id === selectedSessionId} on:click={() => selectSession(s.session_id)}>
              <span class="sb-item-id">{truncate(s.session_id, 18)}</span>
              <span class="sb-item-meta">{s.turn_count}T &middot; {fmtDate(s.last_timestamp)}</span>
            </button>
          {/each}
        </div>
      </div>
      <div class="sb-section sb-turns">
        <div class="sb-header"><span class="sb-title">Turns {turns.length > 0 ? `(${turns.length})` : ''}</span></div>
        <div class="sb-scroll">
          {#if !selectedSessionId}<div class="sb-empty">Select session</div>
          {:else if loadingTurns}<div class="sb-empty sb-pulse">Loading\u2026</div>
          {:else}
            {#each turns as t}
              <button class="sb-turn" class:selected={selectedTurnIdx === t.turn_idx} on:click={() => selectTurn(t)}>
                <span class="sb-turn-num">#{t.turn_idx}</span>
                <span class="sb-turn-prompt">{truncate(t.prompt, 30)}</span>
                <span class="sb-turn-size">{fmtBytes(t.compressed_bytes)}</span>
              </button>
            {/each}
          {/if}
        </div>
      </div>
      {#if zoneAggs.length > 0}
        <div class="sb-section">
          <div class="sb-header"><span class="sb-title">Zones</span></div>
          <div class="zone-cards">
            {#each zoneAggs as z}
              <div class="zone-card" style="border-left-color: {z.color}">
                <span class="zc-name" style="color: {z.color}">{z.name}</span>
                <span class="zc-range">{z.start}\u2013{z.end}</span>
                <span class="zc-val">{fmtSig(z.avg)}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
      {#if selectedTurnMeta}
        <div class="sb-section sb-info">
          <div class="sb-header"><span class="sb-title">Packet</span></div>
          <div class="info-grid">
            <div class="info-row"><span class="info-k">Signals</span><span class="info-v">{present.length}/9</span></div>
            <div class="info-row"><span class="info-k">Scalars</span><span class="info-v">{totalScalars.toLocaleString()}</span></div>
            <div class="info-row"><span class="info-k">Size</span><span class="info-v">{fmtBytes(selectedTurnMeta.compressed_bytes)}</span></div>
            <div class="info-row"><span class="info-k">Time</span><span class="info-v">{fmtDuration(selectedTurnMeta.elapsed_secs)}</span></div>
          </div>
        </div>
      {/if}
    {/if}
  </div>

  <!-- ═══ MAIN ═══ -->
  <div class="main">
    {#if error}<div class="error-strip">{error}</div>{/if}

    {#if !loadedInternals && !loadingPacket && !loading}
      <div class="main-empty"><div class="empty-icon sb-pulse">&#x1F50D;</div><h3>Loading signal data\u2026</h3><p>Auto-loading latest session and turn.</p></div>
    {:else if loadingPacket || loading}
      <div class="main-empty"><div class="empty-icon sb-pulse">&#x1F50D;</div><h3>Loading packet\u2026</h3></div>
    {:else}
      <!-- Stats strip -->
      <div class="stats-strip">
        <div class="stat"><span class="stat-val">{present.length}<span class="stat-unit">/9</span></span><span class="stat-label">Signals</span></div>
        <div class="stat"><span class="stat-val">{totalScalars.toLocaleString()}</span><span class="stat-label">Scalars</span></div>
        <div class="stat"><span class="stat-val">{fmtBytes(selectedTurnMeta?.compressed_bytes)}</span><span class="stat-label">Size</span></div>
        <div class="stat"><span class="stat-val">{fmtDuration(selectedTurnMeta?.elapsed_secs)}</span><span class="stat-label">Extract</span></div>
        <div class="stat-sep"></div>
        {#each present as s}
          <span class="stat-sig"><span class="stat-sig-dot" style="background: {s.color}"></span>{s.short}</span>
        {/each}
        <div class="stat-zones">
          {#each zoneAggs as z}
            <span class="stat-zone" style="color: {z.color}; border-bottom: 2px solid {z.color}">{z.name} {fmtSig(z.avg)}</span>
          {/each}
        </div>
      </div>

      <!-- View tabs -->
      <div class="view-tabs">
        <button class="vtab" class:active={view === 'terrain'} on:click={() => view = 'terrain'}>Terrain</button>
        <button class="vtab" class:active={view === 'heatmap'} on:click={() => view = 'heatmap'}>Heatmap</button>
        <button class="vtab" class:active={view === 'profiles'} on:click={() => view = 'profiles'}>Profiles</button>
        <button class="vtab" class:active={view === 'table'} on:click={() => view = 'table'}>Table</button>
        {#if view === 'heatmap' || view === 'profiles'}
          <div class="vtab-signal-picker">
            {#each present as s}
              <button class="sig-pick" class:active={selectedSignalType === s.key} style="--sc: {s.color}" on:click={() => { selectedSignalType = s.key; }}>
                <span class="sig-pick-dot" style="background: {s.color}"></span>{s.short}
              </button>
            {/each}
          </div>
        {/if}
      </div>

      <div class="view-content" class:terrain-mode={view === 'terrain'}>
        {#if view === 'terrain'}
          <div class="terrain-wrap">
            <canvas bind:this={terrainCanvas} class="terrain-canvas"
              on:mousemove={handleTerrainMove} on:click={handleTerrainClick}
              on:mouseleave={handleTerrainLeave} on:webglcontextlost|preventDefault={() => {}}
              aria-label="3D signal terrain"></canvas>
            {#if tTooltipVisible}
              <div class="t-tooltip" style="left: {tTooltipX + 14}px; top: {tTooltipY - 28}px">{tTooltipText}</div>
            {/if}
            <div class="terrain-hint">Drag to orbit &middot; Scroll to zoom &middot; Click any bar to drill down</div>
          </div>

        {:else if view === 'heatmap'}
          <div class="heatmap-wrap">
            {#if activeArr.length > 0 && activeCols.length > 0}
              <div class="hm-header"><span class="hm-title" style="color: {activeSection?.color}">{activeSection?.label}</span><span class="hm-meta">{activeArr.length}L &times; {activeCols.length}F</span></div>
              <div class="hm-container" role="img" aria-label="Signal heatmap" on:mousemove={handleHeatmapMove} on:mouseleave={() => heatmapHover = null}>
                <canvas bind:this={heatmapCanvas} class="hm-canvas"></canvas>
                {#if heatmapHover}
                  <div class="hm-tip" style="left: {heatmapHover.x + 12}px; top: {heatmapHover.y - 8}px">
                    <span class="hm-tip-l">L{heatmapHover.layer}</span>
                    {#if heatmapHover.zone}<span class="hm-tip-z" style="color: {ZONE_COLORS[heatmapHover.zone]}">{heatmapHover.zone}</span>{/if}
                    <span class="hm-tip-f">{heatmapHover.field}</span>
                    <span class="hm-tip-v" style="color: {activeSection?.color}">{fmtSig(heatmapHover.value)}</span>
                  </div>
                {/if}
              </div>
              <div class="hm-legend"><span class="hm-leg-l">Low</span><div class="hm-grad" style="background: linear-gradient(to right, {activeSection?.color}14, {activeSection?.color})"></div><span class="hm-leg-l">High</span></div>
            {:else}<div class="sb-empty">Select a signal type to view heatmap.</div>{/if}
          </div>

        {:else if view === 'profiles'}
          <div class="profiles-wrap">
            {#if activeArr.length > 0 && activeCols.length > 0}
              <div class="prof-header"><span class="prof-title" style="color: {activeSection?.color}">{activeSection?.label}</span><span class="prof-meta">{activeCols.length}F &times; {activeArr.length}L</span></div>
              <div class="prof-chart" role="img" aria-label="Signal profiles" bind:this={profilesEl} on:mousemove={handleProfileMove} on:mouseleave={() => profileHoverLayer = -1}>
                <svg width="100%" height="100%" viewBox="0 0 {PROF_W} {PROF_H}" preserveAspectRatio="xMidYMid meet">
                  {#each profZoneBands as b}<rect x={b.x} y={PROF_PAD.t} width={b.width} height={PROF_PLOT_H} fill={b.color} opacity="0.06" /><text x={b.labelX} y={PROF_H - 4} fill={b.color} opacity="0.6" font-size="9" text-anchor="middle" font-family="monospace">{b.name}</text>{/each}
                  {#each ZONE_RANGES.slice(1) as z}<line x1={PROF_PAD.l + (z.start / 79) * PROF_PLOT_W} y1={PROF_PAD.t} x2={PROF_PAD.l + (z.start / 79) * PROF_PLOT_W} y2={PROF_PAD.t + PROF_PLOT_H} stroke="rgba(255,255,255,0.08)" stroke-width="0.5" stroke-dasharray="3,3" />{/each}
                  {#each profYTicks as t}<line x1={PROF_PAD.l} y1={t.y} x2={PROF_W - PROF_PAD.r} y2={t.y} stroke="rgba(255,255,255,0.04)" stroke-width="0.5" /><text x={PROF_PAD.l - 4} y={t.y + 3} fill="rgba(255,255,255,0.3)" font-size="8" text-anchor="end" font-family="monospace">{t.label}</text>{/each}
                  <rect x={PROF_PAD.l} y={PROF_PAD.t} width={PROF_PLOT_W} height={PROF_PLOT_H} fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="0.5" />
                  {#each activeCols as col, ci}{@const d = profTracePath(col)}{#if d}<path d={d} fill="none" stroke={FIELD_COLORS[ci % FIELD_COLORS.length]} stroke-width="1.3" opacity="0.85" />{/if}{/each}
                  {#if profileHoverLayer >= 0}
                    <line x1={profHoverX} y1={PROF_PAD.t} x2={profHoverX} y2={PROF_PAD.t + PROF_PLOT_H} stroke="rgba(255,255,255,0.4)" stroke-width="0.5" />
                    {#if profHoverData}{#each activeCols as col, ci}{#if profHoverData[col] != null}<circle cx={profHoverX} cy={profValueY(profHoverData[col], col)} r="3" fill={FIELD_COLORS[ci % FIELD_COLORS.length]} opacity="0.9" />{/if}{/each}{/if}
                    <text x={profHoverX} y={PROF_PAD.t - 3} fill="rgba(255,255,255,0.6)" font-size="9" text-anchor="middle" font-family="monospace">L{profHoverData?.layer_idx ?? profileHoverLayer}</text>
                  {/if}
                </svg>
                {#if profileHoverLayer >= 0 && profHoverData}
                  <div class="prof-tooltip" style="left: {(profHoverX / PROF_W) * 100}%">
                    <div class="pt-header"><span class="pt-layer">L{profHoverData.layer_idx ?? profileHoverLayer}</span>{#if profHoverData.layer_idx != null}<span class="pt-zone" style="color: {ZONE_COLORS[zoneForLayer(profHoverData.layer_idx)]}">{zoneForLayer(profHoverData.layer_idx)}</span>{/if}</div>
                    {#each activeCols as col, ci}{#if profHoverData[col] != null}<div class="pt-row"><span class="pt-dot" style="background: {FIELD_COLORS[ci % FIELD_COLORS.length]}"></span><span class="pt-label">{col.slice(0, 12)}</span><span class="pt-val" style="color: {FIELD_COLORS[ci % FIELD_COLORS.length]}">{fmtSig(profHoverData[col])}</span></div>{/if}{/each}
                  </div>
                {/if}
              </div>
              <div class="prof-legend">{#each activeCols as col, ci}<span class="prof-leg-item"><span class="prof-leg-dot" style="background: {FIELD_COLORS[ci % FIELD_COLORS.length]}"></span><span class="prof-leg-label">{col}</span></span>{/each}</div>
            {:else}<div class="sb-empty">Select a signal type.</div>{/if}
          </div>

        {:else if view === 'table'}
          <div class="table-view">
            {#each present as section}
              {@const arr = sectionData(loadedInternals, section)}{@const cols = discoverColumns(arr)}
              <div class="tv-section" style="border-left-color: {section.color}">
                <button class="tv-header" on:click={() => toggleSection(section.key)}>
                  <span class="tv-dot" style="background: {section.color}"></span><span class="tv-name">{section.label}</span>
                  <span class="tv-meta">{arr.length}L &middot; {cols.length}F</span><span class="tv-chev">{expandedSections[section.key] ? '\u25BE' : '\u25B8'}</span>
                </button>
                {#if expandedSections[section.key]}
                  <div class="tv-table-wrap"><table class="tv-table">
                    <thead><tr><th class="tv-cl">L</th><th class="tv-cz">Zone</th>{#each cols as col}<th class="tv-cv">{col}</th>{/each}</tr></thead>
                    <tbody>{#each arr as row}{@const zone = row.layer_idx != null ? zoneForLayer(row.layer_idx) : null}
                      <tr style="background: {zoneRowBg(row.layer_idx)}"><td class="tv-cl" style="border-left: 3px solid {zone ? ZONE_COLORS[zone] : 'transparent'}">{row.layer_idx ?? '\u2014'}</td><td class="tv-cz" style="color: {zone ? ZONE_COLORS[zone] : 'var(--text-disabled)'}">{zone || '\u2014'}</td>{#each cols as col}<td class="tv-cv">{fmtSig(row[col])}</td>{/each}</tr>
                    {/each}</tbody>
                  </table></div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    <!-- ═══ DRILL PANEL ═══ -->
    {#if drillData}
      <div class="drill-panel">
        <div class="drill-header">
          <div class="drill-title">
            <span class="drill-layer">L{drillData.layer}</span>
            <span class="drill-zone" style="color: {ZONE_COLORS[drillData.zone]}">{drillData.zone}</span>
            <span class="drill-sep">\u00b7</span>
            <span class="drill-signal" style="color: {drillData.sectionColor}">{drillData.sectionLabel}</span>
          </div>
          <button class="drill-close" on:click={() => { drillData = null; if (tSelectedMesh) { const u = tSelectedMesh.userData; tSelectedMesh.material.emissiveIntensity = 0.06 + (u.norm||0.5)*0.3; tSelectedMesh.scale.set(1,1,1); tSelectedMesh = null; } }}>\u2715</button>
        </div>

        <!-- Fields with sparklines -->
        <div class="drill-label" style="color: {drillData.sectionColor}">{drillData.sectionLabel}</div>
        <div class="drill-fields">
          {#each Object.entries(drillData.fields) as [field, value]}
            {@const absMax = Math.max(...Object.values(drillData.fields).map(v => Math.abs(v)), 1e-20)}
            {@const sparkD = drillData.neighbors ? neighborSparkPath(drillData.neighbors, field, 36, 14) : ''}
            <div class="df-row" class:df-hl={field === drillData.clickedField}>
              <span class="df-name">{field}</span>
              {#if sparkD}
                <svg class="df-spark" viewBox="0 0 36 14"><path d={sparkD} fill="none" stroke={drillData.sectionColor} stroke-width="1" opacity="0.6" /></svg>
              {/if}
              <div class="df-bar-track"><div class="df-bar" style="width: {(Math.abs(value) / absMax * 100).toFixed(1)}%; background: {drillData.sectionColor}"></div></div>
              <span class="df-val" style="color: {drillData.sectionColor}">{fmtSig(value)}</span>
            </div>
          {/each}
        </div>

        <!-- Cross-signal -->
        <div class="drill-xhdr">All signals at L{drillData.layer}</div>
        <div class="drill-cross">
          {#each drillData.crossSignal as cs}
            <div class="dc-sec" class:dc-active={cs.key === drillData.sectionKey}>
              <span class="dc-lbl" style="color: {cs.color}">{cs.short}</span>
              <div class="dc-vals">
                {#each Object.entries(cs.fields) as [f, v]}<span class="dc-v"><span class="dc-f">{f.slice(0,7)}</span>{fmtCompact(v)}</span>{/each}
              </div>
            </div>
          {/each}
        </div>

        <div class="drill-acts">
          <button class="drill-act" on:click={() => { selectedSignalType = drillData.sectionKey; view = 'heatmap'; drillData = null; }}>Heatmap</button>
          <button class="drill-act" on:click={() => { selectedSignalType = drillData.sectionKey; view = 'profiles'; drillData = null; }}>Profiles</button>
          <button class="drill-act" on:click={() => { selectedSignalType = drillData.sectionKey; view = 'table'; expandedSections = { [drillData.sectionKey]: true }; drillData = null; }}>Table</button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .explorer { display: flex; height: 100%; background: var(--bg-primary); overflow: hidden; }
  .sidebar { width: 240px; flex-shrink: 0; display: flex; flex-direction: column; border-right: 1px solid var(--border-primary); background: var(--bg-secondary); overflow: hidden; position: relative; transition: width 0.2s; }
  .sidebar.collapsed { width: 24px; }
  .sb-collapse { position: absolute; top: 4px; right: 2px; z-index: 2; width: 18px; height: 18px; border: none; border-radius: 3px; background: var(--bg-tertiary); color: var(--text-disabled); cursor: pointer; font-size: 8px; display: flex; align-items: center; justify-content: center; }
  .sb-collapse:hover { color: var(--text-primary); }
  .sb-section { border-bottom: 1px solid var(--border-primary); }
  .sb-section.sb-turns { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .sb-section.sb-info { flex-shrink: 0; }
  .sb-header { display: flex; align-items: center; justify-content: space-between; padding: 7px 10px; }
  .sb-title { font-size: 9px; font-weight: 700; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.5px; }
  .sb-btn { font-size: 10px; padding: 1px 5px; border: 1px solid var(--border-secondary); border-radius: 3px; background: var(--bg-tertiary); color: var(--text-muted); cursor: pointer; font-family: monospace; }
  .sb-btn:hover { color: var(--text-primary); }
  .sb-scroll { overflow-y: auto; padding: 3px 6px 6px; }
  .sb-empty { color: var(--text-disabled); font-size: 11px; text-align: center; padding: 14px 8px; }
  .sb-pulse { animation: pulse 1.2s ease-in-out infinite; }
  @keyframes pulse { 0%,100% { opacity: .5; } 50% { opacity: 1; } }
  .sb-item { display: flex; flex-direction: column; gap: 2px; width: 100%; padding: 5px 7px; margin-bottom: 2px; border: 1px solid var(--border-secondary); border-radius: 4px; background: var(--bg-tertiary); cursor: pointer; text-align: left; font-family: inherit; transition: all 0.12s; }
  .sb-item:hover { border-color: rgba(96,165,250,0.3); }
  .sb-item.selected { border-color: #60a5fa; background: rgba(96,165,250,0.08); box-shadow: inset 3px 0 0 #60a5fa; }
  .sb-item-id { font-size: 9px; font-weight: 700; color: var(--text-primary); font-family: monospace; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sb-item-meta { font-size: 8px; color: var(--text-disabled); }
  .sb-turn { display: flex; align-items: center; gap: 5px; width: 100%; padding: 4px 5px; margin-bottom: 1px; border: none; border-left: 3px solid transparent; border-radius: 3px; background: transparent; cursor: pointer; text-align: left; font-family: inherit; transition: all 0.1s; }
  .sb-turn:hover { background: var(--bg-tertiary); }
  .sb-turn.selected { border-left-color: #60a5fa; background: rgba(96,165,250,0.08); }
  .sb-turn-num { font-size: 9px; font-weight: 700; color: var(--text-muted); font-family: monospace; min-width: 20px; }
  .sb-turn-prompt { font-size: 9px; color: var(--text-secondary); flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .sb-turn-size { font-size: 8px; color: var(--text-disabled); font-family: monospace; flex-shrink: 0; }
  .zone-cards { padding: 3px 6px 6px; display: flex; flex-direction: column; gap: 2px; }
  .zone-card { display: flex; align-items: center; gap: 6px; padding: 3px 7px; border-left: 3px solid; border-radius: 3px; background: var(--bg-tertiary); }
  .zc-name { font-size: 9px; font-weight: 700; min-width: 28px; }
  .zc-range { font-size: 7px; color: var(--text-disabled); font-family: monospace; }
  .zc-val { font-size: 9px; font-family: monospace; color: var(--text-secondary); margin-left: auto; }
  .info-grid { padding: 3px 7px 6px; }
  .info-row { display: flex; justify-content: space-between; padding: 2px 0; font-size: 9px; }
  .info-k { color: var(--text-disabled); }
  .info-v { color: var(--text-primary); font-family: monospace; font-weight: 600; }

  .main { flex: 1; display: flex; flex-direction: column; min-width: 0; overflow: hidden; position: relative; }
  .error-strip { padding: 5px 14px; font-size: 10px; color: #f87171; background: rgba(248,113,113,0.06); border-bottom: 1px solid rgba(248,113,113,0.15); flex-shrink: 0; }
  .main-empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; color: var(--text-disabled); text-align: center; padding: 40px; }
  .main-empty h3 { margin: 8px 0 4px; color: var(--text-secondary); font-size: 14px; }
  .main-empty p { margin: 4px 0; font-size: 11px; }
  .empty-icon { font-size: 40px; opacity: 0.4; }

  .stats-strip { display: flex; align-items: center; gap: 14px; padding: 5px 14px; border-bottom: 1px solid var(--border-primary); background: var(--bg-secondary); flex-shrink: 0; flex-wrap: wrap; }
  .stat { display: flex; flex-direction: column; align-items: center; gap: 1px; }
  .stat-val { font-size: 12px; font-weight: 700; color: var(--text-primary); font-family: monospace; }
  .stat-unit { font-size: 9px; color: var(--text-disabled); font-weight: 400; }
  .stat-label { font-size: 8px; color: var(--text-disabled); text-transform: uppercase; letter-spacing: 0.3px; }
  .stat-sep { width: 1px; height: 20px; background: var(--border-secondary); }
  .stat-sig { display: inline-flex; align-items: center; gap: 3px; font-size: 8px; font-family: monospace; color: var(--text-muted); }
  .stat-sig-dot { width: 5px; height: 5px; border-radius: 50%; flex-shrink: 0; }
  .stat-zones { display: flex; gap: 8px; margin-left: auto; }
  .stat-zone { font-size: 8px; font-family: monospace; font-weight: 600; padding-bottom: 2px; }

  .view-tabs { display: flex; align-items: center; gap: 2px; padding: 5px 14px; border-bottom: 1px solid var(--border-primary); flex-shrink: 0; background: var(--bg-secondary); }
  .vtab { font-size: 10px; padding: 4px 12px; border: 1px solid transparent; border-radius: 4px; background: transparent; color: var(--text-muted); cursor: pointer; font-family: inherit; font-weight: 600; transition: all 0.12s; }
  .vtab:hover { color: var(--text-primary); background: var(--bg-hover); }
  .vtab.active { background: rgba(96,165,250,0.12); border-color: rgba(96,165,250,0.3); color: #60a5fa; }
  .vtab-signal-picker { display: flex; gap: 2px; margin-left: auto; border: 1px solid var(--border-secondary); border-radius: 4px; overflow: hidden; }
  .sig-pick { font-size: 8px; padding: 2px 7px; border: none; border-right: 1px solid var(--border-secondary); background: var(--bg-tertiary); color: var(--text-muted); cursor: pointer; font-family: monospace; display: flex; align-items: center; gap: 3px; transition: all 0.12s; }
  .sig-pick:last-child { border-right: none; }
  .sig-pick:hover { color: var(--text-primary); }
  .sig-pick.active { background: color-mix(in srgb, var(--sc) 15%, transparent); color: var(--sc); }
  .sig-pick-dot { width: 4px; height: 4px; border-radius: 50%; flex-shrink: 0; }

  .view-content { flex: 1; overflow-y: auto; padding: 14px; }
  .view-content.terrain-mode { overflow: hidden; padding: 0; }

  .terrain-wrap { position: relative; width: 100%; height: 100%; }
  .terrain-canvas { width: 100%; height: 100%; display: block; cursor: grab; }
  .terrain-canvas:active { cursor: grabbing; }
  .t-tooltip { position: absolute; pointer-events: none; z-index: 10; background: rgba(8,8,12,0.94); border: 1px solid rgba(255,255,255,0.15); border-radius: 4px; padding: 4px 10px; font-size: 10px; font-family: monospace; color: var(--text-primary); white-space: nowrap; }
  .terrain-hint { position: absolute; bottom: 8px; left: 50%; transform: translateX(-50%); font-size: 9px; color: var(--text-disabled); font-family: monospace; background: rgba(8,8,12,0.7); padding: 3px 12px; border-radius: 10px; pointer-events: none; opacity: 0.5; }

  .drill-panel { position: absolute; top: 0; right: 0; bottom: 0; width: 310px; background: rgba(10,10,16,0.97); border-left: 1px solid rgba(255,255,255,0.1); display: flex; flex-direction: column; z-index: 20; animation: slideIn 0.15s ease-out; overflow: hidden; }
  @keyframes slideIn { from { transform: translateX(100%); } to { transform: translateX(0); } }
  .drill-header { display: flex; align-items: center; justify-content: space-between; padding: 10px 12px; border-bottom: 1px solid rgba(255,255,255,0.08); flex-shrink: 0; }
  .drill-title { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .drill-layer { font-size: 14px; font-weight: 700; color: var(--text-primary); }
  .drill-zone { font-size: 11px; font-weight: 600; }
  .drill-sep { color: var(--text-disabled); font-size: 10px; }
  .drill-signal { font-size: 11px; font-weight: 600; }
  .drill-close { width: 22px; height: 22px; border: 1px solid rgba(255,255,255,0.1); border-radius: 3px; background: rgba(255,255,255,0.04); color: var(--text-muted); cursor: pointer; font-size: 11px; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .drill-close:hover { color: var(--text-primary); background: rgba(255,255,255,0.1); }
  .drill-label { font-size: 9px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.4px; padding: 8px 12px 4px; flex-shrink: 0; }
  .drill-fields { overflow-y: auto; padding: 0 12px 6px; flex-shrink: 0; max-height: 38%; }
  .df-row { display: flex; align-items: center; gap: 4px; padding: 2px 0; border-bottom: 1px solid rgba(255,255,255,0.03); }
  .df-row.df-hl { background: rgba(255,255,255,0.04); border-radius: 2px; padding: 2px 4px; margin: 0 -4px; }
  .df-name { font-size: 8px; font-family: monospace; color: var(--text-muted); min-width: 55px; flex-shrink: 0; }
  .df-spark { width: 36px; height: 14px; flex-shrink: 0; }
  .df-bar-track { flex: 1; height: 3px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden; min-width: 30px; }
  .df-bar { height: 100%; border-radius: 2px; }
  .df-val { font-size: 8px; font-family: monospace; font-weight: 600; min-width: 68px; text-align: right; flex-shrink: 0; }

  .drill-xhdr { font-size: 9px; font-weight: 700; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.4px; padding: 6px 12px 3px; border-top: 1px solid rgba(255,255,255,0.06); flex-shrink: 0; }
  .drill-cross { flex: 1; overflow-y: auto; padding: 0 12px 6px; }
  .dc-sec { padding: 3px 0; border-bottom: 1px solid rgba(255,255,255,0.03); }
  .dc-sec.dc-active { background: rgba(255,255,255,0.03); border-radius: 3px; padding: 3px 5px; margin: 0 -5px; }
  .dc-lbl { font-size: 9px; font-weight: 700; display: block; margin-bottom: 1px; }
  .dc-vals { display: flex; flex-wrap: wrap; gap: 1px 6px; }
  .dc-v { font-size: 7.5px; font-family: monospace; color: var(--text-secondary); }
  .dc-f { color: var(--text-disabled); margin-right: 2px; }
  .drill-acts { display: flex; gap: 4px; padding: 8px 12px; border-top: 1px solid rgba(255,255,255,0.08); flex-shrink: 0; }
  .drill-act { flex: 1; font-size: 9px; padding: 5px; border: 1px solid rgba(96,165,250,0.3); border-radius: 3px; background: rgba(96,165,250,0.06); color: #60a5fa; cursor: pointer; font-family: inherit; font-weight: 600; transition: all 0.12s; }
  .drill-act:hover { background: rgba(96,165,250,0.15); }

  .heatmap-wrap { display: flex; flex-direction: column; gap: 8px; }
  .hm-header { display: flex; align-items: baseline; gap: 10px; }
  .hm-title { font-size: 14px; font-weight: 700; }
  .hm-meta { font-size: 11px; color: var(--text-disabled); font-family: monospace; }
  .hm-container { position: relative; overflow: auto; max-height: calc(100vh - 200px); background: rgba(0,0,0,0.2); border-radius: 6px; cursor: crosshair; }
  .hm-canvas { display: block; image-rendering: pixelated; }
  .hm-tip { position: absolute; pointer-events: none; z-index: 10; background: rgba(8,8,12,0.94); border: 1px solid rgba(255,255,255,0.15); border-radius: 4px; padding: 5px 8px; display: flex; gap: 8px; align-items: center; font-size: 10px; font-family: monospace; white-space: nowrap; }
  .hm-tip-l { font-weight: 700; color: var(--text-primary); }
  .hm-tip-z { font-weight: 600; font-size: 9px; }
  .hm-tip-f { color: var(--text-muted); }
  .hm-tip-v { font-weight: 700; }
  .hm-legend { display: flex; align-items: center; justify-content: center; gap: 8px; }
  .hm-leg-l { font-size: 9px; color: var(--text-disabled); font-family: monospace; }
  .hm-grad { width: 120px; height: 8px; border-radius: 4px; }

  .profiles-wrap { display: flex; flex-direction: column; gap: 8px; }
  .prof-header { display: flex; align-items: baseline; gap: 10px; }
  .prof-title { font-size: 14px; font-weight: 700; }
  .prof-meta { font-size: 11px; color: var(--text-disabled); font-family: monospace; }
  .prof-chart { position: relative; width: 100%; height: 340px; background: rgba(0,0,0,0.25); border-radius: 6px; overflow: hidden; cursor: crosshair; }
  .prof-chart svg { display: block; width: 100%; height: 100%; }
  .prof-tooltip { position: absolute; top: 8px; transform: translateX(-50%); background: rgba(8,8,12,0.94); border: 1px solid rgba(255,255,255,0.15); border-radius: 4px; padding: 6px 8px; pointer-events: none; white-space: nowrap; z-index: 10; min-width: 100px; }
  .pt-header { display: flex; justify-content: space-between; gap: 8px; margin-bottom: 3px; padding-bottom: 3px; border-bottom: 1px solid rgba(255,255,255,0.1); }
  .pt-layer { font-size: 10px; font-weight: 700; color: var(--text-primary); }
  .pt-zone { font-size: 9px; font-weight: 600; }
  .pt-row { display: flex; align-items: center; gap: 4px; font-size: 9px; line-height: 1.6; }
  .pt-dot { width: 5px; height: 5px; border-radius: 50%; flex-shrink: 0; }
  .pt-label { color: var(--text-disabled); min-width: 60px; font-family: monospace; }
  .pt-val { margin-left: auto; font-weight: 600; font-family: monospace; }
  .prof-legend { display: flex; gap: 10px; flex-wrap: wrap; justify-content: center; }
  .prof-leg-item { display: inline-flex; align-items: center; gap: 3px; font-size: 9px; color: var(--text-disabled); }
  .prof-leg-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .prof-leg-label { font-family: monospace; }

  .table-view { display: flex; flex-direction: column; gap: 8px; }
  .tv-section { border-left: 3px solid transparent; border-radius: 4px; overflow: hidden; }
  .tv-header { display: flex; align-items: center; gap: 8px; width: 100%; padding: 8px 12px; border: none; background: var(--bg-secondary); cursor: pointer; text-align: left; font-family: inherit; transition: background 0.12s; }
  .tv-header:hover { background: var(--bg-tertiary); }
  .tv-dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
  .tv-name { font-size: 12px; font-weight: 700; color: var(--text-primary); }
  .tv-meta { font-size: 10px; color: var(--text-disabled); margin-left: auto; font-family: monospace; }
  .tv-chev { font-size: 10px; color: var(--text-disabled); margin-left: 6px; }
  .tv-table-wrap { max-height: 500px; overflow: auto; background: var(--bg-primary); }
  .tv-table { width: 100%; border-collapse: collapse; font-size: 11px; font-family: monospace; }
  .tv-table thead { position: sticky; top: 0; z-index: 1; }
  .tv-table th { background: var(--bg-secondary); padding: 4px 8px; font-weight: 600; color: var(--text-muted); border-bottom: 1px solid var(--border-secondary); white-space: nowrap; text-align: right; font-size: 10px; }
  .tv-table td { padding: 3px 8px; border-bottom: 1px solid rgba(255,255,255,0.03); }
  .tv-cl { text-align: center !important; font-weight: 700; color: var(--text-muted); width: 36px; }
  .tv-cz { text-align: center !important; font-weight: 600; font-size: 9px; width: 42px; }
  .tv-cv { text-align: right; font-variant-numeric: tabular-nums; color: var(--text-secondary); }
</style>
