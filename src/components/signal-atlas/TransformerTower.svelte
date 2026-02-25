<script>
  /**
   * TransformerTower.svelte — 3D visualization of 80 transformer layers
   *
   * Vertical tower with zone-colored slabs, signal spine, orbit controls,
   * hover/click interaction, and optional particle system.
   */

  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
  import { ZONE_COLORS, ZONE_RANGES, zoneForLayer } from '../../lib/zoneConstants.js';

  export let layerData = [];
  export let selectedSignal = 'mean';
  export let selectedLayer = null;
  export let showParticles = false;

  const dispatch = createEventDispatcher();

  let canvas;
  let renderer, scene, camera, controls;
  let animationId;
  let autoRotate = true;
  let autoRotateTimeout;
  let cameraAnimId;

  // Scene objects
  let slabs = [];
  let zoneSeparators = [];
  let spineGeometry, spineMesh;
  let particleSystem;
  let hoverLayer = -1;
  let tooltipEl;
  let tooltipText = '';
  let tooltipX = 0, tooltipY = 0;
  let tooltipVisible = false;

  // Constants
  const SLAB_W = 6;
  const SLAB_H = 0.3;
  const SLAB_D = 6;
  const GAP = 0.05;
  const STACK_STEP = SLAB_H + GAP;
  const TOWER_HEIGHT = 80 * STACK_STEP;
  const HALF_HEIGHT = TOWER_HEIGHT / 2;

  // Convert CSS hex to THREE.Color
  function hexToThreeColor(hex) {
    return new THREE.Color(parseInt(hex.slice(1), 16));
  }

  // Zone colors as THREE.Color objects
  const zoneThreeColors = {};
  for (const [name, hex] of Object.entries(ZONE_COLORS)) {
    zoneThreeColors[name] = hexToThreeColor(hex);
  }

  // Raycasting
  const raycaster = new THREE.Raycaster();
  const mouse = new THREE.Vector2();

  let initialized = false;

  onMount(() => {
    // Guard: canvas inside display:none has zero dimensions — defer init
    if (!canvas.clientWidth || !canvas.clientHeight) {
      const ro = new ResizeObserver((entries) => {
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

  function doInit() {
    if (initialized) return;
    initialized = true;
    initScene();
    buildTower();
    buildSpine();
    if (showParticles) buildParticles();
    animate();
    window.addEventListener('resize', onResize);
  }

  onDestroy(() => {
    if (!initialized) return;
    window.removeEventListener('resize', onResize);
    clearTimeout(autoRotateTimeout);
    if (cameraAnimId) cancelAnimationFrame(cameraAnimId);
    if (animationId) cancelAnimationFrame(animationId);
    if (controls) controls.dispose();
    if (renderer) {
      renderer.dispose();
      renderer.forceContextLoss();
    }
    // Dispose all geometries and materials
    scene?.traverse(obj => {
      if (obj.geometry) obj.geometry.dispose();
      if (obj.material) {
        if (Array.isArray(obj.material)) {
          obj.material.forEach(m => m.dispose());
        } else {
          obj.material.dispose();
        }
      }
    });
  });

  function initScene() {
    scene = new THREE.Scene();
    scene.background = new THREE.Color(0x08080c);
    scene.fog = new THREE.FogExp2(0x08080c, 0.012);

    camera = new THREE.PerspectiveCamera(
      55,
      canvas.clientWidth / canvas.clientHeight,
      0.1,
      500
    );
    camera.position.set(12, HALF_HEIGHT, 12);
    camera.lookAt(0, HALF_HEIGHT, 0);

    renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: false });
    renderer.setSize(canvas.clientWidth, canvas.clientHeight);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.2;

    controls = new OrbitControls(camera, canvas);
    controls.enableDamping = true;
    controls.dampingFactor = 0.05;
    controls.target.set(0, HALF_HEIGHT, 0);
    controls.minDistance = 5;
    controls.maxDistance = 60;
    controls.maxPolarAngle = Math.PI * 0.85;

    controls.addEventListener('start', () => {
      autoRotate = false;
      clearTimeout(autoRotateTimeout);
    });

    controls.addEventListener('end', () => {
      autoRotateTimeout = setTimeout(() => { autoRotate = true; }, 5000);
    });

    // Lighting
    const ambient = new THREE.AmbientLight(0x333344, 0.6);
    scene.add(ambient);

    const dirLight = new THREE.DirectionalLight(0xffffff, 0.8);
    dirLight.position.set(8, TOWER_HEIGHT + 5, 8);
    scene.add(dirLight);

    const pointLight = new THREE.PointLight(0x4a9999, 0.4, 50);
    pointLight.position.set(-5, HALF_HEIGHT, -5);
    scene.add(pointLight);

    // Subtle grid floor
    const gridHelper = new THREE.GridHelper(20, 20, 0x1a1a24, 0x111118);
    gridHelper.position.y = -1;
    scene.add(gridHelper);
  }

  function buildTower() {
    slabs = [];
    const sharedGeometry = new THREE.BoxGeometry(SLAB_W, SLAB_H, SLAB_D);

    for (let i = 0; i < 80; i++) {
      const zone = zoneForLayer(i);
      const color = zoneThreeColors[zone] || new THREE.Color(0x444444);

      const material = new THREE.MeshStandardMaterial({
        color: color.clone().multiplyScalar(0.6),
        emissive: color.clone().multiplyScalar(0.15),
        emissiveIntensity: 0.5,
        transparent: true,
        opacity: 0.75,
        metalness: 0.3,
        roughness: 0.6,
      });

      const mesh = new THREE.Mesh(sharedGeometry, material);
      mesh.position.y = i * STACK_STEP;
      mesh.userData = { layer: i, zone };
      scene.add(mesh);
      slabs.push(mesh);
    }

    // Zone separator rings at boundaries
    const boundaries = [10, 20, 50, 70];
    for (const b of boundaries) {
      const zone = zoneForLayer(b);
      const color = zoneThreeColors[zone] || new THREE.Color(0xffffff);

      const ringGeom = new THREE.TorusGeometry(SLAB_W * 0.55, 0.06, 8, 32);
      const ringMat = new THREE.MeshStandardMaterial({
        color,
        emissive: color,
        emissiveIntensity: 1.5,
        transparent: true,
        opacity: 0.8,
      });

      const ring = new THREE.Mesh(ringGeom, ringMat);
      ring.position.y = b * STACK_STEP - GAP / 2;
      ring.rotation.x = Math.PI / 2;
      scene.add(ring);
      zoneSeparators.push(ring);
    }
  }

  function buildSpine() {
    const points = [];
    for (let i = 0; i < 80; i++) {
      points.push(new THREE.Vector3(0, i * STACK_STEP, 0));
    }

    spineGeometry = new THREE.BufferGeometry().setFromPoints(points);

    // Vertex colors — initialized to white, updated reactively
    const colors = new Float32Array(80 * 3);
    for (let i = 0; i < 80; i++) {
      colors[i * 3] = 1;
      colors[i * 3 + 1] = 1;
      colors[i * 3 + 2] = 1;
    }
    spineGeometry.setAttribute('color', new THREE.BufferAttribute(colors, 3));

    const spineMat = new THREE.LineBasicMaterial({
      vertexColors: true,
      linewidth: 2,
    });

    spineMesh = new THREE.Line(spineGeometry, spineMat);
    scene.add(spineMesh);
  }

  function buildParticles() {
    if (particleSystem) {
      scene.remove(particleSystem);
      particleSystem.geometry.dispose();
      particleSystem.material.dispose();
      particleSystem = null;
    }

    const count = 200;
    const positions = new Float32Array(count * 3);
    const colors = new Float32Array(count * 3);
    const velocities = new Float32Array(count); // upward speed per particle

    for (let i = 0; i < count; i++) {
      positions[i * 3] = (Math.random() - 0.5) * SLAB_W * 0.8;
      positions[i * 3 + 1] = Math.random() * TOWER_HEIGHT;
      positions[i * 3 + 2] = (Math.random() - 0.5) * SLAB_D * 0.8;
      velocities[i] = 0.02 + Math.random() * 0.04;

      const layer = Math.floor(positions[i * 3 + 1] / STACK_STEP);
      const zone = zoneForLayer(Math.min(layer, 79));
      const c = zoneThreeColors[zone] || new THREE.Color(1, 1, 1);
      colors[i * 3] = c.r;
      colors[i * 3 + 1] = c.g;
      colors[i * 3 + 2] = c.b;
    }

    const geom = new THREE.BufferGeometry();
    geom.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    geom.setAttribute('color', new THREE.BufferAttribute(colors, 3));

    const mat = new THREE.PointsMaterial({
      size: 0.12,
      vertexColors: true,
      transparent: true,
      opacity: 0.6,
      sizeAttenuation: true,
    });

    particleSystem = new THREE.Points(geom, mat);
    particleSystem.userData.velocities = velocities;
    scene.add(particleSystem);
  }

  function updateParticles() {
    if (!particleSystem) return;
    const positions = particleSystem.geometry.attributes.position.array;
    const colors = particleSystem.geometry.attributes.color.array;
    const velocities = particleSystem.userData.velocities;
    const count = velocities.length;

    for (let i = 0; i < count; i++) {
      positions[i * 3 + 1] += velocities[i];

      // Wrap around
      if (positions[i * 3 + 1] > TOWER_HEIGHT) {
        positions[i * 3 + 1] = 0;
        positions[i * 3] = (Math.random() - 0.5) * SLAB_W * 0.8;
        positions[i * 3 + 2] = (Math.random() - 0.5) * SLAB_D * 0.8;
      }

      // Update color to match zone
      const layer = Math.floor(positions[i * 3 + 1] / STACK_STEP);
      const zone = zoneForLayer(Math.min(Math.max(layer, 0), 79));
      const c = zoneThreeColors[zone];
      if (c) {
        colors[i * 3] = c.r;
        colors[i * 3 + 1] = c.g;
        colors[i * 3 + 2] = c.b;
      }
    }

    particleSystem.geometry.attributes.position.needsUpdate = true;
    particleSystem.geometry.attributes.color.needsUpdate = true;
  }

  // ── Reactive updates ──────────────────────────────────────────────────

  // Cached normalization values — recomputed only when data/signal change, NOT on hover
  let cachedNorms = []; // per-slab { norm, intensity }
  let cachedByLayer = new Map();

  // Full slab update: recompute normalization + all 80 meshes (data/signal/selection changes only)
  $: if (initialized && slabs.length > 0) updateSlabs(layerData, selectedSignal, selectedLayer);

  function updateSlabs(data, signal, selLayer) {
    cachedByLayer = new Map();
    for (const d of data) cachedByLayer.set(d.layer, d);

    let min = Infinity, max = -Infinity;
    for (const d of data) {
      const v = d[signal];
      if (v != null) {
        if (v < min) min = v;
        if (v > max) max = v;
      }
    }
    if (!isFinite(min)) { min = 0; max = 1; }
    if (max === min) max = min + 1;

    cachedNorms = [];
    for (let i = 0; i < 80; i++) {
      const stat = cachedByLayer.get(i);
      const val = stat ? stat[signal] : null;
      const norm = val != null ? (val - min) / (max - min) : 0.3;
      cachedNorms.push({ norm, intensity: 0.4 + norm * 0.6 });
    }

    applySlabAppearance(selLayer, hoverLayer);
  }

  // Lightweight: applies cached norms + highlight states to meshes
  function applySlabAppearance(selLayer, hovLayer) {
    for (let i = 0; i < 80; i++) {
      const mesh = slabs[i];
      if (!mesh) continue;
      const zone = zoneForLayer(i);
      const baseColor = zoneThreeColors[zone];
      const { norm, intensity } = cachedNorms[i] || { norm: 0.3, intensity: 0.7 };

      mesh.material.opacity = 0.5 + norm * 0.5;
      mesh.material.emissiveIntensity = norm * 1.5;

      if (i === selLayer) {
        mesh.material.emissive.set(0xffffff);
        mesh.material.emissiveIntensity = 0.8;
        mesh.scale.set(1.05, 1.3, 1.05);
      } else if (i === hovLayer) {
        mesh.material.emissive.copy(baseColor).multiplyScalar(0.5);
        mesh.material.emissiveIntensity = 1.2;
        mesh.scale.set(1.02, 1.15, 1.02);
      } else {
        mesh.material.emissive.copy(baseColor).multiplyScalar(0.15 * intensity);
        mesh.scale.set(1, 1, 1);
      }
    }
  }

  // Update signal spine colors
  $: if (initialized && spineGeometry) updateSpine(layerData, selectedSignal);

  function updateSpine(data, signal) {
    const colors = spineGeometry.attributes.color.array;
    const byLayer = new Map();
    for (const d of data) byLayer.set(d.layer, d);

    let min = Infinity, max = -Infinity;
    for (const d of data) {
      const v = d[signal];
      if (v != null) {
        if (v < min) min = v;
        if (v > max) max = v;
      }
    }
    if (!isFinite(min)) { min = 0; max = 1; }
    if (max === min) max = min + 1;

    for (let i = 0; i < 80; i++) {
      const stat = byLayer.get(i);
      const val = stat ? stat[signal] : null;
      const norm = val != null ? (val - min) / (max - min) : 0.5;

      // Blue (low) -> White (mid) -> Red (high)
      if (norm < 0.5) {
        const t = norm * 2;
        colors[i * 3] = t;               // R
        colors[i * 3 + 1] = t;           // G
        colors[i * 3 + 2] = 1;           // B
      } else {
        const t = (norm - 0.5) * 2;
        colors[i * 3] = 1;               // R
        colors[i * 3 + 1] = 1 - t;       // G
        colors[i * 3 + 2] = 1 - t;       // B
      }
    }

    spineGeometry.attributes.color.needsUpdate = true;
  }

  // Toggle particles
  $: if (initialized && scene) {
    if (showParticles && !particleSystem) buildParticles();
    if (!showParticles && particleSystem) {
      scene.remove(particleSystem);
      particleSystem.geometry.dispose();
      particleSystem.material.dispose();
      particleSystem = null;
    }
  }

  // ── Interaction ────────────────────────────────────────────────────────

  let hoverRafPending = false;
  let pendingMouseEvent = null;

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
    const intersects = raycaster.intersectObjects(slabs);

    if (intersects.length > 0) {
      const obj = intersects[0].object;
      const layer = obj.userData.layer;
      if (layer !== hoverLayer) {
        hoverLayer = layer;
        applySlabAppearance(selectedLayer, hoverLayer);
      }

      const zone = obj.userData.zone;
      const stat = cachedByLayer.get(layer);
      const val = stat ? stat[selectedSignal] : null;
      tooltipText = `Layer ${layer} (${zone})${val != null ? ` | ${selectedSignal}: ${fmtVal(val)}` : ''}`;
      tooltipX = e.clientX - rect.left;
      tooltipY = e.clientY - rect.top;
      tooltipVisible = true;
    } else {
      if (hoverLayer >= 0) {
        hoverLayer = -1;
        applySlabAppearance(selectedLayer, hoverLayer);
      }
      tooltipVisible = false;
    }
  }

  function handleClick(e) {
    if (!canvas || !camera) return;
    const rect = canvas.getBoundingClientRect();
    mouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    mouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    raycaster.setFromCamera(mouse, camera);
    const intersects = raycaster.intersectObjects(slabs);

    if (intersects.length > 0) {
      const layer = intersects[0].object.userData.layer;
      dispatch('layerSelect', layer);

      // Smooth zoom toward the clicked layer
      const targetY = layer * STACK_STEP;
      animateCameraTo(camera.position.x * 0.8, targetY, camera.position.z * 0.8, targetY);
    }
  }

  function animateCameraTo(x, y, z, lookY) {
    // Cancel any in-flight camera animation
    if (cameraAnimId) cancelAnimationFrame(cameraAnimId);
    cameraAnimId = null;

    const startPos = camera.position.clone();
    const startTarget = controls.target.clone();
    const endPos = new THREE.Vector3(x, y, z);
    const endTarget = new THREE.Vector3(0, lookY, 0);
    let t = 0;

    function step() {
      t += 0.03;
      if (t > 1) t = 1;
      const ease = t * (2 - t); // ease-out quadratic

      camera.position.lerpVectors(startPos, endPos, ease);
      controls.target.lerpVectors(startTarget, endTarget, ease);
      controls.update();

      if (t < 1) {
        cameraAnimId = requestAnimationFrame(step);
      } else {
        cameraAnimId = null;
      }
    }
    step();
  }

  // Public method: focus on a zone range
  export function focusZone(zoneName) {
    const range = ZONE_RANGES.find(z => z.name === zoneName);
    if (!range) return;
    const midLayer = (range.start + range.end) / 2;
    const midY = midLayer * STACK_STEP;
    animateCameraTo(10, midY, 10, midY);
  }

  function handleMouseLeave() {
    if (hoverLayer >= 0) {
      hoverLayer = -1;
      applySlabAppearance(selectedLayer, hoverLayer);
    }
    tooltipVisible = false;
  }

  function fmtVal(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }

  // ── Animation loop ─────────────────────────────────────────────────────

  function animate() {
    animationId = requestAnimationFrame(animate);

    if (autoRotate) {
      const t = performance.now() * 0.0001;
      const dist = camera.position.length();
      camera.position.x = Math.cos(t) * dist * 0.7;
      camera.position.z = Math.sin(t) * dist * 0.7;
      camera.lookAt(controls.target);
    }

    controls.update();

    if (showParticles) updateParticles();

    // Subtle zone separator ring pulse
    const pulse = Math.sin(performance.now() * 0.003) * 0.3 + 0.7;
    for (const ring of zoneSeparators) {
      ring.material.opacity = pulse * 0.8;
    }

    renderer.render(scene, camera);
  }

  function onResize() {
    if (!canvas || !renderer || !camera) return;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (!w || !h) return;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  }
</script>

<div class="tower-container">
  <canvas
    bind:this={canvas}
    class="tower-canvas"
    on:mousemove={handleMouseMove}
    on:click={handleClick}
    on:mouseleave={handleMouseLeave}
    on:webglcontextlost|preventDefault={() => console.warn('WebGL context lost')}
    on:webglcontextrestored={() => { if (renderer) renderer.setSize(canvas.clientWidth, canvas.clientHeight); }}
    aria-label="3D transformer layer tower visualization"
  ></canvas>

  {#if tooltipVisible}
    <div
      class="tower-tooltip"
      style="left: {tooltipX + 12}px; top: {tooltipY - 24}px"
    >
      {tooltipText}
    </div>
  {/if}
</div>

<style>
  .tower-container {
    width: 100%;
    height: 100%;
    position: relative;
  }

  .tower-canvas {
    width: 100%;
    height: 100%;
    display: block;
    cursor: grab;
  }

  .tower-canvas:active {
    cursor: grabbing;
  }

  .tower-tooltip {
    position: absolute;
    pointer-events: none;
    background: rgba(13, 13, 18, 0.92);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    padding: 4px 10px;
    font-size: 11px;
    font-family: monospace;
    color: var(--text-primary, #fff);
    white-space: nowrap;
    z-index: 10;
  }
</style>
