<script>
  /**
   * TransformerVisuals.svelte
   *
   * Interactive 3D visualizations of transformer architecture concepts
   * Helps users understand token flow, attention mechanisms, and layer structure
   */

  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

  let canvas;
  let renderer, scene, camera, controls;
  let animationId;

  // Visualization concepts
  const concepts = [
    { id: 'token-flow', name: 'Token → Vector Flow', icon: '🔤' },
    { id: 'attention', name: 'Attention Mechanism (Q, K, V)', icon: '👁️' },
    { id: 'gqa', name: 'Grouped Query Attention', icon: '🔗' },
    { id: 'layers', name: 'Layer Structure (80 layers)', icon: '📚' },
    { id: 'kv-cache', name: 'KV Cache Growth', icon: '💾' },
    { id: 'single-head', name: 'Single Head Detail', icon: '🔍' }
  ];

  let activeConcept = 'token-flow';
  let isAnimating = true;
  let time = 0;

  // Llama 3.3 70B architecture constants
  const ARCH = {
    embeddingDim: 8192,
    numLayers: 80,
    numQHeads: 64,
    numKVHeads: 8,
    headDim: 128,
    vocabSize: 128256,
    maxSeqLen: 131072
  };

  // Layer zones
  const ZONES = {
    glutamate: { start: 0, end: 10, color: 0xff4444, name: 'Glutamate (Activation)' },
    gaba: { start: 10, end: 20, color: 0x4444ff, name: 'GABA (Inhibition)' },
    ach: { start: 20, end: 50, color: 0x44ff44, name: 'ACh (Learning)' },
    ne: { start: 50, end: 70, color: 0xffaa44, name: 'NE (Amplification)' },
    dopamine: { start: 70, end: 80, color: 0xff44ff, name: 'DA (Output)' }
  };

  onMount(() => {
    initScene();
    renderConcept(activeConcept);
    animate();

    window.addEventListener('resize', onWindowResize);
  });

  onDestroy(() => {
    window.removeEventListener('resize', onWindowResize);
    if (animationId) cancelAnimationFrame(animationId);
    if (renderer) renderer.dispose();
    if (controls) controls.dispose();
  });

  function initScene() {
    // Scene
    scene = new THREE.Scene();
    scene.background = new THREE.Color(0x08080c);
    scene.fog = new THREE.Fog(0x08080c, 20, 100);

    // Camera
    camera = new THREE.PerspectiveCamera(
      60,
      canvas.clientWidth / canvas.clientHeight,
      0.1,
      1000
    );
    camera.position.set(10, 10, 10);

    // Renderer
    renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    renderer.setSize(canvas.clientWidth, canvas.clientHeight);
    renderer.setPixelRatio(window.devicePixelRatio);

    // Controls
    controls = new OrbitControls(camera, canvas);
    controls.enableDamping = true;
    controls.dampingFactor = 0.05;

    // Lights
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.4);
    scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(10, 10, 10);
    scene.add(directionalLight);

    const pointLight = new THREE.PointLight(0x4a9999, 0.6);
    pointLight.position.set(-10, 10, -10);
    scene.add(pointLight);
  }

  function clearScene() {
    // Remove all objects except lights
    const objectsToRemove = [];
    scene.traverse((object) => {
      if (object.type === 'Mesh' || object.type === 'Line' || object.type === 'Points') {
        objectsToRemove.push(object);
      }
    });
    objectsToRemove.forEach(obj => {
      scene.remove(obj);
      if (obj.geometry) obj.geometry.dispose();
      if (obj.material) {
        if (Array.isArray(obj.material)) {
          obj.material.forEach(mat => mat.dispose());
        } else {
          obj.material.dispose();
        }
      }
    });
  }

  function renderConcept(conceptId) {
    clearScene();
    time = 0;

    switch (conceptId) {
      case 'token-flow':
        renderTokenFlow();
        camera.position.set(15, 8, 15);
        break;
      case 'attention':
        renderAttentionMechanism();
        camera.position.set(12, 10, 12);
        break;
      case 'gqa':
        renderGQA();
        camera.position.set(10, 12, 10);
        break;
      case 'layers':
        renderLayerStructure();
        camera.position.set(8, 40, 30);
        break;
      case 'kv-cache':
        renderKVCache();
        camera.position.set(15, 10, 15);
        break;
      case 'single-head':
        renderSingleHead();
        camera.position.set(8, 5, 8);
        break;
    }

    controls.update();
  }

  function renderTokenFlow() {
    // Word "Hello" as text
    const wordGeo = new THREE.BoxGeometry(2, 0.5, 0.5);
    const wordMat = new THREE.MeshPhongMaterial({ color: 0xcccccc });
    const word = new THREE.Mesh(wordGeo, wordMat);
    word.position.set(-10, 5, 0);
    scene.add(word);
    addLabel(word.position.clone().add(new THREE.Vector3(0, 1, 0)), 'Word: "Hello"', 0xcccccc);

    // Arrow to token ID
    addArrow(new THREE.Vector3(-10, 5, 0), new THREE.Vector3(-5, 5, 0), 0x4a9999);

    // Token ID box
    const tokenGeo = new THREE.BoxGeometry(1, 1, 1);
    const tokenMat = new THREE.MeshPhongMaterial({ color: 0xff9944 });
    const token = new THREE.Mesh(tokenGeo, tokenMat);
    token.position.set(-5, 5, 0);
    scene.add(token);
    addLabel(token.position.clone().add(new THREE.Vector3(0, 1.5, 0)), 'Token ID: 31373', 0xff9944);

    // Arrow to embedding lookup
    addArrow(new THREE.Vector3(-5, 5, 0), new THREE.Vector3(0, 5, 0), 0x4a9999);

    // Embedding matrix (128256 × 8192)
    const matrixGeo = new THREE.BoxGeometry(4, 6, 0.5);
    const matrixMat = new THREE.MeshPhongMaterial({
      color: 0x44aa99,
      transparent: true,
      opacity: 0.7
    });
    const matrix = new THREE.Mesh(matrixGeo, matrixMat);
    matrix.position.set(0, 5, 0);
    scene.add(matrix);
    addLabel(matrix.position.clone().add(new THREE.Vector3(0, 3.5, 0)), 'Embedding Matrix', 0x44aa99);
    addLabel(matrix.position.clone().add(new THREE.Vector3(0, -3.5, 0)), '128,256 × 8,192', 0x888888);

    // Highlight selected row
    const rowGeo = new THREE.BoxGeometry(4, 0.05, 0.5);
    const rowMat = new THREE.MeshPhongMaterial({ color: 0xffff00, emissive: 0xffff00, emissiveIntensity: 0.5 });
    const row = new THREE.Mesh(rowGeo, rowMat);
    row.position.set(0, 2, 0);
    scene.add(row);

    // Arrow to vector
    addArrow(new THREE.Vector3(2, 5, 0), new THREE.Vector3(6, 5, 0), 0x4a9999);

    // Vector visualization (8192 dimensions)
    const vectorGroup = new THREE.Group();
    const numSamples = 64; // Sample dimensions
    for (let i = 0; i < numSamples; i++) {
      const height = Math.random() * 2 - 1; // Random values
      const cubeGeo = new THREE.BoxGeometry(0.08, Math.abs(height), 0.08);
      const cubeMat = new THREE.MeshPhongMaterial({
        color: height > 0 ? 0x44ff44 : 0xff4444
      });
      const cube = new THREE.Mesh(cubeGeo, cubeMat);
      cube.position.set(
        (i % 8) * 0.12,
        height / 2,
        Math.floor(i / 8) * 0.12
      );
      vectorGroup.add(cube);
    }
    vectorGroup.position.set(8, 5, -0.5);
    scene.add(vectorGroup);
    addLabel(new THREE.Vector3(8, 7, 0), 'Vector (8,192 dims)', 0x44ff44);
    addLabel(new THREE.Vector3(8, 3, 0), 'Showing 64 samples', 0x888888);
  }

  function renderAttentionMechanism() {
    const seqLen = 8; // Simplified sequence
    const spacing = 1.5;

    // Q, K, V matrices
    const matrices = [
      { name: 'Q', color: 0xff4444, pos: new THREE.Vector3(-6, 0, 0), dims: [seqLen, ARCH.numQHeads, ARCH.headDim] },
      { name: 'K', color: 0x44ff44, pos: new THREE.Vector3(0, 0, 0), dims: [seqLen, ARCH.numKVHeads, ARCH.headDim] },
      { name: 'V', color: 0x4444ff, pos: new THREE.Vector3(6, 0, 0), dims: [seqLen, ARCH.numKVHeads, ARCH.headDim] }
    ];

    matrices.forEach(mat => {
      const geo = new THREE.BoxGeometry(2, 4, 1);
      const material = new THREE.MeshPhongMaterial({
        color: mat.color,
        transparent: true,
        opacity: 0.8
      });
      const mesh = new THREE.Mesh(geo, material);
      mesh.position.copy(mat.pos);
      scene.add(mesh);

      addLabel(mat.pos.clone().add(new THREE.Vector3(0, 3, 0)), mat.name, mat.color);
      addLabel(mat.pos.clone().add(new THREE.Vector3(0, -2.5, 0)),
        `[${mat.dims[0]}, ${mat.dims[1]}, ${mat.dims[2]}]`, 0x888888);
    });

    // Q @ K^T = Scores
    addArrow(new THREE.Vector3(-4, 0, 0), new THREE.Vector3(0, 4, 0), 0xffaa44);
    const scoresGeo = new THREE.BoxGeometry(3, 3, 0.3);
    const scoresMat = new THREE.MeshPhongMaterial({ color: 0xffaa44, transparent: true, opacity: 0.7 });
    const scores = new THREE.Mesh(scoresGeo, scoresMat);
    scores.position.set(0, 6, 0);
    scene.add(scores);
    addLabel(new THREE.Vector3(0, 8, 0), 'Attention Scores', 0xffaa44);
    addLabel(new THREE.Vector3(0, 4.5, 0), 'Q @ K^T', 0x888888);

    // Softmax
    addArrow(new THREE.Vector3(0, 6, 0), new THREE.Vector3(4, 6, 0), 0xff44ff);
    const softmaxGeo = new THREE.BoxGeometry(2, 3, 0.3);
    const softmaxMat = new THREE.MeshPhongMaterial({ color: 0xff44ff, transparent: true, opacity: 0.7 });
    const softmax = new THREE.Mesh(softmaxGeo, softmaxMat);
    softmax.position.set(5, 6, 0);
    scene.add(softmax);
    addLabel(new THREE.Vector3(5, 8, 0), 'Softmax', 0xff44ff);
    addLabel(new THREE.Vector3(5, 4.5, 0), 'Attention Weights', 0x888888);

    // Weights @ V = Output
    addArrow(new THREE.Vector3(5, 5, 0), new THREE.Vector3(6, 2, 0), 0x44ffff);
    addArrow(new THREE.Vector3(6, 0, 0), new THREE.Vector3(8, 0, 0), 0x44ffff);
    const outputGeo = new THREE.BoxGeometry(2, 4, 1);
    const outputMat = new THREE.MeshPhongMaterial({ color: 0x44ffff, transparent: true, opacity: 0.8 });
    const output = new THREE.Mesh(outputGeo, outputMat);
    output.position.set(10, 0, 0);
    scene.add(output);
    addLabel(new THREE.Vector3(10, 3, 0), 'Output', 0x44ffff);
    addLabel(new THREE.Vector3(10, -2.5, 0), 'Weights @ V', 0x888888);
  }

  function renderGQA() {
    // Show how 8 KV heads serve 64 Q heads
    const radius = 6;
    const kvHeadRadius = 0.3;
    const qHeadRadius = 0.15;

    // KV heads in inner circle
    const kvGroup = new THREE.Group();
    for (let i = 0; i < ARCH.numKVHeads; i++) {
      const angle = (i / ARCH.numKVHeads) * Math.PI * 2;
      const x = Math.cos(angle) * (radius * 0.3);
      const z = Math.sin(angle) * (radius * 0.3);

      const geo = new THREE.SphereGeometry(kvHeadRadius, 16, 16);
      const mat = new THREE.MeshPhongMaterial({ color: 0x44ff44, emissive: 0x44ff44, emissiveIntensity: 0.3 });
      const sphere = new THREE.Mesh(geo, mat);
      sphere.position.set(x, 0, z);
      kvGroup.add(sphere);

      // Label
      addLabel(new THREE.Vector3(x, 1, z), `KV${i}`, 0x44ff44);
    }
    scene.add(kvGroup);

    // Q heads in outer circle
    const qGroup = new THREE.Group();
    for (let i = 0; i < ARCH.numQHeads; i++) {
      const angle = (i / ARCH.numQHeads) * Math.PI * 2;
      const x = Math.cos(angle) * radius;
      const z = Math.sin(angle) * radius;

      const geo = new THREE.SphereGeometry(qHeadRadius, 12, 12);
      const mat = new THREE.MeshPhongMaterial({ color: 0xff4444 });
      const sphere = new THREE.Mesh(geo, mat);
      sphere.position.set(x, 0, z);
      qGroup.add(sphere);

      // Connect to corresponding KV head (8 Q heads per KV head)
      const kvIndex = Math.floor(i / 8);
      const kvAngle = (kvIndex / ARCH.numKVHeads) * Math.PI * 2;
      const kvX = Math.cos(kvAngle) * (radius * 0.3);
      const kvZ = Math.sin(kvAngle) * (radius * 0.3);

      const points = [
        new THREE.Vector3(x, 0, z),
        new THREE.Vector3(kvX, 0, kvZ)
      ];
      const lineGeo = new THREE.BufferGeometry().setFromPoints(points);
      const lineMat = new THREE.LineBasicMaterial({
        color: 0x888888,
        transparent: true,
        opacity: 0.2
      });
      const line = new THREE.Line(lineGeo, lineMat);
      qGroup.add(line);
    }
    scene.add(qGroup);

    // Labels
    addLabel(new THREE.Vector3(0, 3, 0), 'Grouped Query Attention', 0xffffff);
    addLabel(new THREE.Vector3(0, -2, 0), '64 Q heads → 8 KV heads', 0x888888);
    addLabel(new THREE.Vector3(0, -3, 0), '8:1 sharing ratio', 0x888888);
  }

  function renderLayerStructure() {
    const layerHeight = 0.4;
    const layerGap = 0.1;
    const totalHeight = (layerHeight + layerGap) * ARCH.numLayers;

    for (let i = 0; i < ARCH.numLayers; i++) {
      const y = i * (layerHeight + layerGap) - totalHeight / 2;

      // Determine zone and color
      let color = 0x888888;
      let zoneName = '';
      for (const [zone, info] of Object.entries(ZONES)) {
        if (i >= info.start && i < info.end) {
          color = info.color;
          zoneName = zone;
          break;
        }
      }

      // Layer box
      const geo = new THREE.BoxGeometry(4, layerHeight, 2);
      const mat = new THREE.MeshPhongMaterial({
        color,
        transparent: true,
        opacity: 0.8
      });
      const mesh = new THREE.Mesh(geo, mat);
      mesh.position.set(0, y, 0);
      scene.add(mesh);

      // Label every 10 layers
      if (i % 10 === 0 || i === ARCH.numLayers - 1) {
        addLabel(new THREE.Vector3(3, y, 0), `L${i}`, color);
      }
    }

    // Zone labels
    let yOffset = -totalHeight / 2;
    for (const [zone, info] of Object.entries(ZONES)) {
      const zoneHeight = (info.end - info.start) * (layerHeight + layerGap);
      const y = yOffset + zoneHeight / 2;
      addLabel(new THREE.Vector3(-5, y, 0), info.name, info.color);
      yOffset += zoneHeight;
    }

    // Title
    addLabel(new THREE.Vector3(0, totalHeight / 2 + 2, 0), '80 Transformer Layers', 0xffffff);
  }

  function renderKVCache() {
    const maxSeq = 32; // Show first 32 tokens
    const spacing = 0.3;

    // Animate growing cache
    const currentSeq = Math.min(maxSeq, Math.floor(time * 2) % maxSeq || 1);

    for (let layer = 0; layer < 8; layer++) { // Show 8 layers
      for (let seq = 0; seq < currentSeq; seq++) {
        for (let head = 0; head < ARCH.numKVHeads; head++) {
          // K cache cube
          const kGeo = new THREE.BoxGeometry(0.15, 0.15, 0.15);
          const kMat = new THREE.MeshPhongMaterial({
            color: 0x44ff44,
            opacity: 0.7 + (seq / currentSeq) * 0.3,
            transparent: true
          });
          const k = new THREE.Mesh(kGeo, kMat);
          k.position.set(
            seq * spacing - (maxSeq * spacing) / 2,
            layer * spacing,
            head * spacing - 1
          );
          scene.add(k);

          // V cache cube
          const vGeo = new THREE.BoxGeometry(0.15, 0.15, 0.15);
          const vMat = new THREE.MeshPhongMaterial({
            color: 0x4444ff,
            opacity: 0.7 + (seq / currentSeq) * 0.3,
            transparent: true
          });
          const v = new THREE.Mesh(vGeo, vMat);
          v.position.set(
            seq * spacing - (maxSeq * spacing) / 2,
            layer * spacing,
            head * spacing + 1
          );
          scene.add(v);
        }
      }
    }

    // Labels
    addLabel(new THREE.Vector3(0, 4, -1), 'K Cache', 0x44ff44);
    addLabel(new THREE.Vector3(0, 4, 1), 'V Cache', 0x4444ff);
    addLabel(new THREE.Vector3(0, -2, 0), `Tokens: ${currentSeq}/${maxSeq}`, 0xffffff);
    addLabel(new THREE.Vector3(0, -3, 0), `Shape: [80, ${currentSeq}, 8, 128]`, 0x888888);

    // Memory size
    const kvSize = (80 * currentSeq * 8 * 128 * 2 * 2) / (1024 * 1024); // 2 bytes per fp16, 2 for K+V
    addLabel(new THREE.Vector3(0, -4, 0), `Memory: ${kvSize.toFixed(1)} MB`, 0xffaa44);
  }

  function renderSingleHead() {
    // Show one attention head in detail
    const seqLen = 8;
    const headDim = ARCH.headDim;
    const spacing = 0.1;

    // Q vector for one position
    const qGroup = new THREE.Group();
    for (let i = 0; i < 16; i++) { // Sample 16 dims
      const val = Math.sin(i * 0.5) * 0.5;
      const geo = new THREE.BoxGeometry(0.15, Math.abs(val), 0.15);
      const mat = new THREE.MeshPhongMaterial({ color: 0xff4444 });
      const cube = new THREE.Mesh(geo, mat);
      cube.position.set(i * 0.2 - 1.5, val / 2, -3);
      qGroup.add(cube);
    }
    scene.add(qGroup);
    addLabel(new THREE.Vector3(0, 1, -3), 'Q vector (128 dims)', 0xff4444);

    // K vectors for each position
    const kGroup = new THREE.Group();
    for (let pos = 0; pos < seqLen; pos++) {
      for (let i = 0; i < 16; i++) {
        const val = Math.sin((i + pos) * 0.5) * 0.5;
        const geo = new THREE.BoxGeometry(0.08, Math.abs(val * 0.5), 0.08);
        const mat = new THREE.MeshPhongMaterial({ color: 0x44ff44 });
        const cube = new THREE.Mesh(geo, mat);
        cube.position.set(i * 0.15 - 1.2, val * 0.25, pos * 0.5 - 1.75);
        kGroup.add(cube);
      }
    }
    scene.add(kGroup);
    addLabel(new THREE.Vector3(0, 0.5, 0), 'K vectors (8 positions)', 0x44ff44);

    // Dot product scores
    const scoresGroup = new THREE.Group();
    for (let pos = 0; pos < seqLen; pos++) {
      const score = Math.exp(-Math.abs(pos - 3) * 0.5); // Peak at position 3
      const geo = new THREE.BoxGeometry(0.3, score * 2, 0.3);
      const mat = new THREE.MeshPhongMaterial({
        color: 0xffaa44,
        emissive: 0xffaa44,
        emissiveIntensity: score * 0.5
      });
      const cube = new THREE.Mesh(geo, mat);
      cube.position.set(pos * 0.8 - 2.8, score, 3);
      scoresGroup.add(cube);
    }
    scene.add(scoresGroup);
    addLabel(new THREE.Vector3(0, 3, 3), 'Attention Scores (Q·K)', 0xffaa44);

    // V vectors
    const vGroup = new THREE.Group();
    for (let pos = 0; pos < seqLen; pos++) {
      for (let i = 0; i < 16; i++) {
        const val = Math.cos((i + pos) * 0.3) * 0.5;
        const geo = new THREE.BoxGeometry(0.08, Math.abs(val * 0.5), 0.08);
        const mat = new THREE.MeshPhongMaterial({ color: 0x4444ff });
        const cube = new THREE.Mesh(geo, mat);
        cube.position.set(i * 0.15 - 1.2, val * 0.25, pos * 0.5 + 4);
        vGroup.add(cube);
      }
    }
    scene.add(vGroup);
    addLabel(new THREE.Vector3(0, 0.5, 6), 'V vectors (8 positions)', 0x4444ff);

    // Output vector (weighted sum of V)
    const outGroup = new THREE.Group();
    for (let i = 0; i < 16; i++) {
      const val = Math.cos(i * 0.3) * 0.8; // Weighted combination
      const geo = new THREE.BoxGeometry(0.15, Math.abs(val), 0.15);
      const mat = new THREE.MeshPhongMaterial({
        color: 0x44ffff,
        emissive: 0x44ffff,
        emissiveIntensity: 0.3
      });
      const cube = new THREE.Mesh(geo, mat);
      cube.position.set(i * 0.2 + 2.5, val / 2, 0);
      outGroup.add(cube);
    }
    scene.add(outGroup);
    addLabel(new THREE.Vector3(5, 1, 0), 'Output (128 dims)', 0x44ffff);
  }

  function addArrow(from, to, color) {
    const dir = new THREE.Vector3().subVectors(to, from).normalize();
    const length = from.distanceTo(to);
    const arrowHelper = new THREE.ArrowHelper(dir, from, length, color, 0.3, 0.2);
    scene.add(arrowHelper);
  }

  function addLabel(position, text, color) {
    // Create sprite with text (simplified - could use texture for better quality)
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d');
    canvas.width = 256;
    canvas.height = 64;

    ctx.fillStyle = 'rgba(0, 0, 0, 0)';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    ctx.font = 'Bold 24px Arial';
    ctx.fillStyle = `#${color.toString(16).padStart(6, '0')}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, canvas.width / 2, canvas.height / 2);

    const texture = new THREE.CanvasTexture(canvas);
    const spriteMat = new THREE.SpriteMaterial({ map: texture, transparent: true });
    const sprite = new THREE.Sprite(spriteMat);
    sprite.position.copy(position);
    sprite.scale.set(2, 0.5, 1);
    scene.add(sprite);
  }

  function animate() {
    animationId = requestAnimationFrame(animate);

    if (isAnimating) {
      time += 0.01;

      // Update animations based on concept
      if (activeConcept === 'kv-cache') {
        // Re-render to show growth
        if (Math.floor(time * 2) % 32 !== Math.floor((time - 0.01) * 2) % 32) {
          renderConcept('kv-cache');
        }
      }
    }

    controls.update();
    renderer.render(scene, camera);
  }

  function onWindowResize() {
    camera.aspect = canvas.clientWidth / canvas.clientHeight;
    camera.updateProjectionMatrix();
    renderer.setSize(canvas.clientWidth, canvas.clientHeight);
  }

  function handleConceptChange(conceptId) {
    activeConcept = conceptId;
    renderConcept(conceptId);
  }

  function resetCamera() {
    renderConcept(activeConcept);
  }
</script>

<div class="visuals-container">
  <div class="controls-panel">
    <div class="section">
      <h3>Concepts</h3>
      <div class="concept-list">
        {#each concepts as concept}
          <button
            class="concept-btn"
            class:active={activeConcept === concept.id}
            on:click={() => handleConceptChange(concept.id)}
          >
            <span class="icon">{concept.icon}</span>
            <span class="name">{concept.name}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="section">
      <h3>View Controls</h3>
      <div class="controls">
        <button class="control-btn" on:click={resetCamera}>
          Reset Camera
        </button>
        <label class="toggle">
          <input type="checkbox" bind:checked={isAnimating} />
          <span>Animate</span>
        </label>
      </div>
    </div>

    <div class="section info">
      <h3>Architecture Info</h3>
      <div class="info-grid">
        <div class="info-item">
          <span class="label">Model</span>
          <span class="value">Llama 3.3 70B</span>
        </div>
        <div class="info-item">
          <span class="label">Layers</span>
          <span class="value">{ARCH.numLayers}</span>
        </div>
        <div class="info-item">
          <span class="label">Q Heads</span>
          <span class="value">{ARCH.numQHeads}</span>
        </div>
        <div class="info-item">
          <span class="label">KV Heads</span>
          <span class="value">{ARCH.numKVHeads}</span>
        </div>
        <div class="info-item">
          <span class="label">Head Dim</span>
          <span class="value">{ARCH.headDim}</span>
        </div>
        <div class="info-item">
          <span class="label">Hidden Size</span>
          <span class="value">{ARCH.embeddingDim.toLocaleString()}</span>
        </div>
      </div>
    </div>

    <div class="section help">
      <h3>Controls</h3>
      <ul>
        <li><strong>Left Click + Drag:</strong> Rotate view</li>
        <li><strong>Right Click + Drag:</strong> Pan view</li>
        <li><strong>Scroll:</strong> Zoom in/out</li>
        <li><strong>Select Concept:</strong> View different visualizations</li>
      </ul>
    </div>
  </div>

  <div class="canvas-container">
    <canvas bind:this={canvas}></canvas>

    <div class="concept-description">
      {#if activeConcept === 'token-flow'}
        <h4>Token → Vector Flow</h4>
        <p>A word like "Hello" is converted to a token ID (31373), which indexes into the embedding matrix (128,256 vocab × 8,192 dims) to retrieve a dense vector representation.</p>
      {:else if activeConcept === 'attention'}
        <h4>Attention Mechanism</h4>
        <p>Query (Q), Key (K), and Value (V) matrices are multiplied: Q·K^T produces attention scores, softmax normalizes them to weights, and weights·V produces the output.</p>
      {:else if activeConcept === 'gqa'}
        <h4>Grouped Query Attention</h4>
        <p>64 Query heads share 8 Key-Value heads (8:1 ratio). Each KV head serves 8 Q heads, reducing memory by 8× while maintaining performance.</p>
      {:else if activeConcept === 'layers'}
        <h4>80-Layer Structure</h4>
        <p>Layers are organized into neurotransmitter zones: Glutamate (0-10) for activation, GABA (10-20) for inhibition, ACh (20-50) for learning, NE (50-70) for amplification, and Dopamine (70-80) for output.</p>
      {:else if activeConcept === 'kv-cache'}
        <h4>KV Cache Growth</h4>
        <p>As tokens are processed, K and V vectors accumulate in memory. Shape: [80 layers × sequence length × 8 heads × 128 dims]. Watch memory grow with each token.</p>
      {:else if activeConcept === 'single-head'}
        <h4>Single Attention Head Detail</h4>
        <p>One head computes Q·K dot products for all positions, producing attention scores. High scores indicate relevance. These weights sum V vectors to produce output.</p>
      {/if}
    </div>
  </div>
</div>

<style>
  .visuals-container {
    display: flex;
    height: 100vh;
    background: #08080c;
    overflow: hidden;
  }

  .controls-panel {
    width: 320px;
    background: #0d0d12;
    border-right: 1px solid #1a1a24;
    padding: 20px;
    overflow-y: auto;
  }

  .section {
    margin-bottom: 24px;
    padding-bottom: 24px;
    border-bottom: 1px solid #1a1a24;
  }

  .section:last-child {
    border-bottom: none;
  }

  .section h3 {
    margin: 0 0 12px 0;
    font-size: 12px;
    text-transform: uppercase;
    color: #888;
    letter-spacing: 0.5px;
  }

  .concept-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .concept-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #ccc;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left;
  }

  .concept-btn:hover {
    background: #252530;
    border-color: #4a9999;
  }

  .concept-btn.active {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9999;
    color: #4a9;
  }

  .concept-btn .icon {
    font-size: 18px;
  }

  .concept-btn .name {
    font-size: 13px;
    flex: 1;
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .control-btn {
    padding: 8px 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #ccc;
    cursor: pointer;
    font-size: 12px;
    transition: all 0.2s;
  }

  .control-btn:hover {
    background: #252530;
    border-color: #4a9999;
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    cursor: pointer;
  }

  .toggle input[type="checkbox"] {
    width: 16px;
    height: 16px;
    cursor: pointer;
  }

  .info-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .info-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    background: #1a1a24;
    border-radius: 4px;
  }

  .info-item .label {
    font-size: 10px;
    color: #888;
    text-transform: uppercase;
  }

  .info-item .value {
    font-size: 13px;
    color: #4a9;
    font-weight: bold;
    font-family: monospace;
  }

  .help ul {
    margin: 0;
    padding: 0 0 0 16px;
    font-size: 12px;
    color: #888;
    line-height: 1.6;
  }

  .help li {
    margin-bottom: 6px;
  }

  .help strong {
    color: #ccc;
  }

  .canvas-container {
    flex: 1;
    position: relative;
    overflow: hidden;
  }

  canvas {
    width: 100%;
    height: 100%;
    display: block;
  }

  .concept-description {
    position: absolute;
    bottom: 20px;
    left: 20px;
    right: 20px;
    padding: 16px 20px;
    background: rgba(13, 13, 18, 0.95);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    backdrop-filter: blur(10px);
  }

  .concept-description h4 {
    margin: 0 0 8px 0;
    font-size: 14px;
    color: #4a9;
  }

  .concept-description p {
    margin: 0;
    font-size: 12px;
    color: #aaa;
    line-height: 1.5;
  }
</style>
