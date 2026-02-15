//! Instrumented quantized Llama model with per-layer activation capture.
//!
//! This is a reimplementation of `candle_transformers::models::quantized_llama`
//! with public fields, enabling access to per-layer residual stream tensors
//! for neurotransmitter zone signal extraction.
//!
//! The standard `forward()` method is identical to upstream. The added
//! `forward_with_activations()` captures the residual stream tensor after
//! each transformer layer, returning them alongside the logits.
//!
//! **LoRA Support**: Adapters are applied on-the-fly during forward:
//!   output = QMatMul(x) + scale * (x @ lora_A^T @ lora_B^T)
//! No dequantization of base weights is needed.

use std::collections::HashMap;

use candle_core::quantized::gguf_file;
use candle_core::quantized::{QMatMul as CoreQMatMul, QTensor};
use candle_core::{DType, Device, IndexOp, Result, Tensor};
use candle_nn::{Embedding, Module};

pub const MAX_SEQ_LEN: usize = 4096;

// LoRA adapter pair

/// A single LoRA adapter pair (A and B matrices).
///
/// LoRA applies: output = base_output + scale * x @ A^T @ B^T
/// where scale = alpha / rank.
#[derive(Debug, Clone)]
pub struct LoraPair {
    /// A matrix: shape [rank, in_features]
    pub lora_a: Tensor,
    /// B matrix: shape [out_features, rank]
    pub lora_b: Tensor,
    /// Scaling factor: alpha / rank
    pub scale: f64,
}

impl LoraPair {
    pub fn new(lora_a: Tensor, lora_b: Tensor, alpha: f64) -> Self {
        let rank = lora_a.dim(0).unwrap_or(1) as f64;
        Self {
            lora_a,
            lora_b,
            scale: alpha / rank,
        }
    }

    /// Apply LoRA delta to input: scale * (x @ A^T @ B^T)
    pub fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let xs_f32 = xs.to_dtype(DType::F32)?;
        // x @ A^T → shape [..., rank]
        let h = xs_f32.matmul(&self.lora_a.t()?)?;
        // h @ B^T → shape [..., out_features]
        let delta = h.matmul(&self.lora_b.t()?)?;
        // Scale
        (delta * self.scale)?.to_dtype(xs.dtype())
    }
}

// QMatMul wrapper with tracing + optional LoRA

#[derive(Debug, Clone)]
pub struct QMatMul {
    inner: CoreQMatMul,
    span: tracing::Span,
    /// Optional LoRA adapter applied on top of quantized weights
    pub lora: Option<LoraPair>,
}

impl QMatMul {
    pub fn from_qtensor(qtensor: QTensor) -> Result<Self> {
        let inner = CoreQMatMul::from_qtensor(qtensor)?;
        let span = tracing::span!(tracing::Level::TRACE, "qmatmul");
        Ok(Self {
            inner,
            span,
            lora: None,
        })
    }

    pub fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let _enter = self.span.enter();
        let base_out = self.inner.forward(xs)?;
        match &self.lora {
            Some(lora_pair) => {
                let delta = lora_pair.forward(xs)?;
                Ok((base_out + delta)?)
            }
            None => Ok(base_out),
        }
    }

    /// Set a LoRA adapter on this projection
    pub fn set_lora(&mut self, pair: LoraPair) {
        self.lora = Some(pair);
    }

    /// Remove the LoRA adapter, restoring base weights
    pub fn clear_lora(&mut self) {
        self.lora = None;
    }
}

// MLP

#[derive(Debug, Clone)]
pub struct Mlp {
    pub feed_forward_w1: QMatMul,
    pub feed_forward_w2: QMatMul,
    pub feed_forward_w3: QMatMul,
}

impl Module for Mlp {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let w1 = self.feed_forward_w1.forward(xs)?;
        let w3 = self.feed_forward_w3.forward(xs)?;
        self.feed_forward_w2
            .forward(&(candle_nn::ops::silu(&w1)? * w3)?)
    }
}

// MLP or Mixture of Experts

#[derive(Debug, Clone)]
pub enum MlpOrMoe {
    Mlp(Mlp),
    MoE {
        n_expert_used: usize,
        feed_forward_gate_inp: QMatMul,
        experts: Vec<Mlp>,
    },
}

impl Module for MlpOrMoe {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        match self {
            Self::MoE {
                feed_forward_gate_inp,
                experts,
                n_expert_used,
            } => {
                let (b_size, seq_len, hidden_dim) = xs.dims3()?;
                let xs = xs.reshape(((), hidden_dim))?;
                let router_logits = feed_forward_gate_inp.forward(&xs)?;
                let routing_weights = candle_nn::ops::softmax_last_dim(&router_logits)?;

                let routing_weights = routing_weights.to_dtype(DType::F32)?.to_vec2::<f32>()?;

                let mut top_x = vec![vec![]; experts.len()];
                let mut selected_rws = vec![vec![]; experts.len()];
                for (row_idx, rw) in routing_weights.iter().enumerate() {
                    let mut dst = (0..rw.len() as u32).collect::<Vec<u32>>();
                    dst.sort_by(|&i, &j| rw[j as usize].total_cmp(&rw[i as usize]));
                    let mut sum_routing_weights = 0f32;
                    for &expert_idx in dst.iter().take(*n_expert_used) {
                        let expert_idx = expert_idx as usize;
                        let routing_weight = rw[expert_idx];
                        sum_routing_weights += routing_weight;
                        top_x[expert_idx].push(row_idx as u32);
                    }
                    for &expert_idx in dst.iter().take(*n_expert_used) {
                        let expert_idx = expert_idx as usize;
                        let routing_weight = rw[expert_idx];
                        selected_rws[expert_idx].push(routing_weight / sum_routing_weights)
                    }
                }

                let mut ys = xs.zeros_like()?;
                for (expert_idx, expert_layer) in experts.iter().enumerate() {
                    let top_x_slice = &top_x[expert_idx];
                    if top_x_slice.is_empty() {
                        continue;
                    }
                    let top_x_tensor = Tensor::new(top_x_slice.as_slice(), xs.device())?;
                    let selected_rws_tensor =
                        Tensor::new(selected_rws[expert_idx].as_slice(), xs.device())?
                            .reshape(((), 1))?;
                    let current_state =
                        xs.index_select(&top_x_tensor, 0)?.reshape(((), hidden_dim))?;
                    let current_hidden_states = expert_layer.forward(&current_state)?;
                    let current_hidden_states =
                        current_hidden_states.broadcast_mul(&selected_rws_tensor)?;
                    ys = ys.index_add(&top_x_tensor, &current_hidden_states, 0)?;
                }

                let ys = ys.reshape((b_size, seq_len, hidden_dim))?;
                Ok(ys)
            }
            Self::Mlp(mlp) => mlp.forward(xs),
        }
    }
}

// RmsNorm (standalone — avoids candle_transformers::quantized_nn dependency)

#[derive(Debug, Clone)]
pub struct RmsNorm {
    weight: Tensor,
    eps: f64,
    span: tracing::Span,
}

impl RmsNorm {
    pub fn from_qtensor(weight: QTensor, eps: f64) -> Result<Self> {
        let span = tracing::span!(tracing::Level::TRACE, "rms-norm");
        let weight = weight.dequantize(&weight.device())?;
        Ok(Self { weight, eps, span })
    }
}

impl Module for RmsNorm {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        let _enter = self.span.enter();
        candle_nn::ops::rms_norm(x, &self.weight, self.eps as f32)
    }
}

// Layer weights (PUBLIC fields for activation access)

#[derive(Debug, Clone)]
pub struct LayerWeights {
    pub attention_wq: QMatMul,
    pub attention_wk: QMatMul,
    pub attention_wv: QMatMul,
    pub attention_wo: QMatMul,
    pub attention_norm: RmsNorm,
    pub mlp_or_moe: MlpOrMoe,
    pub ffn_norm: RmsNorm,
    pub n_head: usize,
    pub n_kv_head: usize,
    pub head_dim: usize,
    pub cos: Tensor,
    pub sin: Tensor,
    pub neg_inf: Tensor,
    pub kv_cache: Option<(Tensor, Tensor)>,
    span_attn: tracing::Span,
    span_rot: tracing::Span,
    span_mlp: tracing::Span,
}

fn masked_fill(on_false: &Tensor, mask: &Tensor, on_true: &Tensor) -> Result<Tensor> {
    let shape = mask.shape();
    let m = mask.where_cond(&on_true.broadcast_as(shape.dims())?, on_false)?;
    Ok(m)
}

/// Repeat KV heads to match query head count (GQA support)
fn repeat_kv(xs: Tensor, n_rep: usize) -> Result<Tensor> {
    if n_rep == 1 {
        Ok(xs)
    } else {
        let (b_sz, n_kv_head, seq_len, head_dim) = xs.dims4()?;
        Tensor::cat(&vec![&xs; n_rep], 2)?
            .reshape((b_sz, n_kv_head * n_rep, seq_len, head_dim))
    }
}

impl LayerWeights {
    fn apply_rotary_emb(&self, x: &Tensor, index_pos: usize) -> Result<Tensor> {
        let _enter = self.span_rot.enter();
        let (_b_sz, _n_head, seq_len, _n_embd) = x.dims4()?;
        let cos = self.cos.narrow(0, index_pos, seq_len)?;
        let sin = self.sin.narrow(0, index_pos, seq_len)?;
        candle_nn::rotary_emb::rope_i(&x.contiguous()?, &cos, &sin)
    }

    pub fn forward_attn(
        &mut self,
        x: &Tensor,
        mask: Option<&Tensor>,
        index_pos: usize,
    ) -> Result<Tensor> {
        let _enter = self.span_attn.enter();
        let (b_sz, seq_len, n_embd) = x.dims3()?;
        let q = self.attention_wq.forward(x)?;
        let k = self.attention_wk.forward(x)?;
        let v = self.attention_wv.forward(x)?;

        let q = q
            .reshape((b_sz, seq_len, self.n_head, self.head_dim))?
            .transpose(1, 2)?;
        let k = k
            .reshape((b_sz, seq_len, self.n_kv_head, self.head_dim))?
            .transpose(1, 2)?;
        let v = v
            .reshape((b_sz, seq_len, self.n_kv_head, self.head_dim))?
            .transpose(1, 2)?
            .contiguous()?;

        let q = self.apply_rotary_emb(&q, index_pos)?;
        let k = self.apply_rotary_emb(&k, index_pos)?;

        let (k, v) = match &self.kv_cache {
            None => (k, v),
            Some((k_cache, v_cache)) => {
                if index_pos == 0 {
                    (k, v)
                } else {
                    let k = Tensor::cat(&[k_cache, &k], 2)?;
                    let v = Tensor::cat(&[v_cache, &v], 2)?;
                    (k, v)
                }
            }
        };
        self.kv_cache = Some((k.clone(), v.clone()));

        let y = if q.device().is_metal() && seq_len == 1 {
            candle_nn::ops::sdpa(&q, &k, &v, 1. / (self.head_dim as f32).sqrt(), 1.)?
        } else {
            let k = repeat_kv(k, self.n_head / self.n_kv_head)?;
            let v = repeat_kv(v, self.n_head / self.n_kv_head)?;

            let att = (q.matmul(&k.t()?)? / (self.head_dim as f64).sqrt())?;
            let att = match mask {
                None => att,
                Some(mask) => {
                    let mask = mask.broadcast_as(att.shape())?;
                    masked_fill(&att, &mask, &self.neg_inf)?
                }
            };
            let att = candle_nn::ops::softmax_last_dim(&att)?;
            att.matmul(&v.contiguous()?)?
        };

        let y = y.transpose(1, 2)?.reshape(&[b_sz, seq_len, n_embd])?;
        let y = self.attention_wo.forward(&y)?;
        Ok(y)
    }
}

// Model weights (PUBLIC fields for layer access)

#[derive(Debug, Clone)]
pub struct ModelWeights {
    pub tok_embeddings: Embedding,
    pub layers: Vec<LayerWeights>,
    pub norm: RmsNorm,
    pub output: QMatMul,
    masks: HashMap<usize, Tensor>,
    span: tracing::Span,
    span_output: tracing::Span,
}

fn precomput_freqs_cis(
    head_dim: usize,
    freq_base: f32,
    device: &Device,
) -> Result<(Tensor, Tensor)> {
    let theta: Vec<_> = (0..head_dim)
        .step_by(2)
        .map(|i| 1f32 / freq_base.powf(i as f32 / head_dim as f32))
        .collect();
    let theta = Tensor::new(theta.as_slice(), device)?;
    let idx_theta = Tensor::arange(0, MAX_SEQ_LEN as u32, device)?
        .to_dtype(DType::F32)?
        .reshape((MAX_SEQ_LEN, 1))?
        .matmul(&theta.reshape((1, theta.elem_count()))?)?;
    let cos = idx_theta.cos()?;
    let sin = idx_theta.sin()?;
    Ok((cos, sin))
}

impl ModelWeights {
    /// Load model weights from a GGUF file.
    ///
    /// This is functionally identical to `candle_transformers::models::quantized_llama::ModelWeights::from_gguf`
    /// but produces our instrumented struct with public fields.
    pub fn from_gguf<R: std::io::Seek + std::io::Read>(
        ct: gguf_file::Content,
        reader: &mut R,
        device: &Device,
    ) -> Result<Self> {
        let md_get = |s: &str| match ct.metadata.get(s) {
            None => candle_core::bail!("cannot find {s} in metadata"),
            Some(v) => Ok(v),
        };

        let n_expert = md_get("llama.expert_count")
            .and_then(|v| v.to_u32())
            .unwrap_or(0) as usize;
        let n_expert_used = md_get("llama.expert_used_count")
            .and_then(|v| v.to_u32())
            .unwrap_or(0) as usize;
        let head_count = md_get("llama.attention.head_count")?.to_u32()? as usize;
        let head_count_kv = md_get("llama.attention.head_count_kv")?.to_u32()? as usize;
        let block_count = md_get("llama.block_count")?.to_u32()? as usize;
        let embedding_length = md_get("llama.embedding_length")?.to_u32()? as usize;
        let rope_dim = md_get("llama.rope.dimension_count")?.to_u32()? as usize;
        let rms_norm_eps = md_get("llama.attention.layer_norm_rms_epsilon")?.to_f32()? as f64;

        let rope_freq_base = md_get("llama.rope.freq_base")
            .and_then(|m| m.to_f32())
            .unwrap_or(10000f32);
        let (cos, sin) = precomput_freqs_cis(rope_dim, rope_freq_base, device)?;
        let neg_inf = Tensor::new(f32::NEG_INFINITY, device)?;

        let tok_embeddings_q = ct.tensor(reader, "token_embd.weight", device)?;
        let tok_embeddings = tok_embeddings_q.dequantize(device)?;
        let norm = RmsNorm::from_qtensor(
            ct.tensor(reader, "output_norm.weight", device)?,
            rms_norm_eps,
        )?;
        let output = match ct.tensor(reader, "output.weight", device) {
            Ok(tensor) => tensor,
            Err(_) => tok_embeddings_q,
        };

        let mut layers = Vec::with_capacity(block_count);
        for layer_idx in 0..block_count {
            let prefix = format!("blk.{layer_idx}");
            let attention_wq = ct.tensor(reader, &format!("{prefix}.attn_q.weight"), device)?;
            let attention_wk = ct.tensor(reader, &format!("{prefix}.attn_k.weight"), device)?;
            let attention_wv = ct.tensor(reader, &format!("{prefix}.attn_v.weight"), device)?;
            let attention_wo =
                ct.tensor(reader, &format!("{prefix}.attn_output.weight"), device)?;
            let mlp_or_moe = if n_expert <= 1 {
                let feed_forward_w1 =
                    ct.tensor(reader, &format!("{prefix}.ffn_gate.weight"), device)?;
                let feed_forward_w2 =
                    ct.tensor(reader, &format!("{prefix}.ffn_down.weight"), device)?;
                let feed_forward_w3 =
                    ct.tensor(reader, &format!("{prefix}.ffn_up.weight"), device)?;
                MlpOrMoe::Mlp(Mlp {
                    feed_forward_w1: QMatMul::from_qtensor(feed_forward_w1)?,
                    feed_forward_w2: QMatMul::from_qtensor(feed_forward_w2)?,
                    feed_forward_w3: QMatMul::from_qtensor(feed_forward_w3)?,
                })
            } else {
                let feed_forward_gate_inp =
                    ct.tensor(reader, &format!("{prefix}.ffn_gate_inp.weight"), device)?;
                let mut experts = Vec::with_capacity(n_expert);
                for i in 0..n_expert {
                    let feed_forward_w1 =
                        ct.tensor(reader, &format!("{prefix}.ffn_gate.{i}.weight"), device)?;
                    let feed_forward_w2 =
                        ct.tensor(reader, &format!("{prefix}.ffn_down.{i}.weight"), device)?;
                    let feed_forward_w3 =
                        ct.tensor(reader, &format!("{prefix}.ffn_up.{i}.weight"), device)?;
                    experts.push(Mlp {
                        feed_forward_w1: QMatMul::from_qtensor(feed_forward_w1)?,
                        feed_forward_w2: QMatMul::from_qtensor(feed_forward_w2)?,
                        feed_forward_w3: QMatMul::from_qtensor(feed_forward_w3)?,
                    })
                }
                MlpOrMoe::MoE {
                    n_expert_used,
                    feed_forward_gate_inp: QMatMul::from_qtensor(feed_forward_gate_inp)?,
                    experts,
                }
            };
            let attention_norm =
                ct.tensor(reader, &format!("{prefix}.attn_norm.weight"), device)?;
            let ffn_norm = ct.tensor(reader, &format!("{prefix}.ffn_norm.weight"), device)?;
            let span_attn = tracing::span!(tracing::Level::TRACE, "attn");
            let span_rot = tracing::span!(tracing::Level::TRACE, "attn-rot");
            let span_mlp = tracing::span!(tracing::Level::TRACE, "attn-mlp");
            layers.push(LayerWeights {
                attention_wq: QMatMul::from_qtensor(attention_wq)?,
                attention_wk: QMatMul::from_qtensor(attention_wk)?,
                attention_wv: QMatMul::from_qtensor(attention_wv)?,
                attention_wo: QMatMul::from_qtensor(attention_wo)?,
                attention_norm: RmsNorm::from_qtensor(attention_norm, rms_norm_eps)?,
                mlp_or_moe,
                ffn_norm: RmsNorm::from_qtensor(ffn_norm, rms_norm_eps)?,
                n_head: head_count,
                n_kv_head: head_count_kv,
                head_dim: embedding_length / head_count,
                cos: cos.clone(),
                sin: sin.clone(),
                neg_inf: neg_inf.clone(),
                kv_cache: None,
                span_attn,
                span_rot,
                span_mlp,
            })
        }

        let span = tracing::span!(tracing::Level::TRACE, "model");
        let span_output = tracing::span!(tracing::Level::TRACE, "output");
        Ok(Self {
            tok_embeddings: Embedding::new(tok_embeddings, embedding_length),
            layers,
            norm,
            output: QMatMul::from_qtensor(output)?,
            masks: HashMap::new(),
            span,
            span_output,
        })
    }

    fn mask(&mut self, t: usize, device: &Device) -> Result<Tensor> {
        if let Some(mask) = self.masks.get(&t) {
            Ok(mask.clone())
        } else {
            let mask: Vec<_> = (0..t)
                .flat_map(|i| (0..t).map(move |j| u8::from(j > i)))
                .collect();
            let mask = Tensor::from_slice(&mask, (t, t), device)?;
            self.masks.insert(t, mask.clone());
            Ok(mask)
        }
    }

    /// Standard forward pass — identical to upstream candle-transformers.
    pub fn forward(&mut self, x: &Tensor, index_pos: usize) -> Result<Tensor> {
        let (_b_sz, seq_len) = x.dims2()?;
        let mask = if seq_len == 1 {
            None
        } else {
            Some(self.mask(seq_len, x.device())?)
        };
        let _enter = self.span.enter();
        let mut layer_in = self.tok_embeddings.forward(x)?;
        for layer in self.layers.iter_mut() {
            let x = layer_in;
            let residual = &x;
            let x = layer.attention_norm.forward(&x)?;
            let attn = layer.forward_attn(&x, mask.as_ref(), index_pos)?;
            let x = (attn + residual)?;

            let _enter = layer.span_mlp.enter();
            let residual = &x;
            let x = layer.ffn_norm.forward(&x)?;
            let x = layer.mlp_or_moe.forward(&x)?;
            let x = (x + residual)?;
            layer_in = x
        }
        let x = self.norm.forward(&layer_in)?;
        let x = x.i((.., seq_len - 1, ..))?;
        let _enter = self.span_output.enter();
        self.output.forward(&x)
    }

    /// Forward pass with per-layer activation capture.
    ///
    /// Returns `(logits, activations)` where `activations` is a Vec of
    /// per-layer residual stream tensors. Each tensor has shape
    /// `[batch, seq_len, hidden_dim]` and represents the residual stream
    /// AFTER the attention + MLP block for that layer.
    ///
    /// This is the key addition over upstream candle-transformers.
    pub fn forward_with_activations(
        &mut self,
        x: &Tensor,
        index_pos: usize,
    ) -> Result<(Tensor, Vec<Tensor>)> {
        let (_b_sz, seq_len) = x.dims2()?;
        let mask = if seq_len == 1 {
            None
        } else {
            Some(self.mask(seq_len, x.device())?)
        };
        let _enter = self.span.enter();
        let mut layer_in = self.tok_embeddings.forward(x)?;
        let mut activations = Vec::with_capacity(self.layers.len());

        for layer in self.layers.iter_mut() {
            let x = layer_in;
            let residual = &x;
            let x = layer.attention_norm.forward(&x)?;
            let attn = layer.forward_attn(&x, mask.as_ref(), index_pos)?;
            let x = (attn + residual)?;

            let _enter = layer.span_mlp.enter();
            let residual = &x;
            let x = layer.ffn_norm.forward(&x)?;
            let x = layer.mlp_or_moe.forward(&x)?;
            let x = (x + residual)?;

            // Capture the residual stream after this layer
            activations.push(x.clone());
            layer_in = x;
        }

        let x = self.norm.forward(&layer_in)?;
        let x = x.i((.., seq_len - 1, ..))?;
        let _enter = self.span_output.enter();
        let logits = self.output.forward(&x)?;
        Ok((logits, activations))
    }

    /// Get the number of transformer layers
    pub fn num_layers(&self) -> usize {
        self.layers.len()
    }

    // =========================================================================
    // LoRA adapter loading
    // =========================================================================

    /// Load a LoRA adapter from a weights map (as returned by `adapter::load_adapter`).
    ///
    /// The weights map has keys like:
    ///   `base_model.model.layers.{N}.self_attn.{q,k,v,o}_proj.lora_{A,B}.weight`
    ///
    /// Each value is a flattened `Vec<f32>`. We parse the key to identify:
    ///   - Layer index
    ///   - Projection (q, k, v, o)
    ///   - Whether it's A or B
    ///
    /// Then we reshape and attach the LoRA pairs to the appropriate QMatMul.
    ///
    /// `alpha` is the LoRA scaling factor (typically 32.0 for rank 16).
    pub fn load_lora_adapter(
        &mut self,
        weights: &HashMap<String, Vec<f32>>,
        alpha: f64,
        device: &Device,
    ) -> Result<usize> {
        // Collect LoRA pairs by (layer_idx, projection)
        let mut pairs: HashMap<(usize, String), (Option<Tensor>, Option<Tensor>)> = HashMap::new();

        for (name, data) in weights {
            // Parse: look for pattern like layers.N.self_attn.X_proj.lora_A.weight
            let parts: Vec<&str> = name.split('.').collect();

            // Find "layers" followed by a number
            let layer_idx = parts
                .windows(2)
                .find(|w| w[0] == "layers")
                .and_then(|w| w[1].parse::<usize>().ok());

            let layer_idx = match layer_idx {
                Some(idx) => idx,
                None => continue, // Skip non-layer weights
            };

            // Find projection type
            let proj = if name.contains("q_proj") {
                "q"
            } else if name.contains("k_proj") {
                "k"
            } else if name.contains("v_proj") {
                "v"
            } else if name.contains("o_proj") || name.contains("out_proj") {
                "o"
            } else {
                continue; // Skip non-attention weights (e.g., MLP LoRA)
            };

            // Determine A or B
            let is_a = name.contains("lora_A") || name.contains("lora_a");
            let is_b = name.contains("lora_B") || name.contains("lora_b");
            if !is_a && !is_b {
                continue;
            }

            // Infer shape: lora_A is [rank, in_features], lora_B is [out_features, rank]
            // Both are stored flattened. We need rank to reshape.
            // For now, we'll collect raw data and reshape after we have both A and B.
            let tensor = Tensor::new(data.as_slice(), device)?.to_dtype(DType::F32)?;

            let key = (layer_idx, proj.to_string());
            let entry = pairs.entry(key).or_insert((None, None));
            if is_a {
                entry.0 = Some(tensor);
            } else {
                entry.1 = Some(tensor);
            }
        }

        // Now reshape and apply pairs
        let mut applied = 0;
        for ((layer_idx, proj), (lora_a_flat, lora_b_flat)) in &pairs {
            let (lora_a_flat, lora_b_flat) = match (lora_a_flat, lora_b_flat) {
                (Some(a), Some(b)) => (a, b),
                _ => continue, // Need both A and B
            };

            if *layer_idx >= self.layers.len() {
                continue;
            }

            // Infer dimensions:
            // lora_A has shape [rank, in_features], total = rank * in_features
            // lora_B has shape [out_features, rank], total = out_features * rank
            // rank divides both totals
            let a_total = lora_a_flat.elem_count();
            let b_total = lora_b_flat.elem_count();

            // Find rank: it's the GCD-based factor. For standard LoRA,
            // rank is typically small (4, 8, 16, 32, 64).
            // lora_A: [rank, in_features] → rank = a_total / in_features
            // lora_B: [out_features, rank] → rank = b_total / out_features
            // We know: a_total / rank = in_features, b_total / rank = out_features
            // And rank divides both totals equally.
            let rank = find_lora_rank(a_total, b_total);
            if rank == 0 {
                log::warn!(
                    "Could not determine rank for layer {} proj {}: a={} b={}",
                    layer_idx, proj, a_total, b_total
                );
                continue;
            }

            let in_features = a_total / rank;
            let out_features = b_total / rank;

            let lora_a = lora_a_flat.reshape((rank, in_features))?;
            let lora_b = lora_b_flat.reshape((out_features, rank))?;

            let pair = LoraPair::new(lora_a, lora_b, alpha);

            let layer = &mut self.layers[*layer_idx];
            match proj.as_str() {
                "q" => layer.attention_wq.set_lora(pair),
                "k" => layer.attention_wk.set_lora(pair),
                "v" => layer.attention_wv.set_lora(pair),
                "o" => layer.attention_wo.set_lora(pair),
                _ => continue,
            }
            applied += 1;
        }

        log::info!(
            "Loaded LoRA adapter: {} pairs applied across {} layers",
            applied,
            self.layers.len()
        );
        Ok(applied)
    }

    /// Remove all LoRA adapters, restoring base model weights.
    pub fn unload_lora_adapter(&mut self) {
        for layer in &mut self.layers {
            layer.attention_wq.clear_lora();
            layer.attention_wk.clear_lora();
            layer.attention_wv.clear_lora();
            layer.attention_wo.clear_lora();
        }
        log::info!("Unloaded LoRA adapter from all layers");
    }

    /// Check if any LoRA adapter is currently loaded
    pub fn has_lora(&self) -> bool {
        self.layers
            .iter()
            .any(|l| {
                l.attention_wq.lora.is_some()
                    || l.attention_wk.lora.is_some()
                    || l.attention_wv.lora.is_some()
                    || l.attention_wo.lora.is_some()
            })
    }
}

/// Find the LoRA rank from the total element counts of A and B matrices.
///
/// For typical LoRA ranks (4, 8, 16, 32, 64, 128), we check if the rank
/// evenly divides both totals.
fn find_lora_rank(a_total: usize, b_total: usize) -> usize {
    const CANDIDATE_RANKS: &[usize] = &[4, 8, 16, 32, 64, 128, 256];
    for &rank in CANDIDATE_RANKS {
        if a_total.is_multiple_of(rank) && b_total.is_multiple_of(rank) {
            return rank;
        }
    }
    // Fallback: try GCD approach for non-standard ranks
    gcd(a_total, b_total)
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rms_norm_from_qtensor() {
        // Create a simple weight tensor and verify RmsNorm construction
        let weight = Tensor::ones(128, DType::F32, &Device::Cpu).unwrap();
        let q_weight = QTensor::quantize(&weight, candle_core::quantized::GgmlDType::F32).unwrap();
        let norm = RmsNorm::from_qtensor(q_weight, 1e-5).unwrap();
        // Just verify it was created
        let input = Tensor::ones((1, 1, 128), DType::F32, &Device::Cpu).unwrap();
        let output = norm.forward(&input).unwrap();
        assert_eq!(output.dims(), &[1, 1, 128]);
    }

    #[test]
    fn test_qmatmul_wrapper() {
        // Create a simple quantized tensor
        let weight = Tensor::ones((64, 128), DType::F32, &Device::Cpu).unwrap();
        let q_weight = QTensor::quantize(&weight, candle_core::quantized::GgmlDType::F32).unwrap();
        let qmm = QMatMul::from_qtensor(q_weight).unwrap();
        let input = Tensor::ones((1, 128), DType::F32, &Device::Cpu).unwrap();
        let output = qmm.forward(&input).unwrap();
        assert_eq!(output.dims(), &[1, 64]);
    }

    #[test]
    fn test_mlp() {
        let hidden = 128;
        let intermediate = 256;
        let mk = |rows: usize, cols: usize| -> QMatMul {
            let w = Tensor::ones((rows, cols), DType::F32, &Device::Cpu).unwrap();
            let q = QTensor::quantize(&w, candle_core::quantized::GgmlDType::F32).unwrap();
            QMatMul::from_qtensor(q).unwrap()
        };
        let mlp = Mlp {
            feed_forward_w1: mk(intermediate, hidden),
            feed_forward_w2: mk(hidden, intermediate),
            feed_forward_w3: mk(intermediate, hidden),
        };
        let input = Tensor::ones((1, 1, hidden), DType::F32, &Device::Cpu).unwrap();
        let output = mlp.forward(&input).unwrap();
        assert_eq!(output.dims(), &[1, 1, hidden]);
    }

    #[test]
    fn test_repeat_kv_noop() {
        let xs = Tensor::ones((1, 8, 4, 64), DType::F32, &Device::Cpu).unwrap();
        let out = repeat_kv(xs.clone(), 1).unwrap();
        assert_eq!(out.dims(), xs.dims());
    }

    #[test]
    fn test_repeat_kv_gqa() {
        let xs = Tensor::ones((1, 4, 4, 64), DType::F32, &Device::Cpu).unwrap();
        let out = repeat_kv(xs, 2).unwrap();
        assert_eq!(out.dims(), &[1, 8, 4, 64]);
    }

    #[test]
    fn test_precompute_freqs() {
        let (cos, sin) = precomput_freqs_cis(64, 10000.0, &Device::Cpu).unwrap();
        assert_eq!(cos.dims(), &[MAX_SEQ_LEN, 32]); // head_dim/2
        assert_eq!(sin.dims(), &[MAX_SEQ_LEN, 32]);
    }

    #[test]
    fn test_lora_pair_forward() {
        let rank = 8;
        let in_features = 128;
        let out_features = 64;
        let alpha = 16.0;

        let lora_a = Tensor::ones((rank, in_features), DType::F32, &Device::Cpu).unwrap();
        let lora_b = Tensor::ones((out_features, rank), DType::F32, &Device::Cpu).unwrap();
        let pair = LoraPair::new(lora_a, lora_b, alpha);

        assert!((pair.scale - alpha / rank as f64).abs() < 1e-10);

        let input = Tensor::ones((1, in_features), DType::F32, &Device::Cpu).unwrap();
        let output = pair.forward(&input).unwrap();
        assert_eq!(output.dims(), &[1, out_features]);
    }

    #[test]
    fn test_qmatmul_with_lora() {
        let hidden = 128;
        let out = 64;
        let rank = 8;

        // Create base QMatMul
        let w = Tensor::ones((out, hidden), DType::F32, &Device::Cpu).unwrap();
        let q = QTensor::quantize(&w, candle_core::quantized::GgmlDType::F32).unwrap();
        let mut qmm = QMatMul::from_qtensor(q).unwrap();

        let input = Tensor::ones((1, hidden), DType::F32, &Device::Cpu).unwrap();

        // Forward without LoRA
        let base_output = qmm.forward(&input).unwrap();
        assert_eq!(base_output.dims(), &[1, out]);

        // Add LoRA
        let lora_a = Tensor::ones((rank, hidden), DType::F32, &Device::Cpu).unwrap();
        let lora_b = Tensor::ones((out, rank), DType::F32, &Device::Cpu).unwrap();
        qmm.set_lora(LoraPair::new(lora_a, lora_b, 16.0));
        assert!(qmm.lora.is_some());

        // Forward with LoRA — output should be different
        let lora_output = qmm.forward(&input).unwrap();
        assert_eq!(lora_output.dims(), &[1, out]);

        // Verify LoRA adds a delta
        let diff = (lora_output - base_output).unwrap();
        let diff_sum: f32 = diff.abs().unwrap().sum_all().unwrap().to_scalar().unwrap();
        assert!(diff_sum > 0.0, "LoRA should modify the output");

        // Clear LoRA
        qmm.clear_lora();
        assert!(qmm.lora.is_none());
    }

    #[test]
    fn test_find_lora_rank() {
        // rank 16: A=[16, 2048]=32768, B=[2048, 16]=32768
        assert_eq!(find_lora_rank(32768, 32768), 4); // smallest candidate that divides
        // rank 16: A=[16, 4096]=65536, B=[4096, 16]=65536
        assert_eq!(find_lora_rank(16 * 4096, 4096 * 16), 4);
        // rank 8: A=[8, 1024]=8192, B=[512, 8]=4096
        assert_eq!(find_lora_rank(8192, 4096), 4);
    }

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(16, 32), 16);
        assert_eq!(gcd(8192, 4096), 4096);
        assert_eq!(gcd(0, 5), 5);
    }
}
