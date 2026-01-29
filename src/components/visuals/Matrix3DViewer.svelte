<script>
  /**
   * Matrix3DViewer.svelte
   *
   * 3D visualization of actual matrix data.
   * Renders tensor values as a 3D surface/bar chart that you can rotate and inspect.
   * Shows real data - if empty, shows empty grid.
   */

  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

  export let data = []; // 2D array of values
  export let title = 'Matrix';
  export let rowLabels = [];
  export let colLabels = [];
  export let colorScheme = 'diverging'; // 'diverging' (blue-white-red) or 'sequential' (black-green)

  const dispatch = createEventDispatcher();

  let container;
  let canvas;
  let renderer, scene, camera, controls;
  let animationId;
  let barMeshes = [];
  let gridHelper;

  // Hover state
  let hoveredCell = null;
  let tooltipPosition = { x: 0, y: 0 };
  let raycaster = new THREE.Raycaster();
  let mouse = new THREE.Vector2();

  // Computed values
  $: numRows = data.length;
  $: numCols = data[0]?.length || 0;
  $: hasData = numRows > 0 && numCols > 0;
  $: dataStats = computeStats(data);

  function computeStats(matrix) {
    if (!matrix || matrix.length === 0) return { min: 0, max: 0, mean: 0, absMax: 1 };

    let min = Infinity, max = -Infinity, sum = 0, count = 0;
    for (const row of matrix) {
      for (const val of row) {
        if (typeof val === 'number' && !isNaN(val)) {
          min = Math.min(min, val);
          max = Math.max(max, val);
          sum += val;
          count++;
        }
      }
    }

    if (count === 0) return { min: 0, max: 0, mean: 0, absMax: 1 };

    return {
      min,
      max,
      mean: sum / count,
      absMax: Math.max(Math.abs(min), Math.abs(max)) || 1
    };
  }

  function getColor(value, stats) {
    if (colorScheme === 'diverging') {
      // Blue (negative) - White (zero) - Red (positive)
      const normalized = value / stats.absMax;
      if (normalized < 0) {
        const intensity = Math.abs(normalized);
        return new THREE.Color(
          0.2 + 0.3 * (1 - intensity),
          0.4 + 0.4 * (1 - intensity),
          0.8 + 0.2 * (1 - intensity)
        );
      } else {
        const intensity = normalized;
        return new THREE.Color(
          0.8 + 0.2 * intensity,
          0.4 + 0.4 * (1 - intensity),
          0.2 + 0.3 * (1 - intensity)
        );
      }
    } else {
      // Sequential: black to green
      const normalized = (value - stats.min) / (stats.max - stats.min || 1);
      return new THREE.Color(0.1, 0.2 + 0.7 * normalized, 0.1 + 0.2 * normalized);
    }
  }

  onMount(() => {
    initScene();
    renderMatrix();
    animate();

    window.addEventListener('resize', onWindowResize);
  });

  onDestroy(() => {
    window.removeEventListener('resize', onWindowResize);
    if (animationId) cancelAnimationFrame(animationId);
    if (renderer) renderer.dispose();
    if (controls) controls.dispose();
  });

  // Re-render when data changes
  $: if (renderer && data) {
    renderMatrix();
  }

  function initScene() {
    scene = new THREE.Scene();
    scene.background = new THREE.Color(0x08080c);

    const aspect = container.clientWidth / container.clientHeight;
    camera = new THREE.PerspectiveCamera(50, aspect, 0.1, 1000);
    camera.position.set(15, 15, 15);

    renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    renderer.setSize(container.clientWidth, container.clientHeight);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));

    controls = new OrbitControls(camera, canvas);
    controls.enableDamping = true;
    controls.dampingFactor = 0.05;
    controls.minDistance = 5;
    controls.maxDistance = 100;

    // Lighting
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.4);
    scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(10, 20, 10);
    scene.add(directionalLight);

    const backLight = new THREE.DirectionalLight(0xffffff, 0.3);
    backLight.position.set(-10, 10, -10);
    scene.add(backLight);

    // Mouse events
    canvas.addEventListener('mousemove', onMouseMove);
    canvas.addEventListener('click', onCanvasClick);
  }

  function clearBars() {
    for (const mesh of barMeshes) {
      scene.remove(mesh);
      mesh.geometry.dispose();
      mesh.material.dispose();
    }
    barMeshes = [];

    if (gridHelper) {
      scene.remove(gridHelper);
      gridHelper = null;
    }
  }

  function renderMatrix() {
    clearBars();

    if (!hasData) {
      // Show empty state
      addEmptyGrid();
      return;
    }

    const spacing = 0.6;
    const barSize = 0.5;
    const heightScale = 5 / dataStats.absMax;

    // Center the matrix
    const offsetX = (numCols - 1) * spacing / 2;
    const offsetZ = (numRows - 1) * spacing / 2;

    // Add base grid
    const gridSize = Math.max(numRows, numCols) * spacing + 2;
    gridHelper = new THREE.GridHelper(gridSize, Math.max(numRows, numCols), 0x333344, 0x222233);
    gridHelper.position.y = -0.01;
    scene.add(gridHelper);

    // Create bars for each cell
    for (let row = 0; row < numRows; row++) {
      for (let col = 0; col < numCols; col++) {
        const value = data[row][col];
        if (typeof value !== 'number' || isNaN(value)) continue;

        const height = Math.abs(value) * heightScale;
        const minHeight = 0.05; // Minimum visible height for zero values
        const actualHeight = Math.max(height, minHeight);

        const geometry = new THREE.BoxGeometry(barSize, actualHeight, barSize);
        const color = getColor(value, dataStats);
        const material = new THREE.MeshPhongMaterial({
          color,
          transparent: true,
          opacity: 0.9,
          shininess: 30
        });

        const mesh = new THREE.Mesh(geometry, material);

        // Position: negative values go below the grid
        const yPos = value >= 0 ? actualHeight / 2 : -actualHeight / 2;
        mesh.position.set(
          col * spacing - offsetX,
          yPos,
          row * spacing - offsetZ
        );

        // Store cell data for hover
        mesh.userData = {
          row,
          col,
          value,
          rowLabel: rowLabels[row] || `R${row}`,
          colLabel: colLabels[col] || `C${col}`
        };

        scene.add(mesh);
        barMeshes.push(mesh);
      }
    }

    // Position camera to see the whole matrix
    const maxDim = Math.max(numRows, numCols) * spacing;
    camera.position.set(maxDim * 0.8, maxDim * 0.6, maxDim * 0.8);
    controls.target.set(0, 0, 0);
    controls.update();
  }

  function addEmptyGrid() {
    const gridSize = 10;
    gridHelper = new THREE.GridHelper(gridSize, 10, 0x333344, 0x222233);
    scene.add(gridHelper);

    camera.position.set(8, 6, 8);
    controls.target.set(0, 0, 0);
    controls.update();
  }

  function onMouseMove(event) {
    const rect = canvas.getBoundingClientRect();
    mouse.x = ((event.clientX - rect.left) / rect.width) * 2 - 1;
    mouse.y = -((event.clientY - rect.top) / rect.height) * 2 + 1;

    tooltipPosition = { x: event.clientX - rect.left, y: event.clientY - rect.top };

    // Raycast
    raycaster.setFromCamera(mouse, camera);
    const intersects = raycaster.intersectObjects(barMeshes);

    // Reset previous hover
    if (hoveredCell) {
      const prevMesh = barMeshes.find(m =>
        m.userData.row === hoveredCell.row && m.userData.col === hoveredCell.col
      );
      if (prevMesh) {
        prevMesh.material.emissive.setHex(0x000000);
      }
    }

    if (intersects.length > 0) {
      const mesh = intersects[0].object;
      hoveredCell = mesh.userData;
      mesh.material.emissive.setHex(0x444444);
    } else {
      hoveredCell = null;
    }
  }

  function onCanvasClick() {
    if (hoveredCell) {
      dispatch('cellSelect', {
        row: hoveredCell.row,
        col: hoveredCell.col,
        value: hoveredCell.value,
        rowLabel: hoveredCell.rowLabel,
        colLabel: hoveredCell.colLabel
      });
    }
  }

  function animate() {
    animationId = requestAnimationFrame(animate);
    controls.update();
    renderer.render(scene, camera);
  }

  function onWindowResize() {
    if (!container || !camera || !renderer) return;
    camera.aspect = container.clientWidth / container.clientHeight;
    camera.updateProjectionMatrix();
    renderer.setSize(container.clientWidth, container.clientHeight);
  }

  function resetCamera() {
    if (!hasData) {
      camera.position.set(8, 6, 8);
    } else {
      const maxDim = Math.max(numRows, numCols) * 0.6;
      camera.position.set(maxDim * 0.8, maxDim * 0.6, maxDim * 0.8);
    }
    controls.target.set(0, 0, 0);
    controls.update();
  }

  function viewTop() {
    const dist = Math.max(numRows, numCols) * 0.6 || 10;
    camera.position.set(0, dist, 0.01);
    controls.target.set(0, 0, 0);
    controls.update();
  }

  function viewFront() {
    const dist = Math.max(numRows, numCols) * 0.6 || 10;
    camera.position.set(0, dist * 0.3, dist);
    controls.target.set(0, 0, 0);
    controls.update();
  }

  function viewSide() {
    const dist = Math.max(numRows, numCols) * 0.6 || 10;
    camera.position.set(dist, dist * 0.3, 0);
    controls.target.set(0, 0, 0);
    controls.update();
  }
</script>

<div class="matrix-3d-viewer" bind:this={container}>
  <div class="header">
    <h3>{title}</h3>
    <div class="stats">
      {#if hasData}
        <span class="stat">Rows: {numRows}</span>
        <span class="stat">Cols: {numCols}</span>
        <span class="stat">Min: {dataStats.min.toFixed(4)}</span>
        <span class="stat">Max: {dataStats.max.toFixed(4)}</span>
        <span class="stat">Mean: {dataStats.mean.toFixed(4)}</span>
      {:else}
        <span class="stat empty">No data</span>
      {/if}
    </div>
  </div>

  <div class="canvas-area">
    <canvas bind:this={canvas}></canvas>

    {#if hoveredCell}
      <div
        class="tooltip"
        style="left: {tooltipPosition.x + 15}px; top: {tooltipPosition.y + 15}px;"
      >
        <div class="tooltip-header">[{hoveredCell.row}, {hoveredCell.col}]</div>
        <div class="tooltip-row">
          <span class="label">Row:</span>
          <span class="value">{hoveredCell.rowLabel}</span>
        </div>
        <div class="tooltip-row">
          <span class="label">Col:</span>
          <span class="value">{hoveredCell.colLabel}</span>
        </div>
        <div class="tooltip-row value-row">
          <span class="label">Value:</span>
          <span class="value">{hoveredCell.value.toFixed(6)}</span>
        </div>
      </div>
    {/if}

    {#if !hasData}
      <div class="empty-overlay">
        <div class="empty-message">
          <span class="icon">&#9744;</span>
          <span>Matrix is empty</span>
          <span class="hint">Data will appear when the model has learned</span>
        </div>
      </div>
    {/if}
  </div>

  <div class="controls">
    <button on:click={resetCamera} title="Reset camera to default view">Reset</button>
    <button on:click={viewTop} title="View from top">Top</button>
    <button on:click={viewFront} title="View from front">Front</button>
    <button on:click={viewSide} title="View from side">Side</button>
  </div>
</div>

<style>
  .matrix-3d-viewer {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #0a0a0f;
    border-radius: 8px;
    overflow: hidden;
  }

  .header {
    padding: 12px 16px;
    background: linear-gradient(135deg, #0f0f14 0%, #0d0d12 100%);
    border-bottom: 1px solid #1a1a24;
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .header h3 {
    margin: 0;
    font-size: 13px;
    color: #4a9;
    font-weight: 600;
  }

  .stats {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .stat {
    font-size: 10px;
    color: #888;
    font-family: monospace;
  }

  .stat.empty {
    color: #666;
    font-style: italic;
  }

  .canvas-area {
    flex: 1;
    position: relative;
    min-height: 0;
  }

  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }

  .tooltip {
    position: absolute;
    background: rgba(13, 13, 18, 0.95);
    border: 1px solid #4a9;
    border-radius: 6px;
    padding: 8px 12px;
    pointer-events: none;
    z-index: 100;
    min-width: 150px;
    backdrop-filter: blur(8px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
  }

  .tooltip-header {
    font-size: 12px;
    font-weight: bold;
    color: #4a9;
    margin-bottom: 6px;
    padding-bottom: 4px;
    border-bottom: 1px solid #2a2a34;
    font-family: monospace;
  }

  .tooltip-row {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 10px;
    margin-bottom: 2px;
  }

  .tooltip-row .label {
    color: #888;
  }

  .tooltip-row .value {
    color: #ccc;
    font-family: monospace;
  }

  .tooltip-row.value-row .value {
    color: #4a9;
    font-weight: bold;
  }

  .empty-overlay {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
  }

  .empty-message {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    color: #555;
    font-size: 14px;
  }

  .empty-message .icon {
    font-size: 32px;
    opacity: 0.5;
  }

  .empty-message .hint {
    font-size: 11px;
    color: #444;
    font-style: italic;
  }

  .controls {
    display: flex;
    gap: 8px;
    padding: 8px 12px;
    background: #0d0d12;
    border-top: 1px solid #1a1a24;
  }

  .controls button {
    padding: 6px 12px;
    background: linear-gradient(135deg, #1a1a24 0%, #16161e 100%);
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #999;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .controls button:hover {
    background: linear-gradient(135deg, #252530 0%, #1f1f28 100%);
    border-color: #4a9;
    color: #ccc;
  }
</style>
