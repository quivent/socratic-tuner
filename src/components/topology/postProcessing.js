/**
 * postProcessing.js — EffectComposer + UnrealBloomPass.
 *
 * Selective bloom: only signal edges (emissive 0.9), particles (additive blend),
 * and funnel rings (emissive 0.95) bloom. Nodes, data/control edges, and layer
 * plates do NOT bloom — their emissive is below threshold.
 *
 * This is not decoration — bloom shows where 28.6M values flow.
 */

import * as THREE from 'three';
import { EffectComposer } from 'three/examples/jsm/postprocessing/EffectComposer.js';
import { RenderPass } from 'three/examples/jsm/postprocessing/RenderPass.js';
import { UnrealBloomPass } from 'three/examples/jsm/postprocessing/UnrealBloomPass.js';
import { OutputPass } from 'three/examples/jsm/postprocessing/OutputPass.js';

/**
 * Create and configure the post-processing pipeline.
 * @param {THREE.WebGLRenderer} renderer
 * @param {THREE.Scene} scene
 * @param {THREE.Camera} camera
 * @returns {{ composer: EffectComposer, bloomPass: UnrealBloomPass }}
 */
export function createPostProcessing(renderer, scene, camera) {
  const size = renderer.getSize(new THREE.Vector2());
  const composer = new EffectComposer(renderer);

  // Pass 1: Render scene
  const renderPass = new RenderPass(scene, camera);
  composer.addPass(renderPass);

  // Pass 2: Bloom — threshold-based selective bloom
  const bloomPass = new UnrealBloomPass(
    new THREE.Vector2(size.x, size.y),
    0.4,   // strength — subtle, not overwhelming
    0.3,   // radius — tight glow around bright sources
    0.85   // threshold — only emissive > 0.85 blooms
  );
  composer.addPass(bloomPass);

  // Pass 3: Output (tone mapping / color space)
  const outputPass = new OutputPass();
  composer.addPass(outputPass);

  return { composer, bloomPass };
}

/**
 * Resize the composer to match canvas dimensions.
 * @param {EffectComposer} composer
 * @param {number} width
 * @param {number} height
 */
export function resizePostProcessing(composer, width, height) {
  composer.setSize(width, height);
}
