<script>
  /**
   * TopologyScene.svelte — Cinematic 3D architecture model.
   *
   * Every visual element maps 1:1 to real architecture:
   * - Node SIZE = actual line count (7x range: 91 ln → 3500 ln)
   * - Edge THICKNESS/BRIGHTNESS = data volume class (signal=28.6M, data=structs, control=commands)
   * - Compression funnel = actual scalar counts (28.6M → 1)
   * - Layer heights = actual stack (Y=0 servers, Y=4 rust, Y=8 state, Y=12 UI)
   * - Zone colors = zoneConstants.js
   * - Bloom shows where 28.6M values flow. Nothing else blooms.
   */

  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

  import {
    BUILDING_ZONES, BACKEND_LAYERS, NODES, EDGES,
    PIPELINE_STAGES, COMPRESSION_TIERS
  } from '../../lib/topologyData.js';

  import { createNodeMaterial, nodeSize, lineMagnitude } from './shaders/nodeShader.js';
  import { createNodeGeometry } from './shaders/nodeGeometry.js';
  import { createEdgeMaterial, EDGE_PARAMS } from './shaders/edgeShader.js';
  import { createFlowParticles, createFunnelParticles, createSpineParticles } from './shaders/flowParticleShader.js';
  import { createZoneAtmosphere } from './shaders/zoneAtmosphere.js';
  import { createPostProcessing, resizePostProcessing } from './postProcessing.js';
  import { CameraSystem, CAMERA_PRESETS } from './cameraSystem.js';

  const dispatch = createEventDispatcher();

  // ── Props (unchanged contract) ─────────────────────────────────────
  export let focusZone = null;
  export let focusNode = null;
  export let cameraPreset = null;

  // ── Layout Constants ───────────────────────────────────────────────
  const BG = 0x08080c;
  const CENTER_X = 11;
  const CENTER_Y = 6;
  const FUNNEL_X = 5;
  const FUNNEL_Z = -8;
  const SPINE_X = FUNNEL_X;
  const SPINE_Z = FUNNEL_Z;
  const LABEL_FADE_NEAR = 5;
  const LABEL_FADE_FAR_IN = 10;
  const LABEL_FADE_FAR_OUT = 60;
  const LABEL_FADE_MAX = 80;

  // ── Three.js State ─────────────────────────────────────────────────
  let canvas;
  let scene, camera, renderer, controls;
  let composer;  // EffectComposer for post-processing
  let cameraSystem;
  let clock;
  let animationId;
  let initialized = false;

  // Interaction
  const raycaster = new THREE.Raycaster();
  const mouse = new THREE.Vector2();
  let hoverRafPending = false;
  let pendingMouseEvent = null;
  let nodeMeshes = [];
  let hoveredMesh = null;
  let selectedMesh = null;

  // Tooltip
  let tooltipVisible = false;
  let tooltipX = 0;
  let tooltipY = 0;
  let tooltipName = '';
  let tooltipLines = '';
  let tooltipPurpose = '';
  let tooltipZone = '';
  let tooltipColor = '';

  // Maps
  const meshByNodeId = new Map();
  const edgesByNodeId = new Map();  // nodeId -> [{material, edge}]

  // Animated objects (uniforms updated per frame)
  let nodeMaterials = [];     // all node ShaderMaterials
  let edgeMaterials = [];     // all edge ShaderMaterials
  let flowParticleSystems = [];  // THREE.Points with uTime uniform
  let funnelParticleSystem = null;
  let spineParticleSystem = null;
  let labelSprites = [];      // for depth-aware fade

  // ── Helpers ────────────────────────────────────────────────────────
  function zoneColor(zoneId) {
    const z = BUILDING_ZONES.find(b => b.id === zoneId);
    return z ? new THREE.Color(z.color) : new THREE.Color(0x666666);
  }

  function zoneColorHex(zoneId) {
    const z = BUILDING_ZONES.find(b => b.id === zoneId);
    return z ? z.color : '#666666';
  }

  function makeLabel(text, color, fontSize) {
    const scale = 2;
    const fs = fontSize * scale;
    const c = document.createElement('canvas');
    const ctx = c.getContext('2d');
    ctx.font = `600 ${fs}px -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`;
    const metrics = ctx.measureText(text);
    const w = Math.ceil(metrics.width) + fs;
    const h = Math.ceil(fs * 1.4);
    c.width = w;
    c.height = h;
    ctx.font = `600 ${fs}px -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`;
    ctx.fillStyle = color;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, w / 2, h / 2);
    const tex = new THREE.CanvasTexture(c);
    tex.minFilter = THREE.LinearFilter;
    const mat = new THREE.SpriteMaterial({ map: tex, transparent: true, depthTest: false });
    const sprite = new THREE.Sprite(mat);
    sprite.scale.set(w / (40 * scale) * 1.3, h / (40 * scale) * 1.3, 1);
    return sprite;
  }

  // ══════════════════════════════════════════════════════════════════
  // SCENE INIT
  // ══════════════════════════════════════════════════════════════════

  function initScene() {
    clock = new THREE.Clock();
    scene = new THREE.Scene();
    scene.background = new THREE.Color(BG);
    scene.fog = new THREE.FogExp2(BG, 0.004);

    camera = new THREE.PerspectiveCamera(
      48, canvas.clientWidth / canvas.clientHeight, 0.1, 400
    );
    camera.position.set(35, 24, 35);
    camera.lookAt(CENTER_X, CENTER_Y, 0);

    renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    renderer.setSize(canvas.clientWidth, canvas.clientHeight);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.1;

    // Post-processing: bloom on signal paths
    const pp = createPostProcessing(renderer, scene, camera);
    composer = pp.composer;

    // Controls
    controls = new OrbitControls(camera, canvas);
    controls.enableDamping = true;
    controls.dampingFactor = 0.06;
    controls.target.set(CENTER_X, CENTER_Y, 0);
    controls.minDistance = 6;
    controls.maxDistance = 100;
    controls.maxPolarAngle = Math.PI * 0.48;

    // Camera system (flythrough + presets)
    cameraSystem = new CameraSystem(camera, controls);

    controls.addEventListener('start', () => {
      cameraSystem.onUserInteraction();
    });
    controls.addEventListener('end', () => {
      cameraSystem.onUserIdle();
    });

    // Lighting
    scene.add(new THREE.AmbientLight(0x334455, 0.5));

    const key = new THREE.DirectionalLight(0xffffff, 0.7);
    key.position.set(25, 30, 20);
    scene.add(key);

    const fill = new THREE.DirectionalLight(0x667799, 0.3);
    fill.position.set(-20, 20, -15);
    scene.add(fill);

    const underLight = new THREE.PointLight(0x4a7777, 0.2, 60);
    underLight.position.set(CENTER_X, -2, 0);
    scene.add(underLight);
  }

  // ── Floor Grid ─────────────────────────────────────────────────────
  function buildFloor() {
    const grid = new THREE.GridHelper(70, 35, 0x111118, 0x0d0d12);
    grid.position.set(CENTER_X, -0.5, 0);
    scene.add(grid);
  }

  // ── Layer Tiers ────────────────────────────────────────────────────
  function buildLayers() {
    for (const layer of BACKEND_LAYERS) {
      const geo = new THREE.PlaneGeometry(60, 18);
      const mat = new THREE.MeshStandardMaterial({
        color: 0x111118,
        transparent: true,
        opacity: 0.15,
        side: THREE.DoubleSide,
        roughness: 0.9,
        metalness: 0.1,
      });
      const plate = new THREE.Mesh(geo, mat);
      plate.rotation.x = -Math.PI / 2;
      plate.position.set(CENTER_X, layer.y - 0.02, 0);
      scene.add(plate);

      const label = makeLabel(layer.name, '#3a3a50', 13);
      label.position.set(-15, layer.y + 0.4, 8);
      scene.add(label);
      labelSprites.push(label);
    }
  }

  // ── Zone Atmospheres ───────────────────────────────────────────────
  function buildZoneAtmospheres() {
    for (const zone of BUILDING_ZONES) {
      // Atmosphere haze
      const atmo = createZoneAtmosphere(zone, -1, 14, 18, 0.025);
      scene.add(atmo);

      // Zone color bar at floor
      const w = zone.xRange[1] - zone.xRange[0];
      const cx = (zone.xRange[0] + zone.xRange[1]) / 2;
      const color = new THREE.Color(zone.color);
      const barGeo = new THREE.BoxGeometry(w, 0.04, 16);
      const barMat = new THREE.MeshStandardMaterial({
        color,
        emissive: color,
        emissiveIntensity: 0.4,
        transparent: true,
        opacity: 0.5,
      });
      const bar = new THREE.Mesh(barGeo, barMat);
      bar.position.set(cx, -0.45, 0);
      scene.add(bar);

      // Zone label
      const label = makeLabel(zone.name.toUpperCase(), zone.color, 11);
      label.position.set(cx, -0.8, -8);
      scene.add(label);
      labelSprites.push(label);
    }
  }

  // ── Component Nodes ────────────────────────────────────────────────
  function buildNodes() {
    nodeMeshes = [];
    meshByNodeId.clear();
    nodeMaterials = [];

    for (const node of NODES) {
      const color = zoneColor(node.zone);
      const mag = lineMagnitude(node.lines);

      // Shape determined by architectural role (flask, cylinder, octahedron, etc.)
      const geo = createNodeGeometry(node);
      const mat = createNodeMaterial(color, mag);
      nodeMaterials.push(mat);

      const mesh = new THREE.Mesh(geo, mat);
      mesh.position.set(...node.position);
      mesh.userData = { nodeId: node.id, node };
      scene.add(mesh);
      nodeMeshes.push(mesh);
      meshByNodeId.set(node.id, mesh);

      // Label above node — positioned from geometry bounding box
      geo.computeBoundingBox();
      const labelY = node.position[1] + geo.boundingBox.max.y + 0.4;
      const label = makeLabel(node.name, '#b0b0c0', 11);
      label.position.set(node.position[0], labelY, node.position[2]);
      scene.add(label);
      labelSprites.push(label);
    }
  }

  // ── Connections + GPU Particles ────────────────────────────────────
  function buildEdges() {
    edgeMaterials = [];
    flowParticleSystems = [];

    for (const edge of EDGES) {
      const fromMesh = meshByNodeId.get(edge.from);
      const toMesh = meshByNodeId.get(edge.to);
      if (!fromMesh || !toMesh) continue;

      const from = fromMesh.position;
      const to = toMesh.position;
      const p = EDGE_PARAMS[edge.type] || EDGE_PARAMS.data;
      const color = new THREE.Color(p.color);

      // Arc: lift midpoint
      const mid = new THREE.Vector3().lerpVectors(from, to, 0.5);
      mid.y += from.distanceTo(to) * 0.12;

      const curve = new THREE.QuadraticBezierCurve3(from, mid, to);

      // Glass tube — more segments for smooth curved tubing
      const tubeGeo = new THREE.TubeGeometry(curve, 32, p.radius, 8, false);
      const tubeMat = createEdgeMaterial(edge.type);
      edgeMaterials.push(tubeMat);

      const tube = new THREE.Mesh(tubeGeo, tubeMat);
      scene.add(tube);

      // Track edges for hover highlighting
      const edgeRecord = { material: tubeMat, edge };
      for (const nid of [edge.from, edge.to]) {
        if (!edgesByNodeId.has(nid)) edgesByNodeId.set(nid, []);
        edgesByNodeId.get(nid).push(edgeRecord);
      }

      // GPU particles along signal and data edges
      if (p.particles > 0) {
        const particles = createFlowParticles(
          from, mid, to, p.particles, color, p.particles > 4 ? 4.0 : 2.5, p.speed
        );
        scene.add(particles);
        flowParticleSystems.push(particles);
      }
    }
  }

  // ── Pipeline Spine ─────────────────────────────────────────────────
  function buildSpine() {
    const points = PIPELINE_STAGES.map(s =>
      new THREE.Vector3(SPINE_X, s.y, SPINE_Z)
    );

    // Tapered tube: wider at bottom (0.25), narrow at top (0.08)
    // Use multiple tube segments with decreasing radius
    for (let i = 0; i < points.length - 1; i++) {
      const t = i / (points.length - 1);
      const radius = 0.25 - t * 0.17;  // 0.25 → 0.08
      const curve = new THREE.LineCurve3(points[i], points[i + 1]);
      const tubeGeo = new THREE.TubeGeometry(curve, 8, radius, 8, false);
      const tubeMat = new THREE.MeshStandardMaterial({
        color: 0x4a9999,
        emissive: 0x4a9999,
        emissiveIntensity: 0.5,
        transparent: true,
        opacity: 0.6,
      });
      scene.add(new THREE.Mesh(tubeGeo, tubeMat));
    }

    // Stage markers — glowing torus + labels
    for (const stage of PIPELINE_STAGES) {
      const ringGeo = new THREE.TorusGeometry(0.5, 0.06, 8, 24);
      const ringMat = new THREE.MeshStandardMaterial({
        color: 0x5ab8b8,
        emissive: 0x5ab8b8,
        emissiveIntensity: 0.5,
      });
      const ring = new THREE.Mesh(ringGeo, ringMat);
      ring.position.set(SPINE_X, stage.y, SPINE_Z);
      ring.rotation.x = Math.PI / 2;
      scene.add(ring);

      const label = makeLabel(stage.name, '#5ab8b8', 10);
      label.position.set(SPINE_X + 2.5, stage.y, SPINE_Z);
      scene.add(label);
      labelSprites.push(label);
    }

    // GPU spine particles — color shifts through zone palette
    const spinePoints = points.map(p => ({ x: p.x, y: p.y, z: p.z }));
    spineParticleSystem = createSpineParticles(spinePoints, 40, 3.5);
    scene.add(spineParticleSystem);
  }

  // ── Compression Funnel ─────────────────────────────────────────────
  function buildFunnel() {
    const maxLog = Math.log10(COMPRESSION_TIERS[0].scalars);

    // Compute radii using sqrt-log scaling for wider visual gap
    const tierData = COMPRESSION_TIERS.map((tier, i) => {
      const logVal = Math.log10(Math.max(tier.scalars, 1));
      const radius = Math.max(Math.sqrt(logVal / maxLog) * 5.5, 0.15);
      const y = 11 - i * 1.5;
      const t = i / (COMPRESSION_TIERS.length - 1);
      const color = new THREE.Color().lerpColors(
        new THREE.Color(0x44ddbb), new THREE.Color(0xf87171), t
      );
      return { tier, radius, y, color, t };
    });

    // Continuous LatheGeometry funnel surface between tiers
    const lathePoints = [];
    for (let i = 0; i < tierData.length; i++) {
      lathePoints.push(new THREE.Vector2(tierData[i].radius, tierData[i].y));
    }
    // Close the bottom to a point
    lathePoints.push(new THREE.Vector2(0.05, tierData[tierData.length - 1].y - 0.5));

    const latheGeo = new THREE.LatheGeometry(lathePoints, 32);
    const latheMat = new THREE.MeshStandardMaterial({
      color: 0x335555,
      emissive: 0x44aaaa,
      emissiveIntensity: 0.15,
      transparent: true,
      opacity: 0.12,
      side: THREE.DoubleSide,
      wireframe: false,
    });
    const funnel = new THREE.Mesh(latheGeo, latheMat);
    funnel.position.set(FUNNEL_X, 0, FUNNEL_Z);
    scene.add(funnel);

    // Tier ring edges — these bloom (emissive > threshold)
    for (const td of tierData) {
      const ringGeo = new THREE.TorusGeometry(td.radius, 0.05, 6, 28);
      const ringMat = new THREE.MeshStandardMaterial({
        color: td.color,
        emissive: td.color,
        emissiveIntensity: 0.95,  // Above bloom threshold
      });
      const ring = new THREE.Mesh(ringGeo, ringMat);
      ring.position.set(FUNNEL_X, td.y, FUNNEL_Z);
      ring.rotation.x = Math.PI / 2;
      scene.add(ring);

      // Tier label as billboard sprite
      const label = makeLabel(`${td.tier.tier}: ${td.tier.count}`, '#778899', 9);
      label.position.set(FUNNEL_X + td.radius + 1.5, td.y, FUNNEL_Z);
      scene.add(label);
      labelSprites.push(label);
    }

    // Downward-flowing GPU particles inside funnel
    const topR = tierData[0].radius;
    const botR = tierData[tierData.length - 1].radius;
    const topY = tierData[0].y;
    const botY = tierData[tierData.length - 1].y;
    funnelParticleSystem = createFunnelParticles(topY, botY, topR, botR, 50, null);
    funnelParticleSystem.material.uniforms.uCenter.value.set(FUNNEL_X, 0, FUNNEL_Z);
    scene.add(funnelParticleSystem);

    // Title
    const title = makeLabel('SIGNAL COMPRESSION', '#445566', 10);
    title.position.set(FUNNEL_X, 12.5, FUNNEL_Z);
    scene.add(title);
    labelSprites.push(title);
  }

  // ══════════════════════════════════════════════════════════════════
  // ANIMATION
  // ══════════════════════════════════════════════════════════════════

  function updateDepthLabels() {
    if (!camera || labelSprites.length === 0) return;
    const camPos = camera.position;
    for (const sprite of labelSprites) {
      const dist = camPos.distanceTo(sprite.position);
      let opacity;
      if (dist < LABEL_FADE_NEAR) {
        opacity = 0;
      } else if (dist < LABEL_FADE_FAR_IN) {
        opacity = (dist - LABEL_FADE_NEAR) / (LABEL_FADE_FAR_IN - LABEL_FADE_NEAR);
      } else if (dist < LABEL_FADE_FAR_OUT) {
        opacity = 1;
      } else if (dist < LABEL_FADE_MAX) {
        opacity = 1 - (dist - LABEL_FADE_FAR_OUT) / (LABEL_FADE_MAX - LABEL_FADE_FAR_OUT);
      } else {
        opacity = 0;
      }
      sprite.material.opacity = opacity;
    }
  }

  function animate() {
    animationId = requestAnimationFrame(animate);
    const dt = clock.getDelta();
    const elapsed = clock.getElapsedTime();

    // Camera system (flythrough, transitions, FOV)
    cameraSystem.update(dt);
    controls.update();

    // Update node shader uniforms
    for (const mat of nodeMaterials) {
      mat.uniforms.uTime.value = elapsed;
    }

    // Update edge shader uniforms
    for (const mat of edgeMaterials) {
      mat.uniforms.uTime.value = elapsed;
    }

    // Update GPU particle systems
    for (const ps of flowParticleSystems) {
      ps.material.uniforms.uTime.value = elapsed;
    }
    if (funnelParticleSystem) {
      funnelParticleSystem.material.uniforms.uTime.value = elapsed;
    }
    if (spineParticleSystem) {
      spineParticleSystem.material.uniforms.uTime.value = elapsed;
    }

    // Depth-aware label fading
    updateDepthLabels();

    // Render through post-processing pipeline (bloom)
    composer.render();
  }

  // ══════════════════════════════════════════════════════════════════
  // INTERACTION
  // ══════════════════════════════════════════════════════════════════

  function handleMouseMove(e) {
    pendingMouseEvent = e;
    if (hoverRafPending) return;
    hoverRafPending = true;
    requestAnimationFrame(processHover);
  }

  function processHover() {
    hoverRafPending = false;
    const e = pendingMouseEvent;
    if (!e || !canvas || !camera) return;

    const rect = canvas.getBoundingClientRect();
    mouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    mouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    raycaster.setFromCamera(mouse, camera);
    const intersects = raycaster.intersectObjects(nodeMeshes);

    // Reset previous hover
    if (hoveredMesh && hoveredMesh !== selectedMesh) {
      resetNodeAppearance(hoveredMesh);
      dimEdges(hoveredMesh.userData.nodeId);
    }

    if (intersects.length > 0) {
      const mesh = intersects[0].object;
      if (mesh !== selectedMesh) {
        hoveredMesh = mesh;
        mesh.material.uniforms.uHighlight.value = 0.6;
        mesh.scale.set(1.12, 1.12, 1.12);
        highlightEdges(mesh.userData.nodeId);
      }
      const nd = mesh.userData.node;
      const zone = BUILDING_ZONES.find(z => z.id === nd.zone);
      tooltipName = nd.name;
      tooltipLines = nd.lines.toLocaleString() + ' lines';
      tooltipPurpose = nd.purpose;
      tooltipZone = zone?.name || '';
      tooltipColor = zone?.color || '#888';
      tooltipX = e.clientX - rect.left;
      tooltipY = e.clientY - rect.top;
      tooltipVisible = true;
      canvas.style.cursor = 'pointer';
    } else {
      hoveredMesh = null;
      tooltipVisible = false;
      canvas.style.cursor = 'default';
    }
  }

  function highlightEdges(nodeId) {
    const records = edgesByNodeId.get(nodeId);
    if (!records) return;
    for (const r of records) {
      r.material.uniforms.uHighlight.value = 0.6;
    }
  }

  function dimEdges(nodeId) {
    const records = edgesByNodeId.get(nodeId);
    if (!records) return;
    for (const r of records) {
      r.material.uniforms.uHighlight.value = 0;
    }
  }

  function resetNodeAppearance(mesh) {
    mesh.material.uniforms.uHighlight.value = 0;
    mesh.scale.set(1, 1, 1);
  }

  function handleClick(e) {
    if (!canvas || !camera) return;
    const rect = canvas.getBoundingClientRect();
    mouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    mouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    raycaster.setFromCamera(mouse, camera);
    const intersects = raycaster.intersectObjects(nodeMeshes);

    // Deselect previous
    if (selectedMesh) {
      resetNodeAppearance(selectedMesh);
      dimEdges(selectedMesh.userData.nodeId);
    }

    if (intersects.length > 0) {
      const mesh = intersects[0].object;
      selectedMesh = mesh;
      mesh.material.uniforms.uHighlight.value = 0.8;
      mesh.scale.set(1.15, 1.15, 1.15);
      highlightEdges(mesh.userData.nodeId);

      dispatch('selectNode', mesh.userData.node);

      // Focus camera on selected node
      cameraSystem.focusPosition(mesh.position);
    } else {
      selectedMesh = null;
      dispatch('selectNode', null);
    }
  }

  // ── Reactive Props ─────────────────────────────────────────────────
  $: if (cameraPreset && initialized && cameraSystem) {
    cameraSystem.goToPreset(cameraPreset);
  }

  $: if (focusZone && initialized && cameraSystem) {
    const zone = BUILDING_ZONES.find(z => z.id === focusZone);
    if (zone) {
      const cx = (zone.xRange[0] + zone.xRange[1]) / 2;
      const target = new THREE.Vector3(cx, 6, 0);
      cameraSystem.focusPosition(target, 18);
    }
  }

  $: if (focusNode && initialized && cameraSystem) {
    const mesh = meshByNodeId.get(focusNode);
    if (mesh) {
      if (selectedMesh) {
        resetNodeAppearance(selectedMesh);
        dimEdges(selectedMesh.userData.nodeId);
      }
      selectedMesh = mesh;
      mesh.material.uniforms.uHighlight.value = 0.8;
      mesh.scale.set(1.15, 1.15, 1.15);
      highlightEdges(mesh.userData.nodeId);
      cameraSystem.focusPosition(mesh.position);
      dispatch('selectNode', mesh.userData.node);
    }
  }

  // ══════════════════════════════════════════════════════════════════
  // LIFECYCLE
  // ══════════════════════════════════════════════════════════════════

  function doInit() {
    if (initialized) return;
    initialized = true;
    initScene();
    buildFloor();
    buildLayers();
    buildZoneAtmospheres();
    buildNodes();
    buildEdges();
    buildSpine();
    buildFunnel();

    // Start guided flythrough
    cameraSystem.startFlythrough();

    animate();
    window.addEventListener('resize', onResize);
  }

  function onResize() {
    if (!canvas || !renderer || !camera) return;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (!w || !h) return;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
    resizePostProcessing(composer, w, h);
  }

  onMount(() => {
    if (!canvas.clientWidth || !canvas.clientHeight) {
      const ro = new ResizeObserver(() => {
        if (canvas.clientWidth > 0 && canvas.clientHeight > 0) {
          ro.disconnect();
          doInit();
        }
      });
      ro.observe(canvas);
      return;
    }
    doInit();
  });

  onDestroy(() => {
    if (!initialized) return;
    window.removeEventListener('resize', onResize);
    if (animationId) cancelAnimationFrame(animationId);
    if (controls) controls.dispose();
    if (composer) {
      // Dispose render targets
      composer.renderTarget1.dispose();
      composer.renderTarget2.dispose();
    }
    if (renderer) {
      renderer.dispose();
      renderer.forceContextLoss();
    }
    if (scene) {
      scene.traverse(obj => {
        if (obj.geometry) obj.geometry.dispose();
        if (obj.material) {
          if (Array.isArray(obj.material)) obj.material.forEach(m => {
            if (m.map) m.map.dispose();
            m.dispose();
          });
          else {
            if (obj.material.map) obj.material.map.dispose();
            obj.material.dispose();
          }
        }
      });
    }
  });
</script>

<div class="scene-wrap">
  <canvas
    bind:this={canvas}
    on:mousemove={handleMouseMove}
    on:click={handleClick}
  ></canvas>

  {#if tooltipVisible}
    <div class="tip" style="left: {tooltipX + 14}px; top: {tooltipY - 52}px;">
      <div class="tip-head">
        <span class="tip-dot" style="background: {tooltipColor}"></span>
        <span class="tip-name">{tooltipName}</span>
        <span class="tip-zone" style="color: {tooltipColor}">{tooltipZone}</span>
      </div>
      <div class="tip-meta">{tooltipLines}</div>
      <div class="tip-desc">{tooltipPurpose}</div>
    </div>
  {/if}
</div>

<style>
  .scene-wrap {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }
  .tip {
    position: absolute;
    padding: 10px 14px;
    background: rgba(8, 8, 12, 0.94);
    border: 1px solid rgba(74, 153, 153, 0.25);
    border-radius: 6px;
    pointer-events: none;
    z-index: 10;
    max-width: 340px;
  }
  .tip-head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 4px;
  }
  .tip-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .tip-name {
    font-size: 13px;
    font-weight: 700;
    color: #eee;
  }
  .tip-zone {
    font-size: 9px;
    margin-left: auto;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .tip-meta {
    font-size: 10px;
    color: #556;
    font-family: monospace;
    margin-bottom: 3px;
  }
  .tip-desc {
    font-size: 11px;
    color: #889;
    line-height: 1.4;
  }
</style>
