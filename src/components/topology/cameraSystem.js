/**
 * cameraSystem.js — Guided flythrough, presets, smooth transitions, FOV interpolation.
 *
 * Default: 7-waypoint flythrough telling the architecture story.
 * User interaction breaks flythrough -> free orbit. Resumes after 8s idle.
 */

import * as THREE from 'three';

// ── Presets ──────────────────────────────────────────────────────────
// Each preset includes camera position, look target, and FOV.
const CENTER_X = 11;
const CENTER_Y = 6;
const FUNNEL_X = 5;
const FUNNEL_Z = -8;

export const CAMERA_PRESETS = {
  overview:    { pos: [35, 24, 35],       target: [CENTER_X, CENTER_Y, 0], fov: 48 },
  signalPath:  { pos: [-8, 6, 14],        target: [6, 4, 0],              fov: 52 },
  topDown:     { pos: [CENTER_X, 45, 2],  target: [CENTER_X, 0, 0],       fov: 42 },
  funnel:      { pos: [FUNNEL_X + 10, 8, FUNNEL_Z + 12], target: [FUNNEL_X, 6, FUNNEL_Z], fov: 50 },
  pipeline:    { pos: [12, 7, 0],         target: [FUNNEL_X, 5.5, FUNNEL_Z], fov: 48 },
  flow:        { pos: [-8, 10, 18],       target: [14, 5, 0],             fov: 50 },
  // Zone presets — generated dynamically
};

// ── Flythrough Waypoints ─────────────────────────────────────────────
// 7-waypoint tour: tells the architecture story from bottom to top.
const FLYTHROUGH_WAYPOINTS = [
  { pos: [-14, 4, 18],     target: [-12, 0, -2],       fov: 50, hold: 3.5, label: 'Inference Servers' },
  { pos: [2, 8, 16],       target: [0, 4, 0],          fov: 48, hold: 3.0, label: 'Rust Core' },
  { pos: [10, 8, 14],      target: [11, 4, 0],         fov: 50, hold: 2.5, label: 'Signal Processing' },
  { pos: [30, 12, 14],     target: [34, 8, 0],         fov: 48, hold: 2.5, label: 'State & DB' },
  { pos: [12, 18, 20],     target: [CENTER_X, 12, 0],  fov: 52, hold: 3.0, label: 'Svelte UI' },
  { pos: [FUNNEL_X + 12, 10, FUNNEL_Z + 14], target: [FUNNEL_X, 5, FUNNEL_Z], fov: 46, hold: 3.5, label: 'Compression Funnel' },
  { pos: [35, 24, 35],     target: [CENTER_X, CENTER_Y, 0], fov: 48, hold: 4.0, label: 'Full Overview' },
];

/**
 * Camera system managing flythrough, presets, and smooth transitions.
 */
export class CameraSystem {
  constructor(camera, controls) {
    this.camera = camera;
    this.controls = controls;

    // Flythrough state
    this.flythroughActive = false;
    this.waypointIndex = 0;
    this.holdTimer = 0;
    this.transitioning = false;
    this.transitionProgress = 0;
    this.transitionFrom = null;
    this.transitionTo = null;
    this.transitionDuration = 2.0;  // seconds

    // Idle detection
    this.idleTimer = 0;
    this.idleThreshold = 8.0;  // seconds before flythrough resumes
    this.userInteracting = false;

    // FOV interpolation
    this.baseFov = 48;
    this.targetFov = 48;
    this.currentFov = 48;

    // Animation callback ID
    this._animId = null;
  }

  /** Start the guided flythrough */
  startFlythrough() {
    this.flythroughActive = true;
    this.waypointIndex = 0;
    this.holdTimer = 0;
    this.transitioning = false;
    this._goToWaypoint(0);
  }

  /** User interaction breaks flythrough */
  onUserInteraction() {
    if (this.flythroughActive) {
      this.flythroughActive = false;
      this.transitioning = false;
    }
    this.userInteracting = true;
    this.idleTimer = 0;
  }

  /** User stopped interacting */
  onUserIdle() {
    this.userInteracting = false;
  }

  /**
   * Smoothly fly to a preset.
   * @param {string} presetName
   */
  goToPreset(presetName) {
    const preset = CAMERA_PRESETS[presetName];
    if (!preset) return;

    this.flythroughActive = false;
    this._startTransition(
      new THREE.Vector3(...preset.pos),
      new THREE.Vector3(...preset.target),
      preset.fov,
      1.5
    );
  }

  /**
   * Smoothly fly to focus on a specific position.
   * @param {THREE.Vector3} position — world position to focus
   * @param {number} [distance=12] — camera distance from target
   */
  focusPosition(position, distance = 12) {
    this.flythroughActive = false;
    const offset = new THREE.Vector3(distance * 0.6, distance * 0.4, distance * 0.7);
    this._startTransition(
      position.clone().add(offset),
      position.clone(),
      48,
      1.2
    );
  }

  /**
   * Update per frame. Call from animation loop.
   * @param {number} dt — delta time in seconds
   */
  update(dt) {
    // FOV interpolation
    if (Math.abs(this.currentFov - this.targetFov) > 0.1) {
      this.currentFov += (this.targetFov - this.currentFov) * Math.min(dt * 3, 1);
      this.camera.fov = this.currentFov;
      this.camera.updateProjectionMatrix();
    }

    // Transition animation
    if (this.transitioning) {
      this.transitionProgress += dt / this.transitionDuration;
      if (this.transitionProgress >= 1) {
        this.transitionProgress = 1;
        this.transitioning = false;
      }
      const ease = this._easeInOutCubic(this.transitionProgress);
      this.camera.position.lerpVectors(this.transitionFrom.pos, this.transitionTo.pos, ease);
      this.controls.target.lerpVectors(this.transitionFrom.target, this.transitionTo.target, ease);
      this.controls.update();
      return;
    }

    // Flythrough logic
    if (this.flythroughActive) {
      const wp = FLYTHROUGH_WAYPOINTS[this.waypointIndex];
      this.holdTimer += dt;
      if (this.holdTimer >= wp.hold) {
        // Move to next waypoint
        this.waypointIndex = (this.waypointIndex + 1) % FLYTHROUGH_WAYPOINTS.length;
        this._goToWaypoint(this.waypointIndex);
      }
      return;
    }

    // Idle detection — resume flythrough after inactivity
    if (!this.userInteracting) {
      this.idleTimer += dt;
      if (this.idleTimer >= this.idleThreshold) {
        this.startFlythrough();
        this.idleTimer = 0;
      }
    }
  }

  /** @private */
  _goToWaypoint(index) {
    const wp = FLYTHROUGH_WAYPOINTS[index];
    this.holdTimer = 0;
    this._startTransition(
      new THREE.Vector3(...wp.pos),
      new THREE.Vector3(...wp.target),
      wp.fov,
      2.0
    );
  }

  /** @private */
  _startTransition(pos, target, fov, duration) {
    this.transitionFrom = {
      pos: this.camera.position.clone(),
      target: this.controls.target.clone(),
    };
    this.transitionTo = { pos, target };
    this.transitionDuration = duration;
    this.transitionProgress = 0;
    this.transitioning = true;
    this.targetFov = fov;
  }

  /** @private Cubic ease in-out */
  _easeInOutCubic(t) {
    return t < 0.5
      ? 4 * t * t * t
      : 1 - Math.pow(-2 * t + 2, 3) / 2;
  }
}
