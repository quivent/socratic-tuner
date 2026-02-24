/**
 * Educational Module: Comprehensive Transformer Architecture & Training Guide
 *
 * Visual diagrams and explanations covering:
 * - Core Architecture (Layers, Attention, KV Cache, Parameters)
 * - Tokenization & Embeddings
 * - Position Encoding (RoPE)
 * - Attention Variants (MHA, GQA, MQA, Flash Attention)
 * - Normalization (RMSNorm, LayerNorm)
 * - Activation Functions
 * - Quantization
 * - Speculative Decoding
 * - Sampling Methods
 * - Training Mechanics (LoRA, Gradients, Loss)
 * - MLX / Apple Silicon Optimization
 * - Neurotransmitter Mapping (Research Hypothesis)
 */

// ===========================================================================
// PART 1: CORE DIAGRAMS
// ===========================================================================

export const DIAGRAMS = {

  transformer_overview: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 520 520" font-family="Menlo, Monaco, monospace">
  <defs>
    <linearGradient id="topFace" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#1e293b" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#0f172a" stop-opacity="0.9"/>
    </linearGradient>
    <linearGradient id="frontFace" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#0f172a" stop-opacity="0.85"/>
      <stop offset="100%" stop-color="#020617" stop-opacity="0.95"/>
    </linearGradient>
    <linearGradient id="rightFace" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#0a0f1a" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#050810" stop-opacity="0.95"/>
    </linearGradient>
    <linearGradient id="zoneSyntax" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#22d3ee" stop-opacity="0.12"/>
      <stop offset="100%" stop-color="#22d3ee" stop-opacity="0.03"/>
    </linearGradient>
    <linearGradient id="zoneSemantics" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#4A9999" stop-opacity="0.15"/>
      <stop offset="100%" stop-color="#4A9999" stop-opacity="0.04"/>
    </linearGradient>
    <linearGradient id="zoneTask" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#a78bfa" stop-opacity="0.12"/>
      <stop offset="100%" stop-color="#a78bfa" stop-opacity="0.03"/>
    </linearGradient>
    <linearGradient id="flowGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#4A9999" stop-opacity="0.9"/>
      <stop offset="50%" stop-color="#4A9999" stop-opacity="0.5"/>
      <stop offset="100%" stop-color="#4A9999" stop-opacity="0.9"/>
    </linearGradient>
    <filter id="glow" x="-20%" y="-20%" width="140%" height="140%">
      <feGaussianBlur stdDeviation="2" result="blur"/>
      <feComposite in="SourceGraphic" in2="blur" operator="over"/>
    </filter>
    <filter id="shadow3d" x="-5%" y="-5%" width="115%" height="115%">
      <feDropShadow dx="2" dy="3" stdDeviation="3" flood-color="#000" flood-opacity="0.5"/>
    </filter>
    <marker id="arrowDown" markerWidth="8" markerHeight="6" refX="4" refY="3" orient="auto">
      <path d="M0,0 L4,6 L8,0" fill="#4A9999" fill-opacity="0.8"/>
    </marker>
  </defs>
  <g filter="url(#glow)">
    <text x="260" y="22" text-anchor="middle" fill="#E2E8F0" font-size="10" font-weight="bold" letter-spacing="2">INPUT TOKENS</text>
    <text x="260" y="34" text-anchor="middle" fill="#64748B" font-size="7">128,256 context window</text>
  </g>
  <line x1="260" y1="38" x2="260" y2="50" stroke="#4A9999" stroke-width="1.5" stroke-opacity="0.7" marker-end="url(#arrowDown)"/>
  <g filter="url(#shadow3d)">
    <path d="M130,55 L390,55 L390,80 L130,80 Z" fill="url(#frontFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <path d="M130,55 L145,46 L405,46 L390,55 Z" fill="url(#topFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <path d="M390,55 L405,46 L405,71 L390,80 Z" fill="url(#rightFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <text x="260" y="70" text-anchor="middle" fill="#E2E8F0" font-size="9" font-weight="bold">EMBED</text>
    <text x="260" y="64" text-anchor="middle" fill="#4A9999" font-size="6">tokens → 8192-dim</text>
  </g>
  <line x1="260" y1="82" x2="260" y2="92" stroke="#4A9999" stroke-width="1.5" stroke-opacity="0.7" marker-end="url(#arrowDown)"/>
  <path d="M150,96 L370,96 L370,163 L150,163 Z" fill="url(#zoneSyntax)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <path d="M150,96 L162,88 L382,88 L370,96 Z" fill="url(#topFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <path d="M370,96 L382,88 L382,155 L370,163 Z" fill="url(#rightFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <g stroke="rgba(255,255,255,0.04)" stroke-width="0.3">
    <line x1="150" y1="100.2" x2="370" y2="100.2"/><line x1="150" y1="104.4" x2="370" y2="104.4"/>
    <line x1="150" y1="108.6" x2="370" y2="108.6"/><line x1="150" y1="112.8" x2="370" y2="112.8"/>
    <line x1="150" y1="117" x2="370" y2="117"/><line x1="150" y1="121.2" x2="370" y2="121.2"/>
    <line x1="150" y1="125.4" x2="370" y2="125.4"/><line x1="150" y1="129.6" x2="370" y2="129.6"/>
    <line x1="150" y1="133.8" x2="370" y2="133.8"/><line x1="150" y1="138" x2="370" y2="138"/>
    <line x1="150" y1="142.2" x2="370" y2="142.2"/><line x1="150" y1="146.4" x2="370" y2="146.4"/>
    <line x1="150" y1="150.6" x2="370" y2="150.6"/><line x1="150" y1="154.8" x2="370" y2="154.8"/>
    <line x1="150" y1="159" x2="370" y2="159"/>
  </g>
  <text x="140" y="132" text-anchor="end" fill="#22d3ee" font-size="7" font-weight="bold" opacity="0.8">EARLY</text>
  <text x="140" y="140" text-anchor="end" fill="#22d3ee" font-size="5.5" opacity="0.5">L0–L15</text>
  <text x="140" y="148" text-anchor="end" fill="#64748B" font-size="5.5">syntax</text>
  <text x="140" y="155" text-anchor="end" fill="#64748B" font-size="5.5">grammar</text>
  <g opacity="0.7">
    <rect x="168" y="106" width="80" height="10" rx="1" fill="none" stroke="#22d3ee" stroke-width="0.4" stroke-opacity="0.4"/>
    <text x="208" y="113" text-anchor="middle" fill="#94A3B8" font-size="4.5">RMSNorm→MHA→Res</text>
    <rect x="168" y="118" width="80" height="10" rx="1" fill="none" stroke="#22d3ee" stroke-width="0.4" stroke-opacity="0.4"/>
    <text x="208" y="125" text-anchor="middle" fill="#94A3B8" font-size="4.5">RMSNorm→FFN→Res</text>
  </g>
  <path d="M150,163 L370,163 L370,363 L150,363 Z" fill="url(#zoneSemantics)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <path d="M370,163 L382,155 L382,355 L370,363 Z" fill="url(#rightFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <g stroke="rgba(255,255,255,0.035)" stroke-width="0.3">
    <line x1="150" y1="169.25" x2="370" y2="169.25"/><line x1="150" y1="175.5" x2="370" y2="175.5"/>
    <line x1="150" y1="181.75" x2="370" y2="181.75"/><line x1="150" y1="188" x2="370" y2="188"/>
    <line x1="150" y1="194.25" x2="370" y2="194.25"/><line x1="150" y1="200.5" x2="370" y2="200.5"/>
    <line x1="150" y1="206.75" x2="370" y2="206.75"/><line x1="150" y1="213" x2="370" y2="213"/>
    <line x1="150" y1="219.25" x2="370" y2="219.25"/><line x1="150" y1="225.5" x2="370" y2="225.5"/>
    <line x1="150" y1="231.75" x2="370" y2="231.75"/><line x1="150" y1="238" x2="370" y2="238"/>
    <line x1="150" y1="244.25" x2="370" y2="244.25"/><line x1="150" y1="250.5" x2="370" y2="250.5"/>
    <line x1="150" y1="256.75" x2="370" y2="256.75"/><line x1="150" y1="263" x2="370" y2="263"/>
    <line x1="150" y1="269.25" x2="370" y2="269.25"/><line x1="150" y1="275.5" x2="370" y2="275.5"/>
    <line x1="150" y1="281.75" x2="370" y2="281.75"/><line x1="150" y1="288" x2="370" y2="288"/>
    <line x1="150" y1="294.25" x2="370" y2="294.25"/><line x1="150" y1="300.5" x2="370" y2="300.5"/>
    <line x1="150" y1="306.75" x2="370" y2="306.75"/><line x1="150" y1="313" x2="370" y2="313"/>
    <line x1="150" y1="319.25" x2="370" y2="319.25"/><line x1="150" y1="325.5" x2="370" y2="325.5"/>
    <line x1="150" y1="331.75" x2="370" y2="331.75"/><line x1="150" y1="338" x2="370" y2="338"/>
    <line x1="150" y1="344.25" x2="370" y2="344.25"/><line x1="150" y1="350.5" x2="370" y2="350.5"/>
    <line x1="150" y1="356.75" x2="370" y2="356.75"/>
  </g>
  <text x="140" y="255" text-anchor="end" fill="#4A9999" font-size="7" font-weight="bold" opacity="0.8">MIDDLE</text>
  <text x="140" y="263" text-anchor="end" fill="#4A9999" font-size="5.5" opacity="0.5">L16–L47</text>
  <text x="140" y="271" text-anchor="end" fill="#64748B" font-size="5.5">semantics</text>
  <text x="140" y="278" text-anchor="end" fill="#64748B" font-size="5.5">meaning</text>
  <g>
    <rect x="165" y="210" width="190" height="72" rx="2" fill="rgba(74,153,153,0.04)" stroke="#4A9999" stroke-width="0.5" stroke-opacity="0.3"/>
    <text x="260" y="220" text-anchor="middle" fill="#4A9999" font-size="5.5" font-weight="bold" opacity="0.7">TRANSFORMER BLOCK (×80)</text>
    <rect x="175" y="225" width="170" height="12" rx="1" fill="rgba(74,153,153,0.06)" stroke="#4A9999" stroke-width="0.3" stroke-opacity="0.4"/>
    <text x="182" y="233" fill="#94A3B8" font-size="5">RMSNorm</text>
    <text x="216" y="233" fill="#64748B" font-size="5">→</text>
    <text x="226" y="233" fill="#E2E8F0" font-size="5" font-weight="bold">Multi-Head Attn</text>
    <text x="290" y="233" fill="#64748B" font-size="5">→</text>
    <text x="300" y="233" fill="#94A3B8" font-size="5">+ Residual</text>
    <path d="M175,231 L170,231 L170,238 L175,238" fill="none" stroke="#4A9999" stroke-width="0.3" stroke-opacity="0.3" stroke-dasharray="1,1"/>
    <text x="260" y="245" text-anchor="middle" fill="#64748B" font-size="4.5">64 heads × 128 dim | GQA 8 KV heads | RoPE</text>
    <rect x="175" y="250" width="170" height="12" rx="1" fill="rgba(74,153,153,0.06)" stroke="#4A9999" stroke-width="0.3" stroke-opacity="0.4"/>
    <text x="182" y="258" fill="#94A3B8" font-size="5">RMSNorm</text>
    <text x="216" y="258" fill="#64748B" font-size="5">→</text>
    <text x="226" y="258" fill="#E2E8F0" font-size="5" font-weight="bold">Feed-Forward</text>
    <text x="278" y="258" fill="#64748B" font-size="5">→</text>
    <text x="288" y="258" fill="#94A3B8" font-size="5">+ Residual</text>
    <text x="260" y="270" text-anchor="middle" fill="#64748B" font-size="4.5">SwiGLU | 8192→28672→8192 | 3 weight matrices</text>
    <path d="M175,256 L170,256 L170,263 L175,263" fill="none" stroke="#4A9999" stroke-width="0.3" stroke-opacity="0.3" stroke-dasharray="1,1"/>
  </g>
  <path d="M150,363 L370,363 L370,430 L150,430 Z" fill="url(#zoneTask)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <path d="M370,363 L382,355 L382,422 L370,430 Z" fill="url(#rightFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <path d="M150,430 L162,422 L382,422 L370,430 Z" fill="rgba(5,8,16,0.6)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
  <g stroke="rgba(255,255,255,0.035)" stroke-width="0.3">
    <line x1="150" y1="367.2" x2="370" y2="367.2"/><line x1="150" y1="371.4" x2="370" y2="371.4"/>
    <line x1="150" y1="375.6" x2="370" y2="375.6"/><line x1="150" y1="379.8" x2="370" y2="379.8"/>
    <line x1="150" y1="384" x2="370" y2="384"/><line x1="150" y1="388.2" x2="370" y2="388.2"/>
    <line x1="150" y1="392.4" x2="370" y2="392.4"/><line x1="150" y1="396.6" x2="370" y2="396.6"/>
    <line x1="150" y1="400.8" x2="370" y2="400.8"/><line x1="150" y1="405" x2="370" y2="405"/>
    <line x1="150" y1="409.2" x2="370" y2="409.2"/><line x1="150" y1="413.4" x2="370" y2="413.4"/>
    <line x1="150" y1="417.6" x2="370" y2="417.6"/><line x1="150" y1="421.8" x2="370" y2="421.8"/>
    <line x1="150" y1="426" x2="370" y2="426"/>
  </g>
  <text x="140" y="393" text-anchor="end" fill="#a78bfa" font-size="7" font-weight="bold" opacity="0.8">LATE</text>
  <text x="140" y="401" text-anchor="end" fill="#a78bfa" font-size="5.5" opacity="0.5">L48–L79</text>
  <text x="140" y="409" text-anchor="end" fill="#64748B" font-size="5.5">task-specific</text>
  <text x="140" y="416" text-anchor="end" fill="#64748B" font-size="5.5">output</text>
  <line x1="260" y1="96" x2="260" y2="430" stroke="url(#flowGrad)" stroke-width="1" stroke-dasharray="3,2" opacity="0.4"/>
  <g opacity="0.6">
    <line x1="260" y1="158" x2="260" y2="168" stroke="#4A9999" stroke-width="1.2" marker-end="url(#arrowDown)"/>
    <line x1="260" y1="358" x2="260" y2="368" stroke="#4A9999" stroke-width="1.2" marker-end="url(#arrowDown)"/>
  </g>
  <g fill="#64748B" font-size="5">
    <text x="392" y="108" fill="#94A3B8" font-size="5.5">80 layers</text>
    <text x="392" y="116">8192 hidden dim</text>
    <text x="392" y="124">64 attn heads</text>
    <text x="392" y="132">8 KV heads (GQA)</text>
    <text x="392" y="146" fill="#94A3B8" font-size="5.5">~70B params</text>
    <text x="392" y="154">BF16: ~140 GB</text>
    <text x="392" y="162">Q4: ~40 GB</text>
  </g>
  <line x1="150" y1="163" x2="370" y2="163" stroke="rgba(255,255,255,0.12)" stroke-width="0.5"/>
  <line x1="150" y1="363" x2="370" y2="363" stroke="rgba(255,255,255,0.12)" stroke-width="0.5"/>
  <text x="386" y="163" fill="#64748B" font-size="4.5" opacity="0.6">20%</text>
  <text x="386" y="363" fill="#64748B" font-size="4.5" opacity="0.6">60%</text>
  <text x="386" y="430" fill="#64748B" font-size="4.5" opacity="0.6">100%</text>
  <line x1="260" y1="432" x2="260" y2="448" stroke="#4A9999" stroke-width="1.5" stroke-opacity="0.7" marker-end="url(#arrowDown)"/>
  <g filter="url(#shadow3d)">
    <path d="M130,455 L390,455 L390,480 L130,480 Z" fill="url(#frontFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <path d="M130,455 L145,447 L405,447 L390,455 Z" fill="url(#topFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <path d="M390,455 L405,447 L405,472 L390,480 Z" fill="url(#rightFace)" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"/>
    <text x="260" y="470" text-anchor="middle" fill="#E2E8F0" font-size="9" font-weight="bold">OUTPUT</text>
    <text x="260" y="464" text-anchor="middle" fill="#4A9999" font-size="6">8192-dim → logits → softmax</text>
  </g>
  <line x1="260" y1="482" x2="260" y2="496" stroke="#4A9999" stroke-width="1.5" stroke-opacity="0.7" marker-end="url(#arrowDown)"/>
  <g filter="url(#glow)">
    <text x="260" y="510" text-anchor="middle" fill="#E2E8F0" font-size="8" font-weight="bold" letter-spacing="1">NEXT TOKEN</text>
  </g>
  <text x="392" y="502" text-anchor="end" fill="#64748B" font-size="4.5" opacity="0.4">Transformer Architecture (70B)</text>
</svg>`,

  attention_mechanism: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 560 480">
  <defs>
    <pattern id="stipple" width="4" height="4" patternUnits="userSpaceOnUse">
      <circle cx="1" cy="1" r="0.4" fill="#8B7355" opacity="0.3"/>
      <circle cx="3" cy="3" r="0.3" fill="#8B7355" opacity="0.2"/>
    </pattern>
    <pattern id="crosshatch" width="6" height="6" patternUnits="userSpaceOnUse">
      <line x1="0" y1="0" x2="6" y2="6" stroke="#8B7355" stroke-width="0.3" opacity="0.25"/>
      <line x1="6" y1="0" x2="0" y2="6" stroke="#8B7355" stroke-width="0.2" opacity="0.15"/>
    </pattern>
    <pattern id="fineStipple" width="3" height="3" patternUnits="userSpaceOnUse">
      <circle cx="1.5" cy="1.5" r="0.25" fill="#C4956A" opacity="0.2"/>
    </pattern>
    <radialGradient id="headGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#D4A574" stop-opacity="0.15"/>
      <stop offset="100%" stop-color="#D4A574" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="vesselQ" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#D4A574" stop-opacity="0.8"/>
      <stop offset="100%" stop-color="#C4956A" stop-opacity="0.5"/>
    </linearGradient>
    <linearGradient id="vesselK" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#C4956A" stop-opacity="0.8"/>
      <stop offset="100%" stop-color="#8B7355" stop-opacity="0.5"/>
    </linearGradient>
    <linearGradient id="vesselV" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#F5E6D3" stop-opacity="0.7"/>
      <stop offset="100%" stop-color="#D4A574" stop-opacity="0.4"/>
    </linearGradient>
    <linearGradient id="mergeGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#D4A574" stop-opacity="0.4"/>
      <stop offset="100%" stop-color="#D4A574" stop-opacity="0.8"/>
    </linearGradient>
  </defs>
  <text x="280" y="18" text-anchor="middle" font-family="Georgia, serif" font-size="11" fill="#F5E6D3" opacity="0.85" letter-spacing="2">ANATOMIA DELL'ATTENZIONE</text>
  <text x="280" y="30" text-anchor="middle" font-family="Georgia, serif" font-size="7.5" fill="#C4956A" opacity="0.6" font-style="italic">Multi-Head Scaled Dot-Product Attention</text>
  <line x1="140" y1="34" x2="420" y2="34" stroke="#8B7355" stroke-width="0.4" opacity="0.4"/>
  <rect x="230" y="42" width="100" height="22" rx="3" fill="url(#crosshatch)" stroke="#D4A574" stroke-width="0.8" opacity="0.9"/>
  <rect x="230" y="42" width="100" height="22" rx="3" fill="none" stroke="#D4A574" stroke-width="0.8"/>
  <text x="280" y="55" text-anchor="middle" font-family="Georgia, serif" font-size="8" fill="#F5E6D3" opacity="0.9">Hidden State</text>
  <line x1="332" y1="53" x2="365" y2="53" stroke="#8B7355" stroke-width="0.4" opacity="0.5"/>
  <circle cx="365" cy="53" r="1" fill="#C4956A" opacity="0.5"/>
  <text x="369" y="50" font-family="Menlo, monospace" font-size="6" fill="#C4956A" opacity="0.7">d_model</text>
  <text x="369" y="57" font-family="Menlo, monospace" font-size="6" fill="#D4A574" opacity="0.8">= 8192</text>
  <line x1="280" y1="64" x2="280" y2="82" stroke="#D4A574" stroke-width="1.2" opacity="0.7"/>
  <circle cx="280" cy="84" r="2.5" fill="#8B7355" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <path d="M 280,84 C 280,92 160,92 160,108" fill="none" stroke="url(#vesselQ)" stroke-width="1.3"/>
  <path d="M 280,84 C 280,92 280,96 280,108" fill="none" stroke="url(#vesselK)" stroke-width="1.3"/>
  <path d="M 280,84 C 280,92 400,92 400,108" fill="none" stroke="url(#vesselV)" stroke-width="1.3"/>
  <rect x="122" y="108" width="76" height="26" rx="2" fill="url(#fineStipple)" stroke="#D4A574" stroke-width="0.7"/>
  <text x="160" y="119" text-anchor="middle" font-family="Georgia, serif" font-size="8.5" fill="#D4A574" font-weight="bold">Q</text>
  <text x="160" y="129" text-anchor="middle" font-family="Georgia, serif" font-size="6" fill="#F5E6D3" opacity="0.7" font-style="italic">what I seek</text>
  <rect x="242" y="108" width="76" height="26" rx="2" fill="url(#fineStipple)" stroke="#C4956A" stroke-width="0.7"/>
  <text x="280" y="119" text-anchor="middle" font-family="Georgia, serif" font-size="8.5" fill="#C4956A" font-weight="bold">K</text>
  <text x="280" y="129" text-anchor="middle" font-family="Georgia, serif" font-size="6" fill="#F5E6D3" opacity="0.7" font-style="italic">what I offer</text>
  <rect x="362" y="108" width="76" height="26" rx="2" fill="url(#fineStipple)" stroke="#F5E6D3" stroke-width="0.7" opacity="0.8"/>
  <text x="400" y="119" text-anchor="middle" font-family="Georgia, serif" font-size="8.5" fill="#F5E6D3" opacity="0.9" font-weight="bold">V</text>
  <text x="400" y="129" text-anchor="middle" font-family="Georgia, serif" font-size="6" fill="#F5E6D3" opacity="0.7" font-style="italic">my content</text>
  <line x1="120" y1="121" x2="82" y2="115" stroke="#8B7355" stroke-width="0.3" opacity="0.5"/>
  <text x="30" y="112" font-family="Menlo, monospace" font-size="5.5" fill="#8B7355" opacity="0.6">W_Q: 8192x1024</text>
  <text x="30" y="119" font-family="Menlo, monospace" font-size="5.5" fill="#8B7355" opacity="0.6">W_K: 8192x1024</text>
  <text x="30" y="126" font-family="Menlo, monospace" font-size="5.5" fill="#8B7355" opacity="0.6">W_V: 8192x1024</text>
  <text x="280" y="152" text-anchor="middle" font-family="Georgia, serif" font-size="6.5" fill="#8B7355" opacity="0.6" letter-spacing="1.5">EIGHT PARALLEL HEADS</text>
  <line x1="200" y1="155" x2="360" y2="155" stroke="#8B7355" stroke-width="0.3" opacity="0.3"/>
  <line x1="140" y1="134" x2="140" y2="150" stroke="#D4A574" stroke-width="0.6" opacity="0.5"/>
  <line x1="160" y1="134" x2="160" y2="150" stroke="#D4A574" stroke-width="0.6" opacity="0.5"/>
  <line x1="180" y1="134" x2="180" y2="150" stroke="#D4A574" stroke-width="0.6" opacity="0.5"/>
  <line x1="260" y1="134" x2="260" y2="150" stroke="#C4956A" stroke-width="0.6" opacity="0.5"/>
  <line x1="280" y1="134" x2="280" y2="150" stroke="#C4956A" stroke-width="0.6" opacity="0.5"/>
  <line x1="300" y1="134" x2="300" y2="150" stroke="#C4956A" stroke-width="0.6" opacity="0.5"/>
  <line x1="380" y1="134" x2="380" y2="150" stroke="#F5E6D3" stroke-width="0.6" opacity="0.4"/>
  <line x1="400" y1="134" x2="400" y2="150" stroke="#F5E6D3" stroke-width="0.6" opacity="0.4"/>
  <line x1="420" y1="134" x2="420" y2="150" stroke="#F5E6D3" stroke-width="0.6" opacity="0.4"/>
  <ellipse cx="68" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="68" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_0</text>
  <text x="68" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="129" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="129" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_1</text>
  <text x="129" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="190" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="190" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_2</text>
  <text x="190" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="251" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="251" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_3</text>
  <text x="251" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="312" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="312" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_4</text>
  <text x="312" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="373" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="373" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_5</text>
  <text x="373" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="434" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="434" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_6</text>
  <text x="434" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <ellipse cx="495" cy="192" rx="22" ry="18" fill="url(#headGlow)" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="495" y="189" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#F5E6D3" opacity="0.85">h_7</text>
  <text x="495" y="198" text-anchor="middle" font-family="Menlo, monospace" font-size="4.5" fill="#C4956A" opacity="0.6">128d</text>
  <line x1="518" y1="192" x2="540" y2="185" stroke="#8B7355" stroke-width="0.3" opacity="0.5"/>
  <text x="527" y="182" font-family="Menlo, monospace" font-size="5" fill="#8B7355" opacity="0.6">d_k = d_v</text>
  <text x="527" y="189" font-family="Menlo, monospace" font-size="5" fill="#8B7355" opacity="0.6">= 1024/8</text>
  <text x="527" y="196" font-family="Menlo, monospace" font-size="5" fill="#D4A574" opacity="0.7">= 128</text>
  <rect x="48" y="220" width="468" height="72" rx="4" fill="url(#crosshatch)" stroke="#D4A574" stroke-width="0.5" opacity="0.6"/>
  <text x="280" y="234" text-anchor="middle" font-family="Georgia, serif" font-size="7" fill="#8B7355" opacity="0.7" letter-spacing="1">SCALED DOT-PRODUCT ATTENTION</text>
  <text x="280" y="252" text-anchor="middle" font-family="Menlo, monospace" font-size="9" fill="#D4A574" opacity="0.9">softmax( Q x K^T / sqrt(d_k) ) x V</text>
  <line x1="156" y1="256" x2="156" y2="264" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="156" y="271" text-anchor="middle" font-family="Georgia, serif" font-size="5.5" fill="#C4956A" opacity="0.6" font-style="italic">similarity</text>
  <line x1="280" y1="256" x2="280" y2="264" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="280" y="271" text-anchor="middle" font-family="Georgia, serif" font-size="5.5" fill="#C4956A" opacity="0.6" font-style="italic">normalize</text>
  <line x1="365" y1="256" x2="365" y2="264" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="365" y="271" text-anchor="middle" font-family="Georgia, serif" font-size="5.5" fill="#C4956A" opacity="0.6" font-style="italic">scale</text>
  <line x1="435" y1="256" x2="435" y2="264" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="435" y="271" text-anchor="middle" font-family="Georgia, serif" font-size="5.5" fill="#C4956A" opacity="0.6" font-style="italic">attend</text>
  <text x="365" y="288" text-anchor="middle" font-family="Menlo, monospace" font-size="5" fill="#8B7355" opacity="0.5">1/sqrt(128) = 0.0884</text>
  <line x1="68" y1="210" x2="68" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="129" y1="210" x2="129" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="190" y1="210" x2="190" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="251" y1="210" x2="251" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="312" y1="210" x2="312" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="373" y1="210" x2="373" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="434" y1="210" x2="434" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="495" y1="210" x2="495" y2="220" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <path d="M 82,300 C 78,300 76,304 76,308 C 76,312 78,316 82,316" fill="none" stroke="#8B7355" stroke-width="0.4" opacity="0.4"/>
  <path d="M 478,300 C 482,300 484,304 484,308 C 484,312 482,316 478,316" fill="none" stroke="#8B7355" stroke-width="0.4" opacity="0.4"/>
  <text x="280" y="310" text-anchor="middle" font-family="Georgia, serif" font-size="7.5" fill="#F5E6D3" opacity="0.75" font-style="italic">"How much should each past token influence the current one?"</text>
  <line x1="68" y1="292" x2="68" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="129" y1="292" x2="129" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="190" y1="292" x2="190" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="251" y1="292" x2="251" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="312" y1="292" x2="312" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="373" y1="292" x2="373" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="434" y1="292" x2="434" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <line x1="495" y1="292" x2="495" y2="330" stroke="#D4A574" stroke-width="0.5" opacity="0.4"/>
  <circle cx="68" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="129" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="190" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="251" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="312" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="373" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="434" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <circle cx="495" cy="330" r="2" fill="#D4A574" opacity="0.5"/>
  <path d="M 68,332 C 68,352 280,348 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.35"/>
  <path d="M 129,332 C 129,350 280,348 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.4"/>
  <path d="M 190,332 C 190,350 280,350 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.45"/>
  <path d="M 251,332 C 251,350 280,355 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.5"/>
  <path d="M 312,332 C 312,350 280,355 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.5"/>
  <path d="M 373,332 C 373,350 280,350 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.45"/>
  <path d="M 434,332 C 434,350 280,348 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.4"/>
  <path d="M 495,332 C 495,352 280,348 280,368" fill="none" stroke="#D4A574" stroke-width="0.6" opacity="0.35"/>
  <circle cx="280" cy="370" r="3" fill="#8B7355" stroke="#D4A574" stroke-width="0.6" opacity="0.8"/>
  <text x="280" y="360" text-anchor="middle" font-family="Georgia, serif" font-size="6" fill="#8B7355" opacity="0.6" letter-spacing="1">CONCATENATE</text>
  <line x1="284" y1="370" x2="328" y2="370" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="332" y="367" font-family="Menlo, monospace" font-size="5" fill="#8B7355" opacity="0.6">8 x 128</text>
  <text x="332" y="374" font-family="Menlo, monospace" font-size="5" fill="#D4A574" opacity="0.7">= 1024</text>
  <line x1="280" y1="373" x2="280" y2="390" stroke="url(#mergeGrad)" stroke-width="1.2"/>
  <rect x="230" y="390" width="100" height="22" rx="2" fill="url(#fineStipple)" stroke="#D4A574" stroke-width="0.7"/>
  <text x="280" y="403" text-anchor="middle" font-family="Georgia, serif" font-size="7.5" fill="#F5E6D3" opacity="0.9">W_O Projection</text>
  <line x1="332" y1="401" x2="365" y2="401" stroke="#8B7355" stroke-width="0.3" opacity="0.4"/>
  <text x="369" y="398" font-family="Menlo, monospace" font-size="5" fill="#8B7355" opacity="0.6">W_O: 1024x8192</text>
  <text x="369" y="405" font-family="Georgia, serif" font-size="5" fill="#C4956A" opacity="0.5" font-style="italic">restore dimensionality</text>
  <line x1="280" y1="412" x2="280" y2="428" stroke="#D4A574" stroke-width="1.2" opacity="0.7"/>
  <rect x="230" y="428" width="100" height="22" rx="3" fill="url(#crosshatch)" stroke="#D4A574" stroke-width="0.8" opacity="0.9"/>
  <rect x="230" y="428" width="100" height="22" rx="3" fill="none" stroke="#D4A574" stroke-width="0.8"/>
  <text x="280" y="442" text-anchor="middle" font-family="Georgia, serif" font-size="8" fill="#F5E6D3" opacity="0.9">Output</text>
  <line x1="332" y1="439" x2="365" y2="439" stroke="#8B7355" stroke-width="0.4" opacity="0.5"/>
  <circle cx="365" cy="439" r="1" fill="#C4956A" opacity="0.5"/>
  <text x="369" y="436" font-family="Menlo, monospace" font-size="6" fill="#C4956A" opacity="0.7">d_model</text>
  <text x="369" y="443" font-family="Menlo, monospace" font-size="6" fill="#D4A574" opacity="0.8">= 8192</text>
  <text x="14" y="195" font-family="Georgia, serif" font-size="5" fill="#8B7355" opacity="0.45" font-style="italic" transform="rotate(-90, 14, 195)">As branching vessels carry vital humours</text>
  <text x="548" y="260" font-family="Georgia, serif" font-size="5" fill="#8B7355" opacity="0.45" font-style="italic" transform="rotate(90, 548, 260)">each head attends to different aspects of form</text>
  <line x1="160" y1="462" x2="400" y2="462" stroke="#8B7355" stroke-width="0.3" opacity="0.3"/>
  <text x="280" y="472" text-anchor="middle" font-family="Georgia, serif" font-size="5.5" fill="#8B7355" opacity="0.4" font-style="italic">Study of the Attention Mechanism -- after Vaswani et al., 2017</text>
  <text x="20" y="472" font-family="Menlo, monospace" font-size="4.5" fill="#8B7355" opacity="0.35">params: 4 x 8192 x 1024 = 33,554,432</text>
</svg>`,

  kv_cache: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 440">
  <style>
    .heading { font-family: -apple-system, 'SF Pro Display', 'Helvetica Neue', sans-serif; fill: #F8FAFC; font-weight: 600; }
    .label { font-family: -apple-system, 'SF Pro Display', 'Helvetica Neue', sans-serif; fill: #94A3B8; font-weight: 400; }
    .dim { font-family: -apple-system, 'SF Pro Display', 'Helvetica Neue', sans-serif; fill: #475569; font-weight: 400; }
    .mono { font-family: Menlo, monospace; fill: #94A3B8; }
    .mono-bright { font-family: Menlo, monospace; fill: #F8FAFC; }
    .accent-text { font-family: Menlo, monospace; fill: #4A9999; }
  </style>
  <text x="250" y="28" text-anchor="middle" class="heading" font-size="15" letter-spacing="0.5">KV Cache</text>
  <text x="250" y="46" text-anchor="middle" class="dim" font-size="9" letter-spacing="0.3">How transformers remember what they've already seen</text>
  <text x="32" y="78" class="label" font-size="9" letter-spacing="0.2">Token sequence</text>
  <rect x="32" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="58" y="107" text-anchor="middle" class="mono-bright" font-size="9">The</text>
  <text x="58" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="58" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="90" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="116" y="107" text-anchor="middle" class="mono-bright" font-size="9">cat</text>
  <text x="116" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="116" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="148" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="174" y="107" text-anchor="middle" class="mono-bright" font-size="9">sat</text>
  <text x="174" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="174" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="206" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="232" y="107" text-anchor="middle" class="mono-bright" font-size="9">on</text>
  <text x="232" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="232" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="264" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="290" y="107" text-anchor="middle" class="mono-bright" font-size="9">the</text>
  <text x="290" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="290" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="322" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="348" y="107" text-anchor="middle" class="mono-bright" font-size="9">mat.</text>
  <text x="348" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="348" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="380" y="88" width="52" height="50" rx="8" fill="none" stroke="#334155" stroke-width="0.5"/>
  <text x="406" y="107" text-anchor="middle" class="mono-bright" font-size="9">It</text>
  <text x="406" y="121" text-anchor="middle" class="dim" font-size="6">K[128]</text>
  <text x="406" y="131" text-anchor="middle" class="dim" font-size="6">V[128]</text>
  <rect x="440" y="86" width="56" height="54" rx="8" fill="none" stroke="#4A9999" stroke-width="0.8"/>
  <text x="468" y="93" text-anchor="middle" class="accent-text" font-size="5.5" letter-spacing="1.5" font-weight="600">NEW</text>
  <text x="468" y="109" text-anchor="middle" class="accent-text" font-size="10" font-weight="600">was</text>
  <text x="468" y="123" text-anchor="middle" class="accent-text" font-size="6" opacity="0.7">K[128]</text>
  <text x="468" y="133" text-anchor="middle" class="accent-text" font-size="6" opacity="0.7">V[128]</text>
  <line x1="32" y1="148" x2="432" y2="148" stroke="#334155" stroke-width="0.5" stroke-dasharray="2,3"/>
  <text x="232" y="163" text-anchor="middle" class="dim" font-size="7" letter-spacing="1.5">CACHED</text>
  <line x1="468" y1="140" x2="468" y2="183" stroke="#4A9999" stroke-width="0.5" opacity="0.5"/>
  <polygon points="465,183 468,189 471,183" fill="#4A9999" opacity="0.5"/>
  <rect x="32" y="182" width="436" height="52" rx="10" fill="none" stroke="#4A9999" stroke-width="0.5" opacity="0.25"/>
  <text x="250" y="204" text-anchor="middle" class="label" font-size="9">Only the new token runs through the model.</text>
  <text x="250" y="220" text-anchor="middle" class="dim" font-size="7.5">All 7 previous K/V pairs are read from cache. O(1) per step, not O(n).</text>
  <line x1="32" y1="252" x2="468" y2="252" stroke="#1E293B" stroke-width="0.5"/>
  <text x="32" y="278" class="heading" font-size="11" letter-spacing="0.3">Memory footprint</text>
  <text x="44" y="300" class="dim" font-size="7" letter-spacing="1">MODEL</text>
  <text x="172" y="300" class="dim" font-size="7" letter-spacing="1">CONTEXT</text>
  <text x="320" y="300" class="dim" font-size="7" letter-spacing="1">KV CACHE</text>
  <line x1="44" y1="306" x2="420" y2="306" stroke="#1E293B" stroke-width="0.5"/>
  <text x="44" y="324" class="mono" font-size="8.5">1B</text>
  <text x="172" y="324" class="mono" font-size="8.5">2K tokens</text>
  <text x="320" y="324" class="mono-bright" font-size="8.5">65 MB</text>
  <text x="44" y="344" class="mono" font-size="8.5">3B</text>
  <text x="172" y="344" class="mono" font-size="8.5">2K tokens</text>
  <text x="320" y="344" class="mono-bright" font-size="8.5">115 MB</text>
  <text x="44" y="364" class="mono" font-size="8.5">70B</text>
  <text x="172" y="364" class="mono" font-size="8.5">2K tokens</text>
  <text x="320" y="364" class="mono-bright" font-size="8.5">655 MB</text>
  <text x="44" y="384" class="mono" font-size="8.5">70B</text>
  <text x="172" y="384" class="mono" font-size="8.5">8K tokens</text>
  <text x="320" y="384" class="accent-text" font-size="8.5" font-weight="500">2.6 GB</text>
  <line x1="32" y1="402" x2="468" y2="402" stroke="#1E293B" stroke-width="0.5"/>
  <text x="250" y="426" text-anchor="middle" class="mono" font-size="7.5" opacity="0.6">layers  ×  heads  ×  head_dim  ×  seq_len  ×  2  ×  bytes</text>
</svg>`,

  speculative_decoding: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     SPECULATIVE DECODING                                    │
│                  "System 1 drafts, System 2 verifies"                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Large models are slow (memory-bound, not compute-bound)          │
│   SOLUTION: Use a small fast model to draft, large model to verify          │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 1: Initial Token                                               │   │
│   │                                                                      │   │
│   │  User: "Explain quantum computing"                                   │   │
│   │            │                                                         │   │
│   │            ▼                                                         │   │
│   │  ┌──────────────┐                                                    │   │
│   │  │  TARGET (70B) │ ──► "Quantum" (first token + hidden state)        │   │
│   │  └──────────────┘                                                    │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                          │                                                  │
│                          ▼                                                  │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 2: Draft Generation (System 1 - Fast, Intuitive)               │   │
│   │                                                                      │   │
│   │  ┌─────────────┐                                                     │   │
│   │  │  DRAFT (1B)  │ ──► "computing" "uses" "qubits" "instead" "of"     │   │
│   │  └─────────────┘      (generates K draft tokens quickly)             │   │
│   │                                                                      │   │
│   │  Time: ~5ms per token × 5 = 25ms                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                          │                                                  │
│                          ▼                                                  │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 3: Verification (System 2 - Slow, Deliberate)                  │   │
│   │                                                                      │   │
│   │  ┌──────────────┐                                                    │   │
│   │  │  TARGET (70B) │ ──► Verify ALL drafts in ONE forward pass         │   │
│   │  └──────────────┘                                                    │   │
│   │                                                                      │   │
│   │  Draft:  "computing" "uses"  "qubits" "instead" "of"                 │   │
│   │  Target: "computing" "uses"  "qubits" "rather"   ✗                   │   │
│   │             ✓          ✓        ✓        ✗                           │   │
│   │                                                                      │   │
│   │  Accept first 3, reject at "instead" (target wanted "rather")        │   │
│   │  Time: ~100ms (same as generating 1 token!)                          │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   SPEEDUP CALCULATION:                                                      │
│                                                                             │
│   Without spec decoding: 5 tokens × 100ms = 500ms                           │
│   With spec decoding:    25ms (draft) + 100ms (verify) = 125ms              │
│   Speedup: 4x (when 3/5 accepted = 60% acceptance rate)                     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  rope_encoding: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     RoPE: ROTARY POSITION EMBEDDING                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Transformers have no inherent sense of position                  │
│   "The cat sat on the mat" vs "mat the on sat cat The" look the same!      │
│                                                                             │
│   SOLUTION: Encode position by ROTATING query/key vectors                   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  INTUITION: Each position has a unique rotation angle                │   │
│   │                                                                      │   │
│   │  Position 0:  ──────►    (0° rotation)                               │   │
│   │  Position 1:  ────►      (θ rotation)                                │   │
│   │  Position 2:  ──►        (2θ rotation)                               │   │
│   │  Position 3:  ►          (3θ rotation)                               │   │
│   │       ...                                                            │   │
│   │  Position n:  ◄──        (nθ rotation)                               │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY ROTATION WORKS:                                                       │
│                                                                             │
│   Q_pos_m · K_pos_n = f(m - n)                                              │
│                                                                             │
│   The dot product between rotated Q and K depends ONLY on their             │
│   relative position (m - n), not absolute positions!                        │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  MATHEMATICAL FORM:                                                  │   │
│   │                                                                      │   │
│   │  For each pair of dimensions (2i, 2i+1):                             │   │
│   │                                                                      │   │
│   │  ┌      ┐   ┌                    ┐ ┌      ┐                          │   │
│   │  │ q'₂ᵢ │   │ cos(mθᵢ) -sin(mθᵢ)│ │ q₂ᵢ  │                          │   │
│   │  │      │ = │                    │ │      │                          │   │
│   │  │q'₂ᵢ₊₁│   │ sin(mθᵢ)  cos(mθᵢ)│ │q₂ᵢ₊₁ │                          │   │
│   │  └      ┘   └                    ┘ └      ┘                          │   │
│   │                                                                      │   │
│   │  θᵢ = 10000^(-2i/d)  (different frequency per dimension pair)        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   BENEFITS OF RoPE:                                                         │
│   • Relative position encoding (generalizes to longer sequences)            │
│   • No learned parameters (pure mathematical transform)                     │
│   • Can extend context with techniques like NTK-aware scaling               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  sampling_methods: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     SAMPLING METHODS                                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   After the model outputs logits, how do we pick the next token?            │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  RAW LOGITS → PROBABILITIES                                          │   │
│   │                                                                      │   │
│   │  logits = [2.1, 1.5, 0.3, -0.5, -1.2, ...]  (128,256 values)         │   │
│   │                     │                                                │   │
│   │                     ▼ softmax                                        │   │
│   │  probs  = [0.35, 0.19, 0.06, 0.03, 0.01, ...] (sum = 1.0)            │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TEMPERATURE (t)                                                           │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   probs = softmax(logits / t)                                               │
│                                                                             │
│   t = 0.1 (cold):  [0.92, 0.06, 0.01, ...]  ← Very deterministic            │
│   t = 1.0 (normal):[0.35, 0.19, 0.06, ...]  ← Balanced                      │
│   t = 2.0 (hot):   [0.22, 0.18, 0.12, ...]  ← Very random                   │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TOP-K SAMPLING                                                            │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep only top K tokens, zero out the rest, renormalize                    │
│                                                                             │
│   top_k = 3:  [0.35, 0.19, 0.06, 0, 0, ...]  → [0.58, 0.32, 0.10, 0, ...]   │
│                 ▲     ▲     ▲                                               │
│                 └─────┴─────┴── only these 3 considered                     │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TOP-P (NUCLEUS) SAMPLING                                                  │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep tokens until cumulative probability exceeds p                        │
│                                                                             │
│   top_p = 0.9:                                                              │
│   Token:    A      B      C      D      E      F    ...                     │
│   Prob:   0.35 + 0.19 + 0.06 + 0.05 + 0.05 + 0.04  ...                     │
│   Cumul:  0.35   0.54   0.60   0.65   0.70   0.74  → 0.90 ← stop here       │
│                                                                             │
│   More adaptive than top-k: uses fewer tokens when confident,               │
│   more tokens when uncertain.                                               │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   MIN-P SAMPLING (New!)                                                     │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep tokens with prob >= min_p × max_prob                                 │
│                                                                             │
│   min_p = 0.1, max_prob = 0.35:                                             │
│   Threshold = 0.035                                                         │
│   Keep: [0.35, 0.19, 0.06, 0.05, 0.05, 0.04]  (all >= 0.035)               │
│   Drop: [0.03, 0.02, ...]  (below threshold)                                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  quantization: `<svg viewBox="0 0 520 480" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <style>text { font-family: Menlo, Monaco, monospace; }</style>
    <radialGradient id="goldGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FBBF24" stop-opacity="0.15"/>
      <stop offset="100%" stop-color="#FBBF24" stop-opacity="0"/>
    </radialGradient>
    <pattern id="grid" width="20" height="20" patternUnits="userSpaceOnUse">
      <path d="M 20 0 L 0 0 0 20" fill="none" stroke="#94A3B8" stroke-width="0.15" stroke-opacity="0.2"/>
    </pattern>
  </defs>
  <rect width="520" height="480" fill="url(#grid)" opacity="0.4"/>
  <text x="260" y="28" text-anchor="middle" fill="#CBD5E1" font-size="14" font-weight="bold" letter-spacing="3">QUANTIZATION</text>
  <text x="260" y="42" text-anchor="middle" fill="#94A3B8" font-size="7.5" letter-spacing="1.5">GEOMETRIC COMPRESSION OF NEURAL WEIGHTS</text>
  <line x1="120" y1="48" x2="400" y2="48" stroke="#3B82F6" stroke-width="0.5" stroke-opacity="0.4"/>
  <text x="260" y="68" text-anchor="middle" fill="#94A3B8" font-size="7" letter-spacing="1">THE PROBLEM</text>
  <text x="260" y="82" text-anchor="middle" fill="#CBD5E1" font-size="9">70B params × 2 bytes = <tspan fill="#ef4444" font-weight="bold">140 GB</tspan></text>
  <text x="260" y="94" text-anchor="middle" fill="#94A3B8" font-size="7">( exceeds consumer GPU memory )</text>
  <line x1="50" y1="120" x2="480" y2="120" stroke="#94A3B8" stroke-width="0.5" stroke-opacity="0.3"/>
  <polygon points="480,120 474,117 474,123" fill="#94A3B8" opacity="0.4"/>
  <text x="265" y="115" text-anchor="middle" fill="#94A3B8" font-size="6.5" letter-spacing="2">MORE COMPRESSION →</text>
  <text x="60" y="133" text-anchor="start" fill="#94A3B8" font-size="6" opacity="0.5">complex geometry</text>
  <text x="460" y="133" text-anchor="end" fill="#94A3B8" font-size="6" opacity="0.5">minimal geometry</text>
  <g transform="translate(80, 195)">
    <polygon points="0,-52 27,-45 45,-27 52,0 45,27 27,45 0,52 -27,45 -45,27 -52,0 -45,-27 -27,-45" fill="none" stroke="#94A3B8" stroke-width="0.5" stroke-opacity="0.5"/>
    <polygon points="0,-36 31,-18 31,18 0,36 -31,18 -31,-18" fill="none" stroke="#94A3B8" stroke-width="0.4" stroke-opacity="0.35"/>
    <polygon points="0,-22 19,11 -19,11" fill="none" stroke="#94A3B8" stroke-width="0.3" stroke-opacity="0.25"/>
    <text x="0" y="72" text-anchor="middle" fill="#94A3B8" font-size="10" font-weight="bold">FP32</text>
    <text x="0" y="83" text-anchor="middle" fill="#94A3B8" font-size="7">32 bits</text>
    <text x="0" y="94" text-anchor="middle" fill="#94A3B8" font-size="8">280 GB</text>
  </g>
  <g transform="translate(205, 195)">
    <polygon points="0,-46 40,-23 40,23 0,46 -40,23 -40,-23" fill="none" stroke="#60A5FA" stroke-width="0.7" stroke-opacity="0.6"/>
    <polygon points="0,-28 24,-14 24,14 0,28 -24,14 -24,-14" fill="none" stroke="#60A5FA" stroke-width="0.5" stroke-opacity="0.4"/>
    <polygon points="0,-16 14,8 -14,8" fill="none" stroke="#60A5FA" stroke-width="0.4" stroke-opacity="0.3"/>
    <text x="0" y="72" text-anchor="middle" fill="#60A5FA" font-size="10" font-weight="bold">FP16</text>
    <text x="0" y="83" text-anchor="middle" fill="#60A5FA" font-size="7">16 bits</text>
    <text x="0" y="94" text-anchor="middle" fill="#60A5FA" font-size="8">140 GB</text>
  </g>
  <g transform="translate(330, 195)">
    <polygon points="0,-40 35,-20 35,20 0,40 -35,20 -35,-20" fill="none" stroke="#3B82F6" stroke-width="0.8" stroke-opacity="0.7"/>
    <polygon points="0,-22 19,11 -19,11" fill="none" stroke="#3B82F6" stroke-width="0.5" stroke-opacity="0.4"/>
    <text x="0" y="72" text-anchor="middle" fill="#3B82F6" font-size="10" font-weight="bold">INT8</text>
    <text x="0" y="83" text-anchor="middle" fill="#3B82F6" font-size="7">8 bits</text>
    <text x="0" y="94" text-anchor="middle" fill="#3B82F6" font-size="8">70 GB</text>
  </g>
  <g transform="translate(445, 195)">
    <circle cx="0" cy="0" r="55" fill="url(#goldGlow)"/>
    <polygon points="0,-36 31,18 -31,18" fill="none" stroke="#FBBF24" stroke-width="1" stroke-opacity="0.85"/>
    <circle cx="0" cy="-36" r="2.5" fill="#FBBF24" opacity="0.9"/>
    <circle cx="31" cy="18" r="2.5" fill="#FBBF24" opacity="0.9"/>
    <circle cx="-31" cy="18" r="2.5" fill="#FBBF24" opacity="0.9"/>
    <circle cx="0" cy="0" r="1.5" fill="#FBBF24" opacity="0.5"/>
    <line x1="0" y1="-36" x2="0" y2="0" stroke="#FBBF24" stroke-width="0.4" stroke-opacity="0.3"/>
    <line x1="31" y1="18" x2="0" y2="0" stroke="#FBBF24" stroke-width="0.4" stroke-opacity="0.3"/>
    <line x1="-31" y1="18" x2="0" y2="0" stroke="#FBBF24" stroke-width="0.4" stroke-opacity="0.3"/>
    <rect x="-26" y="30" width="52" height="14" rx="2" fill="#FBBF24" fill-opacity="0.12" stroke="#FBBF24" stroke-width="0.5" stroke-opacity="0.4"/>
    <text x="0" y="40" text-anchor="middle" fill="#FBBF24" font-size="7" font-weight="bold">SWEET SPOT</text>
    <text x="0" y="62" text-anchor="middle" fill="#FBBF24" font-size="10" font-weight="bold">INT4</text>
    <text x="0" y="73" text-anchor="middle" fill="#FBBF24" font-size="7">4 bits</text>
    <text x="0" y="84" text-anchor="middle" fill="#FBBF24" font-size="8">35 GB</text>
  </g>
  <line x1="20" y1="315" x2="500" y2="315" stroke="#3B82F6" stroke-width="0.3" stroke-opacity="0.3"/>
  <text x="260" y="332" text-anchor="middle" fill="#CBD5E1" font-size="8" letter-spacing="1.5">RECONSTRUCTION</text>
  <g transform="translate(260, 365)">
    <g transform="translate(-185, 0)">
      <polygon points="0,-18 16,-9 16,9 0,18 -16,9 -16,-9" fill="none" stroke="#60A5FA" stroke-width="0.6" stroke-opacity="0.5"/>
      <text x="0" y="4" text-anchor="middle" fill="#60A5FA" font-size="7.5">0.0437</text>
      <text x="0" y="-24" text-anchor="middle" fill="#94A3B8" font-size="6">original</text>
    </g>
    <line x1="-155" y1="0" x2="-115" y2="0" stroke="#94A3B8" stroke-width="0.5" stroke-opacity="0.4"/>
    <polygon points="-115,0 -121,-2.5 -121,2.5" fill="#94A3B8" opacity="0.5"/>
    <text x="-135" y="-8" text-anchor="middle" fill="#94A3B8" font-size="5.5">quantize</text>
    <g transform="translate(-80, 0)">
      <polygon points="0,-14 12,7 -12,7" fill="none" stroke="#3B82F6" stroke-width="0.6" stroke-opacity="0.5"/>
      <text x="0" y="3" text-anchor="middle" fill="#3B82F6" font-size="6.5">scale</text>
      <text x="0" y="-20" text-anchor="middle" fill="#94A3B8" font-size="6">0.003</text>
    </g>
    <text x="-45" y="4" text-anchor="middle" fill="#94A3B8" font-size="11">+</text>
    <g transform="translate(-10, 0)">
      <polygon points="0,-14 14,0 0,14 -14,0" fill="none" stroke="#3B82F6" stroke-width="0.6" stroke-opacity="0.5"/>
      <text x="0" y="4" text-anchor="middle" fill="#3B82F6" font-size="6.5">zero</text>
      <text x="0" y="-20" text-anchor="middle" fill="#94A3B8" font-size="6">8</text>
    </g>
    <text x="25" y="4" text-anchor="middle" fill="#94A3B8" font-size="11">+</text>
    <g transform="translate(60, 0)">
      <polygon points="0,-14 12,7 -12,7" fill="none" stroke="#FBBF24" stroke-width="0.7" stroke-opacity="0.6"/>
      <circle cx="0" cy="-14" r="1.5" fill="#FBBF24" opacity="0.7"/>
      <circle cx="12" cy="7" r="1.5" fill="#FBBF24" opacity="0.7"/>
      <circle cx="-12" cy="7" r="1.5" fill="#FBBF24" opacity="0.7"/>
      <text x="0" y="3" text-anchor="middle" fill="#FBBF24" font-size="7">int4</text>
      <text x="0" y="-20" text-anchor="middle" fill="#94A3B8" font-size="6">7</text>
    </g>
    <line x1="85" y1="0" x2="125" y2="0" stroke="#94A3B8" stroke-width="0.5" stroke-opacity="0.4"/>
    <polygon points="125,0 119,-2.5 119,2.5" fill="#94A3B8" opacity="0.5"/>
    <text x="105" y="-8" text-anchor="middle" fill="#94A3B8" font-size="5.5">rebuild</text>
    <g transform="translate(160, 0)">
      <polygon points="0,-18 16,-9 16,9 0,18 -16,9 -16,-9" fill="none" stroke="#60A5FA" stroke-width="0.6" stroke-opacity="0.5" stroke-dasharray="3,1.5"/>
      <text x="0" y="4" text-anchor="middle" fill="#60A5FA" font-size="7.5">0.0450</text>
      <text x="0" y="-24" text-anchor="middle" fill="#94A3B8" font-size="6">≈ original</text>
    </g>
  </g>
  <text x="260" y="405" text-anchor="middle" fill="#CBD5E1" font-size="8.5">
    <tspan fill="#FBBF24">(int4</tspan>
    <tspan fill="#94A3B8"> - </tspan>
    <tspan fill="#3B82F6">zero</tspan>
    <tspan fill="#94A3B8">) × </tspan>
    <tspan fill="#3B82F6">scale</tspan>
    <tspan fill="#94A3B8"> ≈ </tspan>
    <tspan fill="#60A5FA">original</tspan>
  </text>
  <line x1="20" y1="420" x2="500" y2="420" stroke="#3B82F6" stroke-width="0.3" stroke-opacity="0.3"/>
  <text x="260" y="437" text-anchor="middle" fill="#CBD5E1" font-size="8" letter-spacing="1.5">STRUCTURAL EFFICIENCY</text>
  <g transform="translate(45, 452)">
    <rect x="0" y="0" width="100" height="6" rx="1" fill="#60A5FA" fill-opacity="0.2"/>
    <text x="-5" y="6" text-anchor="end" fill="#60A5FA" font-size="6.5">FP16</text>
    <text x="105" y="6" text-anchor="start" fill="#60A5FA" font-size="6.5">100%</text>
    <text x="155" y="6" text-anchor="start" fill="#94A3B8" font-size="6">140 GB</text>
    <rect x="0" y="14" width="99" height="6" rx="1" fill="#3B82F6" fill-opacity="0.25"/>
    <text x="-5" y="20" text-anchor="end" fill="#3B82F6" font-size="6.5">INT8</text>
    <text x="105" y="20" text-anchor="start" fill="#3B82F6" font-size="6.5">≈99%</text>
    <text x="155" y="20" text-anchor="start" fill="#94A3B8" font-size="6">70 GB</text>
    <rect x="0" y="28" width="95" height="6" rx="1" fill="#FBBF24" fill-opacity="0.2"/>
    <text x="-5" y="34" text-anchor="end" fill="#FBBF24" font-size="6.5" font-weight="bold">INT4</text>
    <text x="105" y="34" text-anchor="start" fill="#FBBF24" font-size="6.5" font-weight="bold">≈95%</text>
    <text x="155" y="34" text-anchor="start" fill="#FBBF24" font-size="6" font-weight="bold">35 GB</text>
  </g>
  <g transform="translate(310, 452)">
    <text x="0" y="6" fill="#94A3B8" font-size="6.5">quality retained</text>
    <text x="0" y="20" fill="#94A3B8" font-size="6.5">per byte removed:</text>
    <polygon points="100,2 108,17 92,17" fill="none" stroke="#FBBF24" stroke-width="0.6" stroke-opacity="0.5"/>
    <text x="140" y="6" fill="#FBBF24" font-size="7">INT4: 95% quality</text>
    <text x="140" y="17" fill="#FBBF24" font-size="7">at 25% size</text>
    <text x="140" y="30" fill="#94A3B8" font-size="6.5">= <tspan fill="#FBBF24" font-weight="bold">4× efficiency</tspan></text>
  </g>
  <line x1="20" y1="470" x2="500" y2="470" stroke="#3B82F6" stroke-width="0.2" stroke-opacity="0.2"/>
</svg>`,

  lora_detailed: `<svg viewBox="0 0 540 420" xmlns="http://www.w3.org/2000/svg" font-family="Menlo, monospace">
  <defs>
    <linearGradient id="frozen" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#2D333B"/>
      <stop offset="100%" stop-color="#22272E"/>
    </linearGradient>
  </defs>
  <text x="24" y="22" fill="#94A3B8" font-size="10" letter-spacing="0.5">LoRA: Low-Rank Adaptation of Large Language Models</text>
  <line x1="24" y1="27" x2="516" y2="27" stroke="#334155" stroke-width="0.5"/>
  <text x="24" y="46" fill="#64748B" font-size="9">Full finetuning 70B model = updating 70,000,000,000 parameters</text>
  <text x="24" y="59" fill="#475569" font-size="8.5">Insight: weight updates have low intrinsic rank.  ΔW ≈ A × B</text>
  <rect x="28" y="80" width="180" height="180" rx="1" fill="url(#frozen)" opacity="0.85"/>
  <text x="118" y="96" fill="#475569" font-size="9.5" text-anchor="middle" font-style="italic">W</text>
  <text x="118" y="110" fill="#334155" font-size="7.5" text-anchor="middle">8192 × 8192</text>
  <text x="118" y="123" fill="#334155" font-size="7" text-anchor="middle">67,108,864 params</text>
  <text x="118" y="175" fill="#475569" font-size="11" text-anchor="middle" font-weight="bold" letter-spacing="3">FROZEN</text>
  <text x="19" y="172" fill="#3B4252" font-size="6.5" text-anchor="end" transform="rotate(-90, 19, 172)">8192</text>
  <text x="118" y="270" fill="#3B4252" font-size="6.5" text-anchor="middle">8192</text>
  <text x="232" y="148" fill="#94A3B8" font-size="10" text-anchor="middle" font-style="italic">W</text>
  <text x="242" y="143" fill="#7A8BA0" font-size="6.5">new</text>
  <text x="258" y="148" fill="#64748B" font-size="10" text-anchor="middle">=</text>
  <text x="274" y="148" fill="#475569" font-size="10" text-anchor="middle" font-style="italic">W</text>
  <text x="289" y="148" fill="#64748B" font-size="10" text-anchor="middle">+</text>
  <text x="302" y="148" fill="#64748B" font-size="9" text-anchor="middle">α</text>
  <text x="312" y="148" fill="#64748B" font-size="8" text-anchor="middle">(</text>
  <text x="321" y="148" fill="#4A9999" font-size="10" text-anchor="middle" font-style="italic">A</text>
  <text x="330" y="148" fill="#64748B" font-size="8" text-anchor="middle">×</text>
  <text x="339" y="148" fill="#4A9999" font-size="10" text-anchor="middle" font-style="italic">B</text>
  <text x="348" y="148" fill="#64748B" font-size="8" text-anchor="middle">)</text>
  <rect x="380" y="80" width="6" height="180" rx="0.5" fill="#4A9999" opacity="0.9"/>
  <text x="383" y="73" fill="#4A9999" font-size="8" text-anchor="middle" font-style="italic">A</text>
  <text x="396" y="100" fill="#4A9999" font-size="7">8192 × 16</text>
  <text x="396" y="112" fill="#3D8585" font-size="6.5">131,072 trainable</text>
  <line x1="383" y1="264" x2="383" y2="282" stroke="#3D8585" stroke-width="0.5" stroke-dasharray="2,2"/>
  <text x="383" y="278" fill="#3D8585" font-size="6" text-anchor="middle">r = 16</text>
  <rect x="380" y="288" width="140" height="4" rx="0.5" fill="#4A9999" opacity="0.9"/>
  <text x="372" y="292" fill="#4A9999" font-size="8" text-anchor="end" font-style="italic">B</text>
  <text x="396" y="305" fill="#4A9999" font-size="7">16 × 8192</text>
  <text x="396" y="317" fill="#3D8585" font-size="6.5">131,072 trainable</text>
  <text x="372" y="172" fill="#3B4252" font-size="6" text-anchor="end" transform="rotate(-90, 372, 172)">8192</text>
  <text x="383" y="266" fill="#3B4252" font-size="6" text-anchor="middle">16</text>
  <text x="372" y="286" fill="#3B4252" font-size="6" text-anchor="end">16</text>
  <text x="450" y="300" fill="#3B4252" font-size="6" text-anchor="middle">8192</text>
  <line x1="28" y1="340" x2="516" y2="340" stroke="#334155" stroke-width="0.5"/>
  <rect x="28" y="353" width="400" height="3" fill="#2D333B" rx="0.5"/>
  <text x="434" y="357" fill="#475569" font-size="7">67,108,864  frozen per layer</text>
  <rect x="28" y="365" width="1.6" height="3" fill="#4A9999" rx="0.5"/>
  <text x="35" y="369" fill="#4A9999" font-size="7">262,144  trainable per layer</text>
  <text x="28" y="387" fill="#94A3B8" font-size="9.5">99.6% reduction</text>
  <text x="130" y="387" fill="#64748B" font-size="8">— 262K of 67M parameters per attention layer</text>
  <line x1="28" y1="397" x2="516" y2="397" stroke="#1E293B" stroke-width="0.3"/>
  <text x="28" y="412" fill="#475569" font-size="7.5">r = 16</text>
  <text x="80" y="412" fill="#475569" font-size="7.5">α = 32</text>
  <text x="134" y="412" fill="#475569" font-size="7.5">α/r = 2.0</text>
  <text x="206" y="412" fill="#475569" font-size="7.5">target_modules: [q_proj, v_proj, k_proj, o_proj]</text>
</svg>`,

  finetuning_pipeline: `<svg viewBox="0 0 560 340" xmlns="http://www.w3.org/2000/svg" font-family="Menlo, monospace">
  <defs>
    <linearGradient id="pipeGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#0f172a" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#020617" stop-opacity="0.95"/>
    </linearGradient>
    <marker id="pipeArrow" markerWidth="7" markerHeight="5" refX="7" refY="2.5" orient="auto">
      <path d="M0,0 L7,2.5 L0,5" fill="#4A9999" fill-opacity="0.8"/>
    </marker>
    <marker id="loopArrow" markerWidth="7" markerHeight="5" refX="7" refY="2.5" orient="auto">
      <path d="M0,0 L7,2.5 L0,5" fill="#a78bfa" fill-opacity="0.7"/>
    </marker>
  </defs>

  <text x="280" y="18" text-anchor="middle" fill="#E2E8F0" font-size="10" font-weight="bold" letter-spacing="1">SOCRATIC FINETUNING PIPELINE</text>

  <!-- Step 1: Discourse -->
  <rect x="20" y="36" width="100" height="50" rx="6" fill="url(#pipeGrad)" stroke="#4A9999" stroke-width="0.8"/>
  <text x="70" y="56" text-anchor="middle" fill="#4A9999" font-size="8" font-weight="bold">DISCOURSE</text>
  <text x="70" y="72" text-anchor="middle" fill="#94A3B8" font-size="6.5">prompt + response</text>

  <line x1="120" y1="61" x2="148" y2="61" stroke="#4A9999" stroke-width="1" marker-end="url(#pipeArrow)"/>

  <!-- Step 2: Signal Extraction -->
  <rect x="150" y="36" width="100" height="50" rx="6" fill="url(#pipeGrad)" stroke="#22d3ee" stroke-width="0.8"/>
  <text x="200" y="53" text-anchor="middle" fill="#22d3ee" font-size="8" font-weight="bold">KV SIGNALS</text>
  <text x="200" y="65" text-anchor="middle" fill="#94A3B8" font-size="6">GLU GABA ACh NE DA</text>
  <text x="200" y="77" text-anchor="middle" fill="#64748B" font-size="5.5">/v1/generation_internals</text>

  <line x1="250" y1="61" x2="278" y2="61" stroke="#4A9999" stroke-width="1" marker-end="url(#pipeArrow)"/>

  <!-- Step 3: DA Score -->
  <rect x="280" y="36" width="100" height="50" rx="6" fill="url(#pipeGrad)" stroke="#FBBF24" stroke-width="0.8"/>
  <text x="330" y="53" text-anchor="middle" fill="#FBBF24" font-size="8" font-weight="bold">DA SCORE</text>
  <text x="330" y="65" text-anchor="middle" fill="#94A3B8" font-size="5.5">.5*qual + .25*nov</text>
  <text x="330" y="75" text-anchor="middle" fill="#94A3B8" font-size="5.5">+ .25*coh</text>

  <line x1="380" y1="61" x2="408" y2="61" stroke="#4A9999" stroke-width="1" marker-end="url(#pipeArrow)"/>

  <!-- Step 4: Candidate Queue -->
  <rect x="410" y="36" width="120" height="50" rx="6" fill="url(#pipeGrad)" stroke="#4A9999" stroke-width="0.8"/>
  <text x="470" y="53" text-anchor="middle" fill="#4A9999" font-size="8" font-weight="bold">CANDIDATE QUEUE</text>
  <text x="470" y="65" text-anchor="middle" fill="#94A3B8" font-size="6">batch_size: 32</text>
  <text x="470" y="77" text-anchor="middle" fill="#64748B" font-size="5.5">persisted to SQLite</text>

  <!-- Arrow down from queue to training -->
  <line x1="470" y1="86" x2="470" y2="114" stroke="#4A9999" stroke-width="1" marker-end="url(#pipeArrow)"/>

  <!-- Step 5: LoRA Training (wider box) -->
  <rect x="340" y="116" width="260" height="70" rx="6" fill="url(#pipeGrad)" stroke="#a78bfa" stroke-width="0.8"/>
  <text x="470" y="134" text-anchor="middle" fill="#a78bfa" font-size="8" font-weight="bold">LORA TRAINING</text>
  <text x="470" y="147" text-anchor="middle" fill="#94A3B8" font-size="6">rank=32  lr=1e-4  100 iters</text>
  <text x="470" y="159" text-anchor="middle" fill="#94A3B8" font-size="6">zone scaling: DA=1.5x  GABA=0.6x</text>
  <text x="470" y="171" text-anchor="middle" fill="#64748B" font-size="5.5">POST /v1/train/socratic → adapters.safetensors</text>
  <text x="470" y="181" text-anchor="middle" fill="#64748B" font-size="5.5">per-example weights from DA signals</text>

  <!-- Arrow down to auto-load -->
  <line x1="470" y1="186" x2="470" y2="214" stroke="#4A9999" stroke-width="1" marker-end="url(#pipeArrow)"/>

  <!-- Step 6: Auto-Load -->
  <rect x="390" y="216" width="160" height="40" rx="6" fill="url(#pipeGrad)" stroke="#34d399" stroke-width="0.8"/>
  <text x="470" y="234" text-anchor="middle" fill="#34d399" font-size="8" font-weight="bold">AUTO-LOAD ADAPTER</text>
  <text x="470" y="247" text-anchor="middle" fill="#64748B" font-size="5.5">POST /v1/adapters/load</text>

  <!-- Loop arrow back to discourse -->
  <path d="M390,236 L30,236 L30,86" fill="none" stroke="#a78bfa" stroke-width="1" stroke-dasharray="4,3" stroke-opacity="0.6" marker-end="url(#loopArrow)"/>
  <text x="150" y="230" text-anchor="middle" fill="#a78bfa" font-size="6" font-opacity="0.8">next turn uses finetuned model</text>

  <!-- Steering branch (parallel path) -->
  <rect x="20" y="116" width="130" height="50" rx="6" fill="url(#pipeGrad)" stroke="#f472b6" stroke-width="0.6" stroke-opacity="0.7"/>
  <text x="85" y="136" text-anchor="middle" fill="#f472b6" font-size="7" font-weight="bold">STEERING VECTOR</text>
  <text x="85" y="149" text-anchor="middle" fill="#94A3B8" font-size="5.5">confidence > 0.1 → auto-apply</text>
  <text x="85" y="160" text-anchor="middle" fill="#64748B" font-size="5.5">attenuation: 0.9^n per discourse</text>

  <!-- Arrow from discourse down to steering -->
  <line x1="50" y1="86" x2="50" y2="114" stroke="#f472b6" stroke-width="0.7" stroke-opacity="0.6" marker-end="url(#pipeArrow)"/>

  <!-- Verification box -->
  <rect x="20" y="280" width="520" height="46" rx="6" fill="url(#pipeGrad)" stroke="#64748B" stroke-width="0.5"/>
  <text x="30" y="297" fill="#94A3B8" font-size="7" font-weight="bold">VERIFY:</text>
  <text x="85" y="297" fill="#64748B" font-size="6.5">signals real (not placeholders)</text>
  <text x="250" y="297" fill="#64748B" font-size="6.5">candidates accumulate</text>
  <text x="400" y="297" fill="#64748B" font-size="6.5">perplexity drops after training</text>
  <text x="85" y="314" fill="#64748B" font-size="6.5">adapter auto-loads</text>
  <text x="250" y="314" fill="#64748B" font-size="6.5">steering auto-applies</text>
  <text x="400" y="314" fill="#64748B" font-size="6.5">chained training improves further</text>
</svg>`,

  gradient_descent: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     GRADIENT DESCENT & BACKPROPAGATION                      │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   GOAL: Minimize loss by adjusting weights                                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  THE LOSS LANDSCAPE                                                  │   │
│   │                                                                      │   │
│   │  Loss                                                                │   │
│   │   ▲                                                                  │   │
│   │   │    ╱╲                                                            │   │
│   │   │   ╱  ╲      ╱╲                                                   │   │
│   │   │  ╱    ╲    ╱  ╲                                                  │   │
│   │   │ ●start ╲  ╱    ╲                                                 │   │
│   │   │  ↘      ╲╱      ╲                                                │   │
│   │   │   ↘              ╲    ╱                                          │   │
│   │   │    ↘→→→→→●        ╲  ╱                                           │   │
│   │   │          minimum   ╲╱                                            │   │
│   │   └───────────────────────────────────────────────────────►          │   │
│   │                                                   Weights            │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   THE GRADIENT tells us which direction is "downhill":                      │
│                                                                             │
│   ∂Loss/∂w = How much loss changes when we nudge weight w                   │
│                                                                             │
│   UPDATE RULE:                                                              │
│   w_new = w_old - learning_rate × gradient                                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  BACKPROPAGATION (Chain Rule)                                        │   │
│   │                                                                      │   │
│   │  input → layer1 → layer2 → ... → layer80 → output → loss            │   │
│   │                                                                      │   │
│   │  Forward:  ──────────────────────────────────────────────►           │   │
│   │  Backward: ◄──────────────────────────────────────────────           │   │
│   │                                                                      │   │
│   │  ∂Loss/∂w₁ = ∂Loss/∂out × ∂out/∂layer80 × ... × ∂layer2/∂w₁        │   │
│   │                                                                      │   │
│   │  Each layer passes gradients to the previous layer                   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY LoRA HELPS:                                                           │
│   • Only compute gradients for A and B (small)                              │
│   • Original weights frozen (no gradient storage needed)                    │
│   • Memory: 70B full ≈ 500GB vs LoRA ≈ 20GB                                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  mlx_architecture: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     MLX & APPLE SILICON ARCHITECTURE                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   TRADITIONAL GPU (NVIDIA):                                                 │
│   ┌────────────────┐         ┌────────────────┐                             │
│   │      CPU       │◄─PCIe──►│      GPU       │                             │
│   │    (32 GB)     │ ~32GB/s │   (80 GB HBM)  │                             │
│   └────────────────┘         └────────────────┘                             │
│                                                                             │
│   Problem: Data must copy between CPU ↔ GPU memory                          │
│                                                                             │
│   APPLE SILICON (M4 Max/Ultra):                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │                    UNIFIED MEMORY (128 GB)                           │   │
│   │   ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────────────────────┐   │   │
│   │   │   CPU   │ │   GPU   │ │  Neural │ │    Shared Memory Pool    │   │   │
│   │   │ Cores   │ │ Cores   │ │ Engine  │ │ (~400 GB/s bandwidth)   │   │   │
│   │   └────┬────┘ └────┬────┘ └────┬────┘ │                         │   │   │
│   │        │           │           │      │  ████████████████████   │   │   │
│   │        └───────────┴───────────┴──────┤  █ Model Weights ████   │   │   │
│   │                                       │  ████████████████████   │   │   │
│   │              ALL ACCESS SAME MEMORY   │  █ KV Cache █████████   │   │   │
│   │              NO COPYING NEEDED!       │  ████████████████████   │   │   │
│   │                                       └─────────────────────────┘   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   MLX FRAMEWORK ADVANTAGES:                                                 │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  • Lazy evaluation: Build compute graph, execute efficiently        │   │
│   │  • Unified arrays: Same array works on CPU and GPU                  │   │
│   │  • NumPy-like API: Familiar interface                               │   │
│   │  • Metal backend: Optimized for Apple GPU architecture              │   │
│   │  • Quantization: First-class 4-bit support                          │   │
│   │  • LoRA: Native efficient implementation                             │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   70B @ 4-BIT ON M4 MAX (128GB):                                            │
│                                                                             │
│   Model weights:  35 GB                                                     │
│   KV cache (8K):  2.6 GB                                                    │
│   LoRA adapters:  0.5 GB                                                    │
│   Overhead:       5 GB                                                      │
│   ─────────────────────                                                     │
│   Total:          ~43 GB  ← Fits comfortably!                               │
│                                                                             │
│   Remaining:      85 GB for other apps, larger context, etc.                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  parameters: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     PARAMETERS - THE KNOWLEDGE                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Parameters are the WEIGHTS the model learned during training.             │
│   They don't change during inference (unless we finetune).                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  WHERE THE 70B PARAMETERS LIVE                                       │   │
│   │                                                                      │   │
│   │  Embedding:          ~1B params  (vocab × hidden)                    │   │
│   │  Attention (per layer):                                              │   │
│   │    - W_q: 8192 × 8192  = 67M                                        │   │
│   │    - W_k: 8192 × 1024  = 8M   (grouped query attention)             │   │
│   │    - W_v: 8192 × 1024  = 8M                                         │   │
│   │    - W_o: 8192 × 8192  = 67M                                        │   │
│   │  FFN (per layer):                                                    │   │
│   │    - W_gate: 8192 × 28672 = 235M                                    │   │
│   │    - W_up:   8192 × 28672 = 235M                                    │   │
│   │    - W_down: 28672 × 8192 = 235M                                    │   │
│   │  × 80 layers = ~69B params                                          │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  LORA FINETUNING - What We Actually Update                           │   │
│   │                                                                      │   │
│   │  Original:  W (8192 × 8192 = 67M params)                            │   │
│   │                                                                      │   │
│   │  LoRA:      W + A × B                                                │   │
│   │             └─────┬─────┘                                           │   │
│   │                   │                                                  │   │
│   │             A: 8192 × 16   = 131K params  ◄─ TRAINABLE              │   │
│   │             B: 16 × 8192   = 131K params  ◄─ TRAINABLE              │   │
│   │                                                                      │   │
│   │  We update ~0.4% of parameters, preserve 99.6% of knowledge          │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  tokenization: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     VOCABULARY & TOKENIZATION                               │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Text is converted to tokens (integers) using BPE tokenizer:               │
│                                                                             │
│   "Hello world!"                                                            │
│        │                                                                    │
│        ▼                                                                    │
│   ┌─────────┬─────────┬─────────┬─────────┐                                │
│   │  Hello  │  ␣world │    !    │  <EOS>  │                                │
│   │  15496  │  1917   │   0     │  128009 │                                │
│   └─────────┴─────────┴─────────┴─────────┘                                │
│                                                                             │
│   LLAMA 3 VOCABULARY:                                                       │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  Total tokens:     128,256                                           │   │
│   │                                                                      │   │
│   │  0-127:            ASCII characters                                  │   │
│   │  128-1000:         Common byte pairs                                 │   │
│   │  1000-100000:      Words and subwords                                │   │
│   │  100000-128000:    Special tokens, rare words                        │   │
│   │  128000-128009:    Special tokens (<|begin|>, <|end|>, etc.)        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   EFFICIENCY MATTERS:                                                       │
│                                                                             │
│   "The quick brown fox"                                                     │
│   └──┬──┘└───┬───┘└──┬──┘└─┬─┘                                             │
│      │       │       │     │                                                │
│      1       1       1     1   = 4 tokens (efficient)                       │
│                                                                             │
│   "Supercalifragilisticexpialidocious"                                      │
│   └──┬──┘└──┬──┘└──┬──┘└──┬──┘└──┬──┘└──┬──┘                              │
│      │      │      │      │      │      │                                   │
│      1      1      1      1      1      1   = 6+ tokens (less common word)  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  model_comparison: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     MODEL SIZE COMPARISON                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   ┌───────────────────────────────────────────────────────────────────┐     │
│   │  LLAMA 3.2 1B          LLAMA 3.2 3B           LLAMA 3.1 70B       │     │
│   │  (September 2024)      (September 2024)       (July 2024)         │     │
│   └───────────────────────────────────────────────────────────────────┘     │
│                                                                             │
│   LAYERS:                                                                   │
│                                                                             │
│   1B:  ████████████████                                    16 layers       │
│                                                                             │
│   3B:  ████████████████████████████                        28 layers       │
│                                                                             │
│   70B: ████████████████████████████████████████████████████████████████    │
│         ████████████████████████████████████████          80 layers       │
│                                                                             │
│   TRAINING SPEED:                                                           │
│                                                                             │
│   1B:  ═══▶ Seconds     (Fast iteration, hypothesis testing)               │
│   3B:  ═══════▶ 10s     (Balanced speed/capability)                        │
│   70B: ════════════════▶ Minutes  (Full capability)                        │
│                                                                             │
│   SPECULATIVE DECODING:                                                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────┐      │
│   │  USER PROMPT                                                     │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [70B] generates ONE token + hidden state                        │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [1B] generates 5 DRAFT tokens (fast, intuitive = System 1)      │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [70B] verifies all 5 in ONE pass (deliberate = System 2)        │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  Accept matching prefix (~60-70% acceptance rate)                │      │
│   └─────────────────────────────────────────────────────────────────┘      │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  flash_attention: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     FLASH ATTENTION                                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Standard attention is O(n²) in memory                            │
│                                                                             │
│   Standard: Store full n×n attention matrix                                 │
│   8K context → 64M attention weights PER HEAD PER LAYER                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STANDARD ATTENTION                                                  │   │
│   │                                                                      │   │
│   │  1. Compute Q×K^T → [8192, 8192] attention scores                    │   │
│   │  2. Store entire matrix in HBM                                       │   │
│   │  3. Apply softmax                                                    │   │
│   │  4. Multiply by V                                                    │   │
│   │                                                                      │   │
│   │  Memory: O(n²)  ← BOTTLENECK                                         │   │
│   │  HBM reads: Many                                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  FLASH ATTENTION (Tiled, Fused)                                      │   │
│   │                                                                      │   │
│   │  ┌─────┬─────┬─────┬─────┐                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Process in tiles that fit in SRAM       │   │
│   │  │ 0,0 │ 0,1 │ 0,2 │ 0,3 │                                          │   │
│   │  ├─────┼─────┼─────┼─────┤                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Never materialize full matrix           │   │
│   │  │ 1,0 │ 1,1 │ 1,2 │ 1,3 │                                          │   │
│   │  ├─────┼─────┼─────┼─────┤                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Fuse softmax with matmul                 │   │
│   │  │ 2,0 │ 2,1 │ 2,2 │ 2,3 │                                          │   │
│   │  └─────┴─────┴─────┴─────┘                                          │   │
│   │                                                                      │   │
│   │  Memory: O(n)  ← Linear!                                             │   │
│   │  Speedup: 2-4x on GPU                                                │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   KEY INSIGHT: Softmax can be computed incrementally!                       │
│                                                                             │
│   Online softmax: Keep running max and sum, adjust as new tiles arrive     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  rmsnorm: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     RMSNorm (Root Mean Square Normalization)                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Activations can grow or shrink across layers                     │
│   SOLUTION: Normalize to unit RMS, scale with learned γ                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  LAYER NORM (Original Transformers)                                  │   │
│   │                                                                      │   │
│   │  LayerNorm(x) = γ × (x - μ) / √(σ² + ε) + β                         │   │
│   │                                                                      │   │
│   │  • Computes mean (μ) and variance (σ²)                               │   │
│   │  • Centers data (subtract mean)                                      │   │
│   │  • Normalizes (divide by std)                                        │   │
│   │  • Scale (γ) and shift (β) with learned params                       │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  RMSNorm (Llama, Modern LLMs)                                        │   │
│   │                                                                      │   │
│   │  RMSNorm(x) = γ × x / √(mean(x²) + ε)                                │   │
│   │                                                                      │   │
│   │  • Only computes RMS (root mean square)                              │   │
│   │  • NO mean subtraction, NO β                                         │   │
│   │  • Simpler, faster, works just as well                               │   │
│   │                                                                      │   │
│   │  Compute:  RMS = √(Σxᵢ²/n)                                          │   │
│   │  Output:   x̂ᵢ = γᵢ × xᵢ / RMS                                        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY RMSNorm?                                                              │
│   • 15-20% faster than LayerNorm                                            │
│   • Fewer parameters (no β)                                                 │
│   • Empirically works just as well for LLMs                                 │
│   • Pre-norm architecture: normalize BEFORE attention/FFN                   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  activation_functions: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     ACTIVATION FUNCTIONS                                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   WHY NONLINEARITY? Without it, deep networks = one linear layer            │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ReLU (Rectified Linear Unit)                                        │   │
│   │                                                                      │   │
│   │  f(x) = max(0, x)           │       ╱                                │   │
│   │                             │      ╱                                 │   │
│   │  Simple, fast               │     ╱                                  │   │
│   │  Problem: "dying ReLU"      │    ╱                                   │   │
│   │  (negative inputs = 0)      ─────┼─────                              │   │
│   │                                  │                                   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  GeLU (Gaussian Error Linear Unit)                                   │   │
│   │                                                                      │   │
│   │  f(x) = x × Φ(x)            │       ╱                                │   │
│   │  Φ = Gaussian CDF           │     ─╱                                 │   │
│   │                             │    ╱                                   │   │
│   │  Smooth, differentiable     │  ─╱                                    │   │
│   │  Used in: GPT, BERT         ──┼───                                   │   │
│   │                              ╱│                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  SiLU / Swish (Llama uses this!)                                     │   │
│   │                                                                      │   │
│   │  f(x) = x × σ(x)            │       ╱                                │   │
│   │  σ = sigmoid                │     ─╱                                 │   │
│   │                             │   ─╱                                   │   │
│   │  Self-gated, smooth         │  ╱                                     │   │
│   │  Used in: Llama, Mistral    ──┼──                                    │   │
│   │                             ╱ │                                      │   │
│   │  Llama FFN:                ╱  │                                      │   │
│   │  out = SiLU(W_gate × x) × (W_up × x)                                │   │
│   │          ↑                    ↑                                      │   │
│   │       gating              linear                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`
};

// ===========================================================================
// PART 2: COMPREHENSIVE CONCEPT EXPLANATIONS
// ===========================================================================

export const CONCEPTS = {
  layers: {
    name: 'Transformer Layers',
    shortDescription: 'Stacked processing units that transform input step by step',
    fullDescription: `
Each layer in a transformer performs the same operations:
1. Self-attention: "Which other tokens should I pay attention to?"
2. Feed-forward: "Now that I've gathered info, how do I transform it?"

LAYER STRUCTURE:
Each transformer layer contains:
• Pre-normalization (RMSNorm) - stabilize inputs
• Multi-head self-attention - gather context from other tokens
• Residual connection - add input back to output
• Pre-normalization (RMSNorm) - stabilize again
• Feed-forward network (FFN) - transform each token independently
• Residual connection - add attention output back

WHY RESIDUAL CONNECTIONS?
Without residuals, gradients vanish in deep networks. With residuals,
gradients can flow directly through skip connections. The network
learns to add small refinements to the identity function.

LAYER DEPTH AND ABSTRACTION:
Deeper layers capture more abstract features:
- Early layers (0-20%): syntax, grammar, local patterns
- Middle layers (20-60%): semantics, meaning, concepts
- Late layers (60-100%): task-specific behavior, output formatting

SCALING CONSIDERATIONS:
More layers = more capacity, but diminishing returns.
1B model: 16 layers (fast, limited reasoning)
3B model: 28 layers (good balance)
70B model: 80 layers (deep reasoning, slow)

The depth allows the model to "think through" complex problems,
with each layer refining the representation.
`,
    diagram: 'transformer_overview'
  },

  attention: {
    name: 'Attention Mechanism',
    shortDescription: 'How the model decides which tokens to focus on',
    fullDescription: `
Attention allows each token to look at all previous tokens and decide
which ones are relevant for predicting the next token.

THE INTUITION:
Imagine reading "The cat sat on the mat. It was..."
To predict what "It" refers to, we need to look back and find "cat".
Attention computes this automatically.

KEY COMPONENTS:
- Query (Q): "What am I looking for?"
- Key (K): "What do I offer?"
- Value (V): "What's my content?"

THE FORMULA:
Attention = softmax(Q × K^T / √d) × V

Step by step:
1. Q × K^T: Compare every query with every key (similarity scores)
2. √d: Scale down to prevent extreme values (d = head dimension)
3. softmax: Convert to probabilities (must sum to 1)
4. × V: Weighted sum of values based on attention weights

MULTI-HEAD ATTENTION:
Instead of one big attention, use multiple "heads" in parallel.
Each head can attend to different aspects:
- Head 1 might track subject-verb agreement
- Head 2 might track pronouns and referents
- Head 3 might track semantic relationships

Llama 3 70B has:
- 64 query heads (grouped into 8 groups)
- 8 key-value heads (shared across groups)
- 128 dimensions per head
- Total: 64 × 128 = 8192 hidden dimension

GROUPED QUERY ATTENTION (GQA):
Standard: Every query head has its own K, V
GQA: Multiple query heads share K, V

Why? Memory efficiency! KV cache is the main memory bottleneck.
8 KV heads instead of 64 = 8x smaller cache.
Quality loss is minimal - different queries can still attend differently.

CAUSAL MASKING:
For language generation, tokens can only attend to earlier tokens.
This is enforced by setting future attention weights to -∞ before softmax.
`,
    diagram: 'attention_mechanism'
  },

  kv_cache: {
    name: 'KV Cache',
    shortDescription: 'Memory that stores Key/Value states for efficient generation',
    fullDescription: `
During autoregressive generation, we predict one token at a time.
Without caching, we'd recompute attention for ALL previous tokens
every time we generate a new token.

THE PROBLEM:
Generate "Hello world, how are you today?"
Token 1 "Hello": Compute attention (1 token)
Token 2 "world": Compute attention (2 tokens) - redo "Hello"!
Token 3 ",": Compute attention (3 tokens) - redo both!
...this is O(n²) computation for n tokens

THE SOLUTION - KV CACHE:
Store the Key and Value vectors for all past tokens.
When generating new tokens, only compute Q, K, V for the NEW token.
Then reuse cached K, V for the attention computation.

With cache:
Token 1: Compute K₁, V₁, store in cache
Token 2: Compute K₂, V₂, attend using [K₁,K₂], [V₁,V₂]
Token 3: Compute K₃, V₃, attend using [K₁,K₂,K₃], [V₁,V₂,V₃]
...this is O(n) computation for n tokens

MEMORY REQUIREMENTS:
Cache Size = layers × kv_heads × head_dim × seq_len × 2 × bytes

For 70B at 8K context (fp16):
= 80 × 8 × 128 × 8192 × 2 × 2
= ~2.6 GB just for KV cache!

CACHE EVICTION STRATEGIES:
When context exceeds limit:
- Sliding window: Drop oldest tokens
- Attention sink: Keep first few tokens + recent
- Dynamic: Drop low-attention tokens
`,
    diagram: 'kv_cache'
  },

  speculative_decoding: {
    name: 'Speculative Decoding',
    shortDescription: 'Use fast draft model to speed up generation',
    fullDescription: `
PROBLEM: Large models are slow because they're memory-bound.
A 70B model at 4-bit = 35GB. Each token needs to read all 35GB.
Memory bandwidth (~400 GB/s) limits us to ~11 tokens/second.

KEY INSIGHT: Verification is nearly free!
Verifying 5 tokens takes the same time as generating 1 token.
The model can process them all in a single forward pass.

THE SOLUTION - SPECULATIVE DECODING:
1. Small model (1B) drafts K tokens quickly (~5ms each)
2. Large model (70B) verifies all K in one pass (~100ms)
3. Accept matching prefix, reject from first mismatch

SYSTEM 1 / SYSTEM 2 ANALOGY:
- Draft model = System 1 (fast, intuitive, often right)
- Target model = System 2 (slow, deliberate, authoritative)

The draft model's job isn't to be perfect - just to be right
often enough that we save time overall.

SPEEDUP CALCULATION:
Without spec decoding: K tokens × 100ms = K×100ms
With spec decoding: K×5ms (draft) + 100ms (verify) = K×5+100ms

If acceptance rate is A, expected tokens per round = K × A + 1
Speedup ≈ (K × A + 1) / (K × 5ms/100ms + 1)

At 60% acceptance, 5 draft tokens:
Expected tokens per round = 5 × 0.6 + 1 = 4
Time per round = 25ms + 100ms = 125ms
Effective: 4 tokens / 125ms = 32 tok/s
Baseline: 1 token / 100ms = 10 tok/s
Speedup: 3.2x

SOCRATIC HYPOTHESIS:
A finetuned draft model that "thinks like" the target model
should produce better drafts → higher acceptance → more speedup.

This is why we finetune the 1B on the 70B's behavior patterns.
`,
    diagram: 'speculative_decoding'
  },

  rope: {
    name: 'RoPE Position Encoding',
    shortDescription: 'Encode position by rotating query/key vectors',
    fullDescription: `
PROBLEM: Transformers have no inherent sense of position.
"The cat sat on the mat" looks identical to "mat the on sat cat The"
without position information!

SOLUTIONS EVOLVED:
1. Learned position embeddings (BERT, GPT-2)
   - Add learned vectors for each position
   - Problem: Fixed maximum length

2. Sinusoidal embeddings (original Transformer)
   - Use sin/cos functions at different frequencies
   - Problem: Added to input, not to attention

3. RoPE (Rotary Position Embedding) - Modern approach
   - Rotate Q and K based on position
   - Relative positions encoded in dot product
   - Can extrapolate to longer sequences

HOW ROPE WORKS:
Each dimension pair (2i, 2i+1) is rotated by angle m×θᵢ
where m is the position and θᵢ = 10000^(-2i/d)

The magic: When computing Q·K (dot product):
R(m)q · R(n)k = q·k × cos(m-n) + ...

The attention score depends only on RELATIVE position (m-n),
not absolute positions! This is why it generalizes better.

FREQUENCY INTUITION:
Different dimension pairs rotate at different speeds:
- Low dimensions: slow rotation (capture distant relationships)
- High dimensions: fast rotation (capture local patterns)

Like Fourier analysis, but learned by the model.

EXTENDING CONTEXT:
RoPE can be modified to handle longer sequences:
- NTK-aware scaling: Adjust base frequency
- YaRN: Scale different frequency bands differently
- Dynamic scaling: Adjust based on sequence length

This is how 8K models can be extended to 128K context.
`,
    diagram: 'rope_encoding'
  },

  sampling: {
    name: 'Sampling Methods',
    shortDescription: 'How to pick the next token from probability distribution',
    fullDescription: `
The model outputs logits (raw scores) for all 128K tokens.
How do we choose which token to actually generate?

GREEDY DECODING (temperature = 0):
Always pick the highest probability token.
Pros: Deterministic, fast
Cons: Repetitive, boring, can get stuck in loops

TEMPERATURE SAMPLING:
Divide logits by temperature before softmax.
- T < 1: Sharper distribution (more deterministic)
- T = 1: Original distribution
- T > 1: Flatter distribution (more random)

probs = softmax(logits / temperature)

At T=0.1: The top token dominates
At T=2.0: Even unlikely tokens have a chance

TOP-K SAMPLING:
Keep only the K highest-probability tokens, zero out the rest.
Then sample from the remaining K.

Pros: Prevents completely random outputs
Cons: Fixed K doesn't adapt to confidence

TOP-P (NUCLEUS) SAMPLING:
Keep tokens until cumulative probability exceeds P.
Then sample from this "nucleus" of likely tokens.

If top token has 80% probability and P=0.9:
Only need top 2-3 tokens to exceed 90%.

If top token has 20% probability and P=0.9:
Need many tokens to reach 90%.

This adapts to model confidence - uses fewer tokens when
confident, more when uncertain.

MIN-P SAMPLING:
Keep tokens with probability >= min_p × max_probability.
Relative threshold, not absolute.

If max prob is 0.4 and min_p is 0.1:
Keep all tokens with prob >= 0.04

COMBINING METHODS:
Often use temperature + top_p together:
1. Scale logits by temperature
2. Apply top-p to filter
3. Sample from result

Recommended starting points:
- Creative writing: T=0.8, top_p=0.95
- Code generation: T=0.2, top_p=0.9
- Factual QA: T=0.1, top_p=0.9
`,
    diagram: 'sampling_methods'
  },

  quantization: {
    name: 'Quantization',
    shortDescription: 'Reduce precision to fit large models in memory',
    fullDescription: `
PROBLEM: 70B parameters × 2 bytes (FP16) = 140 GB
Even with 128GB memory, we need room for KV cache, activations, etc.

SOLUTION: Use fewer bits per parameter.

PRECISION LEVELS:
- FP32 (32-bit float): Full precision, 4 bytes each
- FP16 (16-bit float): Half precision, 2 bytes each
- INT8 (8-bit int): 1 byte each, ~1% quality loss
- INT4 (4-bit int): 0.5 bytes each, ~5% quality loss

QUANTIZATION FORMULA:
Original value (float): v
Quantized (int): q = round((v - zero_point) / scale)
Reconstructed: v' = q × scale + zero_point

The scale and zero_point are stored alongside quantized values.

GROUP QUANTIZATION:
Instead of one scale for all weights, use one scale per group
(e.g., every 64 or 128 weights). Better accuracy at small cost.

For 4-bit with group size 64:
- 64 weights × 4 bits = 256 bits = 32 bytes
- Plus 2 bytes for scale (FP16)
- Plus 2 bytes for zero point
- Effective: ~4.5 bits per weight

WHAT TO QUANTIZE:
- Weights: Yes! They're fixed, can quantize once
- KV Cache: Sometimes (saves memory, slight quality loss)
- Activations: Usually keep in FP16 (changes every forward pass)

MLX 4-BIT PERFORMANCE:
70B 4-bit on M4 Max (128GB):
- Model size: ~35 GB
- Inference speed: ~15 tok/s
- Quality: ~95% of FP16

This is the sweet spot for local inference!

QUANTIZATION-AWARE TRAINING (QAT):
Train knowing the model will be quantized.
Simulates quantization during training, so the model
learns weights that quantize well.
Better than post-training quantization (PTQ).
`,
    diagram: 'quantization'
  },

  lora: {
    name: 'LoRA Finetuning',
    shortDescription: 'Efficient finetuning by learning low-rank updates',
    fullDescription: `
PROBLEM: Full finetuning 70B requires:
- 140 GB for weights (FP16)
- 280 GB for gradients
- 140 GB for optimizer state (AdamW)
Total: ~560 GB - doesn't fit anywhere!

KEY INSIGHT (from LoRA paper):
Weight updates during finetuning have low "intrinsic rank".
The change ΔW can be approximated by A × B where A and B are small.

THE LORA METHOD:
Original: out = x × W (W is frozen, never updated)
LoRA:     out = x × W + x × A × B (only A, B are trained)

Matrix sizes:
W: [d × d] = e.g., [8192 × 8192] = 67M params (frozen)
A: [d × r] = e.g., [8192 × 16] = 131K params (trained)
B: [r × d] = e.g., [16 × 8192] = 131K params (trained)

PARAMETER REDUCTION:
Original training: 67M parameters
LoRA training: 262K parameters
Reduction: 99.6%!

KEY HYPERPARAMETERS:
- rank (r): Bottleneck dimension (8, 16, 32, 64)
  Higher = more capacity, more memory
- alpha (α): Scaling factor, usually α = r or 2r
  Final update = (α/r) × A × B
- target_modules: Which layers to adapt
  Common: q_proj, v_proj (attention projections)
  More aggressive: all linear layers

INITIALIZATION:
A: Gaussian initialization
B: Zero initialization
This means LoRA starts as identity (no change to original).

MERGING ADAPTERS:
After training, can merge: W_new = W + (α/r) × A × B
Now runs at full speed with no adapter overhead!

ADAPTER STACKING:
Can load multiple adapters for different tasks.
Blend with weights: out = x × W + w₁×A₁×B₁ + w₂×A₂×B₂

SOCRATIC FINETUNING:
We use LoRA to train on patterns detected during discourse.
DA-weighted updates target specific layer behaviors.
`,
    diagram: 'lora_detailed'
  },

  finetuning_pipeline: {
    name: 'Finetuning Pipeline',
    shortDescription: 'How discourse turns become LoRA training and auto-load',
    fullDescription: `
THE CLOSED LOOP:
Discourse → Signals → DA Score → Candidate Queue → LoRA Training → Adapter Loaded → Next Turn Uses Finetuned Model

Each discourse turn flows through this pipeline automatically. No manual steps required once discourse is running.

STEP 1: GENERATE & MEASURE
Each turn produces a response via the MLX server. After generation completes, the system fetches real KV cache signals from /v1/generation_internals. These signals map to 5 neurotransmitter zones across the model's layers.

STEP 2: SCORE WITH DA AGGREGATE
The DA (dopamine-analog) signal scores each turn:
  DA = 0.5 × quality + 0.25 × novelty + 0.25 × coherence

Quality comes from dopamine peak (reward signal). Novelty comes from ACh peak (attention). Coherence comes from serotonin (output stability).

Every turn becomes a training candidate — no binary gate. Weight = DA score, floored at 0.05 so nothing is fully erased. Candidates persist to SQLite.

STEP 3: AUTO-APPLY STEERING
If the emergent model (65th Mind) has confidence > 0.1, a 32-dim steering vector is auto-applied to the MLX server. This shifts the model's cognition emphasis across neurotransmitter zones without changing base weights. Attenuation (0.9^n) prevents feedback runaway within a discourse.

STEP 4: COLLECT BATCH
Default batch size is 32 candidates. The system selects the top candidates by DA score. Variance weighting gives higher importance to specialties where the model is weakest — pushing learning toward frontier zones.

STEP 5: TRAIN LORA
Sends the batch to the Python trainer via /v1/train/socratic. The trainer:
- Builds a weighted dataset (per-example weights from DA signals)
- Applies per-layer LoRA alpha scaling from neurotransmitter zones
- If steering vectors are present, further modulates layer-wise learning rates
- Runs 100 iterations at rank 32, lr 1e-4
- Saves adapter as safetensors

STEP 6: AUTO-LOAD
On success, the adapter is auto-loaded on the server. The next discourse turn runs inference with the finetuned model. No manual intervention needed.

STEP 7: CHAIN
Subsequent training passes the previous adapter as base_adapter. Each training run builds on the last, creating an adapter lineage that tracks the model's learning history.

KEY CONFIG (what reaches the Python trainer):
- learning_rate: 1e-4 (gradient step size)
- iterations: 100 (training steps)
- lora_rank: 32 (decomposition rank)
- lora_alpha: 64.0 (scaling factor)
- lora_layers: 16 (layers receiving LoRA)
- zone_scales: GLU=0.8, GABA=0.6, ACh=1.0, NE=1.2, DA=1.5
  DA-zone layers get 1.5× the learning rate of GABA-zone layers.

TESTING THE PIPELINE:
1. Start MLX server with a model (3B is fastest)
2. Run 4+ discourse turns (lower batch_size for quick testing)
3. Check training_loop_stats — candidates should accumulate
4. Trigger training_loop_train_lora with an output path
5. Verify: before_perplexity > after_perplexity
6. Check /v1/adapters/current — adapter should be loaded
7. Continue discourse — model now uses the finetuned weights
`,
    diagram: 'finetuning_pipeline'
  },

  gradients: {
    name: 'Gradient Descent',
    shortDescription: 'How models learn by following the gradient downhill',
    fullDescription: `
GOAL: Find weights that minimize loss (prediction error).

THE LOSS FUNCTION:
For language models, typically cross-entropy loss:
Loss = -log(probability of correct next token)

If model predicts correct token with 90% probability:
Loss = -log(0.9) = 0.105 (low, good!)

If model predicts correct token with 10% probability:
Loss = -log(0.1) = 2.303 (high, bad!)

THE GRADIENT:
∂Loss/∂w tells us: "If I nudge weight w up a tiny bit,
how much does the loss change?"

- Positive gradient: increasing w increases loss → decrease w
- Negative gradient: increasing w decreases loss → increase w

UPDATE RULE:
w_new = w_old - learning_rate × gradient

The learning rate controls step size:
- Too high: Overshoot, unstable
- Too low: Slow convergence
- Just right: Steady improvement

BACKPROPAGATION:
Compute gradients efficiently using the chain rule.

Forward pass: input → layer1 → layer2 → ... → output → loss
Backward pass: Propagate gradients back through each layer

∂Loss/∂w₁ = ∂Loss/∂out × ∂out/∂layer_n × ... × ∂layer₂/∂w₁

Each layer computes its local gradient and passes it backward.

OPTIMIZER (AdamW):
Simple gradient descent is slow. AdamW improves it:
- Momentum: Average gradients over time (reduces noise)
- Adaptive LR: Different learning rates per parameter
- Weight decay: Regularization to prevent overfitting

LORA GRADIENTS:
Only compute gradients for A and B matrices:
∂Loss/∂A = (∂Loss/∂out) × (x × B^T)
∂Loss/∂B = (A^T × x^T) × (∂Loss/∂out)

Original weights W are frozen - no gradient needed!
This is why LoRA is so memory efficient.
`,
    diagram: 'gradient_descent'
  },

  mlx: {
    name: 'MLX & Apple Silicon',
    shortDescription: 'Apple\'s ML framework optimized for unified memory',
    fullDescription: `
WHY APPLE SILICON FOR LLMs?

Traditional GPU Setup (NVIDIA):
- Separate CPU memory (32-64GB)
- Separate GPU memory (24-80GB HBM)
- PCIe bus between them (~32 GB/s)
- Must copy data between CPU and GPU

Apple Silicon Architecture:
- Unified memory pool (up to 192GB on M2 Ultra)
- CPU, GPU, Neural Engine share same memory
- Memory bandwidth: ~400 GB/s
- No copying needed!

M4 MAX SPECIFICATIONS:
- 40 GPU cores
- 128GB unified memory
- ~400 GB/s memory bandwidth
- 16-core CPU (12 performance + 4 efficiency)

WHY THIS MATTERS FOR LLMs:
LLM inference is memory-bandwidth bound, not compute bound.
Each token generation reads entire model from memory.

70B at 4-bit = 35GB
@ 400 GB/s bandwidth: 35/400 = 87.5ms minimum per token
That's ~11 tokens/second theoretical maximum

In practice, we get ~15 tok/s due to prefetch and caching.

MLX FRAMEWORK FEATURES:
- Lazy evaluation: Build compute graph, execute efficiently
- Unified arrays: Same array works on CPU and GPU
- Automatic differentiation: Gradients computed automatically
- Native quantization: First-class 4-bit, 8-bit support
- LoRA implementation: Efficient adapter training

MEMORY BUDGET (70B on 128GB):
Model weights (4-bit): 35 GB
KV cache (8K context): 2.6 GB
LoRA adapters: 0.5 GB
Gradients + optimizer: 5 GB
Working memory: 5 GB
─────────────────────────
Total: ~48 GB

Remaining: 80 GB for OS, apps, larger context!

This is why M4 Max is ideal for local LLM work:
Can run 70B + train LoRA + run applications simultaneously.
`,
    diagram: 'mlx_architecture'
  },

  parameters: {
    name: 'Parameters (Weights)',
    shortDescription: 'The learned knowledge stored in the model',
    fullDescription: `
Parameters are the numbers the model learned during training.
They don't change during inference - the model uses them to
compute outputs, but doesn't modify them.

WHERE PARAMETERS LIVE:

1. EMBEDDING LAYER (~1B params)
Converts token IDs to vectors.
vocab_size × hidden_dim = 128,256 × 8192 = 1.05B

2. ATTENTION (per layer)
- W_q: hidden × hidden = 8192 × 8192 = 67M
- W_k: hidden × kv_dim = 8192 × 1024 = 8M (GQA)
- W_v: hidden × kv_dim = 8192 × 1024 = 8M
- W_o: hidden × hidden = 8192 × 8192 = 67M
Total per layer: ~150M

3. FEED-FORWARD (per layer)
- W_gate: hidden × ffn = 8192 × 28672 = 235M
- W_up: hidden × ffn = 8192 × 28672 = 235M
- W_down: ffn × hidden = 28672 × 8192 = 235M
Total per layer: ~705M

4. LAYER NORMS (per layer)
- 2 × RMSNorm = 2 × 8192 = 16K
Negligible compared to others

TOTAL FOR 70B:
- Embedding: 1B
- 80 layers × (150M + 705M) = 68.4B
- Output projection: 1B
Total: ~70B parameters

WHAT PARAMETERS ENCODE:
- Embeddings: Word meanings, token relationships
- Attention weights: How to find relevant context
- FFN weights: Pattern matching and transformation
- The weights encode "knowledge" learned from training data

FINETUNING CHANGES PARAMETERS:
When we train, we update parameters to change behavior.
- Full finetuning: Update all 70B (requires 500GB+ memory)
- LoRA: Add small matrices, only train those (20GB memory)

The key insight: We can modify behavior by changing
a tiny fraction of parameters (0.1-1%) while keeping
the vast majority frozen.
`,
    diagram: 'parameters'
  },

  vocabulary: {
    name: 'Vocabulary & Tokens',
    shortDescription: 'How text is converted to numbers the model understands',
    fullDescription: `
The model works with tokens (integers), not raw text.
A tokenizer converts text → tokens and back.

BYTE PAIR ENCODING (BPE):
The algorithm behind modern tokenizers:
1. Start with individual bytes as vocabulary
2. Find most common pair of tokens
3. Merge into new token, add to vocabulary
4. Repeat until vocabulary size reached

Example evolution:
"the" → ['t','h','e'] → ['th','e'] → ['the']

LLAMA 3 VOCABULARY:
Total: 128,256 tokens

- 0-255: Single bytes (UTF-8 compatible)
- 256-1000: Common byte pairs
- 1000-100000: Words and subwords
- 100000-128000: Rare words, special tokens
- 128000-128009: Control tokens

SPECIAL TOKENS:
<|begin_of_text|>: Start of sequence
<|end_of_text|>: End of sequence
<|eot_id|>: End of turn (in chat)
<|start_header_id|>: Begin role header
<|end_header_id|>: End role header

EFFICIENCY MATTERS:
Common words = fewer tokens = faster processing

"The quick brown fox" = 4 tokens
- Each common word is a single token

"Supercalifragilisticexpialidocious" = 6+ tokens
- Rare word split into subword units

Technical terms often tokenize poorly:
"PyTorch" might be ['Py', 'Tor', 'ch'] = 3 tokens

UNICODE HANDLING:
BPE operates on bytes, not characters.
This means ANY text can be tokenized:
- Chinese: 汉字 = bytes → tokens
- Emoji: 👍 = bytes → tokens
- Code: symbols handled correctly

TOKENIZATION ARTIFACTS:
Leading space matters: " hello" ≠ "hello"
This is why prompts sometimes need careful formatting.

The tokenizer is a separate model file (tokenizer.json)
that must match the model's training tokenizer.
`,
    diagram: 'tokenization'
  },

  flash_attention: {
    name: 'Flash Attention',
    shortDescription: 'Memory-efficient attention using tiling',
    fullDescription: `
PROBLEM: Standard attention is O(n²) in memory.
8K context = 8K × 8K = 64M attention weights per head per layer.
For 70B with 64 heads × 80 layers = 327 billion attention weights!

MEMORY HIERARCHY:
GPU has fast SRAM (cache, ~20MB) and slow HBM (main memory, 80GB).
Standard attention:
1. Compute full Q×K^T matrix in HBM
2. Load into SRAM for softmax
3. Store result back to HBM
4. Load again for V multiplication

This causes many HBM reads/writes (slow!).

FLASH ATTENTION INSIGHT:
Never materialize the full N×N attention matrix!
Process in tiles that fit in SRAM.

TILED COMPUTATION:
Divide Q, K, V into blocks that fit in fast SRAM.
For each block of Q:
  For each block of K, V:
    Compute partial attention
    Accumulate result using online softmax

ONLINE SOFTMAX TRICK:
Softmax = exp(x - max) / sum(exp(x - max))
Can compute incrementally:
- Track running max
- Track running sum of exp(x - running_max)
- Adjust when new max found

This allows computing exact softmax without storing full matrix.

MEMORY: O(N) instead of O(N²)
SPEEDUP: 2-4x on GPU (fewer HBM accesses)

FLASH ATTENTION 2 IMPROVEMENTS:
- Better parallelism across sequence length
- Reduced non-matmul FLOPs
- Better work partitioning

FLASH ATTENTION 3:
- Uses Tensor Cores more efficiently
- Pipelining between warps
- Even faster on modern GPUs

MLX EQUIVALENT:
MLX uses Metal's SIMD groups similarly.
Automatic fusion of attention operations.
Benefits from unified memory (no CPU-GPU copies).
`,
    diagram: 'flash_attention'
  },

  rmsnorm: {
    name: 'RMSNorm',
    shortDescription: 'Simplified layer normalization for LLMs',
    fullDescription: `
PROBLEM: Activations can explode or vanish across layers.
Without normalization, deep networks become unstable.

LAYER NORM (Original):
LayerNorm(x) = γ × (x - μ) / √(σ² + ε) + β

Steps:
1. Compute mean μ = mean(x)
2. Compute variance σ² = mean((x - μ)²)
3. Center: x - μ
4. Normalize: divide by √(σ² + ε)
5. Scale and shift: γ × normalized + β

RMSNORM (Modern LLMs):
RMSNorm(x) = γ × x / √(mean(x²) + ε)

Differences:
- NO mean subtraction (skip centering)
- NO β (no learned bias)
- Just scale by RMS (root mean square)

WHY SIMPLER IS BETTER:
1. 15-20% faster (fewer operations)
2. Fewer parameters (no β)
3. Works just as well empirically
4. Easier to parallelize

The key insight: For transformers, centering doesn't help much.
The residual connections already provide implicit centering.

PRE-NORM ARCHITECTURE:
Original transformer: post-norm (normalize after sublayer)
Modern LLMs: pre-norm (normalize before sublayer)

Pre-norm block:
1. x₁ = x + Attention(RMSNorm(x))
2. x₂ = x₁ + FFN(RMSNorm(x₁))

Benefits of pre-norm:
- More stable training
- Better gradient flow
- Can train deeper networks

The residual connection happens AFTER normalization,
so the unnormalized residual flows through.

IMPLEMENTATION:
def rmsnorm(x, gamma, eps=1e-5):
    rms = sqrt(mean(x ** 2) + eps)
    return gamma * x / rms

Very simple, very fast!
`,
    diagram: 'rmsnorm'
  },

  activation_functions: {
    name: 'Activation Functions',
    shortDescription: 'Nonlinearities that give networks their power',
    fullDescription: `
WHY NONLINEARITY?
Without activation functions:
layer1(layer2(x)) = W2 × W1 × x = W_combined × x

Any number of linear layers = one linear layer!
Nonlinearity allows networks to learn complex patterns.

RELU (Rectified Linear Unit):
f(x) = max(0, x)

Pros: Simple, fast, no vanishing gradient for x > 0
Cons: "Dying ReLU" - if x < 0 always, gradient = 0

Used in: Early CNNs, older architectures

GELU (Gaussian Error Linear Unit):
f(x) = x × Φ(x) where Φ is Gaussian CDF

Approximation: f(x) ≈ 0.5x(1 + tanh(√(2/π)(x + 0.044715x³)))

Pros: Smooth, differentiable everywhere
Cons: More computation than ReLU

Used in: GPT, BERT, early transformers

SILU / SWISH (Llama's choice):
f(x) = x × σ(x) where σ is sigmoid

Also written: f(x) = x / (1 + exp(-x))

Pros:
- Self-gated (input determines its own gating)
- Smooth, differentiable
- Non-monotonic (small negatives are slightly negative)

Cons: Slightly slower than ReLU

LLAMA FFN STRUCTURE:
output = W_down(SiLU(W_gate(x)) × W_up(x))

The gating structure:
- W_gate generates gating signal
- SiLU activates the gate
- W_up generates content
- Element-wise multiply gates the content
- W_down projects back

This "gated linear unit" (GLU) variant is powerful because
the model learns what information to pass through.

CHOOSING ACTIVATIONS:
- Image models: Often ReLU or variants (fast)
- Language models: Usually SiLU or GELU (quality)
- The specific choice matters less than architecture
`,
    diagram: 'activation_functions'
  },

  model_sizes: {
    name: 'Model Size Comparison',
    shortDescription: 'Compare 1B, 3B, and 70B model characteristics',
    fullDescription: `
MODEL SPECIFICATIONS:

LLAMA 3.2 1B:
- Parameters: 1.24 billion
- Layers: 16
- Hidden dim: 2048
- Attention heads: 32 (query), 8 (KV)
- FFN dim: 8192
- Context: 128K tokens
- Memory (4-bit): ~0.7 GB

LLAMA 3.2 3B:
- Parameters: 3.21 billion
- Layers: 28
- Hidden dim: 3072
- Attention heads: 24 (query), 8 (KV)
- FFN dim: 8192
- Context: 128K tokens
- Memory (4-bit): ~1.8 GB

LLAMA 3.1 70B:
- Parameters: 70.6 billion
- Layers: 80
- Hidden dim: 8192
- Attention heads: 64 (query), 8 (KV)
- FFN dim: 28672
- Context: 128K tokens
- Memory (4-bit): ~35 GB

USE CASES:
1B: Fast iteration, drafting, hypothesis testing
3B: Balance of speed and capability
70B: Full reasoning, complex tasks

SPECULATIVE DECODING:
1B drafts for 70B verification.
Higher draft acceptance rate → faster overall generation.
`,
    diagram: 'model_comparison'
  }
};

// ===========================================================================
// PART 3: LEARNING PATH AND HELPERS
// ===========================================================================

export const LEARNING_PATH = [
  { concept: 'vocabulary', reason: 'How text becomes numbers' },
  { concept: 'layers', reason: 'How the model processes information' },
  { concept: 'attention', reason: 'How the model focuses on relevant tokens' },
  { concept: 'kv_cache', reason: 'How the model remembers context efficiently' },
  { concept: 'parameters', reason: 'What finetuning actually changes' },
  { concept: 'lora', reason: 'How we efficiently finetune' },
  { concept: 'finetuning_pipeline', reason: 'How to run the full training loop' },
  { concept: 'gradients', reason: 'How learning actually works' },
  { concept: 'sampling', reason: 'How tokens are chosen during generation' },
  { concept: 'rope', reason: 'How position is encoded' },
  { concept: 'flash_attention', reason: 'How attention is made efficient' },
  { concept: 'rmsnorm', reason: 'How activations stay stable' },
  { concept: 'activation_functions', reason: 'What gives networks their power' },
  { concept: 'quantization', reason: 'How to fit large models in memory' },
  { concept: 'mlx', reason: 'Apple Silicon architecture and MLX' },
  { concept: 'speculative_decoding', reason: 'How to speed up generation' },
  { concept: 'model_sizes', reason: 'Comparing model capabilities' }
];

/**
 * Get diagram by name
 */
export function getDiagram(name) {
  return DIAGRAMS[name] || '';
}

/**
 * Get concept explanation
 */
export function getConcept(name) {
  return CONCEPTS[name];
}

/**
 * Get all diagram names
 */
export function getDiagramNames() {
  return Object.keys(DIAGRAMS);
}

/**
 * Get all concept names
 */
export function getConceptNames() {
  return Object.keys(CONCEPTS);
}

/**
 * Search concepts by keyword
 */
export function searchConcepts(query) {
  const lowerQuery = query.toLowerCase();
  return Object.entries(CONCEPTS)
    .filter(([key, concept]) =>
      concept.name.toLowerCase().includes(lowerQuery) ||
      concept.shortDescription.toLowerCase().includes(lowerQuery) ||
      concept.fullDescription.toLowerCase().includes(lowerQuery)
    )
    .map(([key]) => key);
}
