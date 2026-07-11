#!/usr/bin/env python3
"""
Fine-tune Qwen 3.5 27B on the Gemma Studio corpus.

Modes:
  --mode lora      LoRA r=128 on single GH200 (96 GB) — default
  --mode full      Full fine-tune — requires 2x GH200 via torchrun/ZeRO-3

Usage:
  # LoRA (single GH200):
  python train_qwen27b.py --corpus scripts/corpus_augmented.jsonl

  # Full fine-tune (2x GH200):
  torchrun --nproc_per_node=2 train_qwen27b.py --mode full --corpus scripts/corpus_augmented.jsonl

Memory footprint:
  LoRA r=128  single GH200:  ~62 GB (fits 96 GB)
  Full FT     2x GH200:      ~70 GB/node with ZeRO-3 (fits 192 GB)
"""
import argparse
import json
import os
from pathlib import Path

import torch
from datasets import Dataset
from peft import LoraConfig, TaskType, get_peft_model
from transformers import (
    AutoModelForCausalLM,
    AutoTokenizer,
    BitsAndBytesConfig,
    TrainingArguments,
)
from trl import SFTConfig, SFTTrainer

MODEL_ID   = "Qwen/Qwen3.5-27B-Instruct"
OUTPUT_DIR = Path(__file__).parent.parent / "checkpoints" / "qwen27b-socratic"


def load_corpus(path: str) -> Dataset:
    records = []
    for line in Path(path).read_text().splitlines():
        line = line.strip()
        if not line:
            continue
        r = json.loads(line)
        records.append({"messages": r["messages"]})
    return Dataset.from_list(records)


def lora_config() -> LoraConfig:
    return LoraConfig(
        task_type=TaskType.CAUSAL_LM,
        r=128,
        lora_alpha=128,
        lora_dropout=0.0,
        bias="none",
        target_modules=[
            "q_proj", "k_proj", "v_proj", "o_proj",
            "gate_proj", "up_proj", "down_proj",
        ],
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--mode",   default="lora", choices=["lora", "full"])
    parser.add_argument("--corpus", default="scripts/corpus_augmented.jsonl")
    parser.add_argument("--epochs", type=int, default=3)
    parser.add_argument("--lr",     type=float, default=2e-4)
    parser.add_argument("--max_seq_len", type=int, default=2048)
    args = parser.parse_args()

    is_full = args.mode == "full"

    tokenizer = AutoTokenizer.from_pretrained(MODEL_ID, trust_remote_code=True)
    tokenizer.pad_token = tokenizer.eos_token
    tokenizer.padding_side = "right"

    print(f"Mode: {args.mode} | epochs: {args.epochs} | lr: {args.lr}")

    if is_full:
        # Full fine-tune: needs ZeRO-3 config (deepspeed_config.json)
        # Each GH200 gets sharded weights+grads+optimizer via ZeRO-3
        model = AutoModelForCausalLM.from_pretrained(
            MODEL_ID,
            torch_dtype=torch.bfloat16,
            trust_remote_code=True,
            use_cache=False,
        )
    else:
        # LoRA: load in bf16, apply LoRA on top
        model = AutoModelForCausalLM.from_pretrained(
            MODEL_ID,
            torch_dtype=torch.bfloat16,
            trust_remote_code=True,
            use_cache=False,
        )
        model = get_peft_model(model, lora_config())
        model.print_trainable_parameters()

    dataset = load_corpus(args.corpus)
    print(f"Dataset: {len(dataset)} conversations loaded")

    training_args = SFTConfig(
        output_dir=str(OUTPUT_DIR),
        num_train_epochs=args.epochs,
        per_device_train_batch_size=1,
        gradient_accumulation_steps=8,
        learning_rate=args.lr,
        lr_scheduler_type="cosine",
        warmup_ratio=0.05,
        bf16=True,
        fp16=False,
        gradient_checkpointing=True,
        gradient_checkpointing_kwargs={"use_reentrant": False},
        optim="adamw_bnb_8bit",
        logging_steps=10,
        save_strategy="epoch",
        save_total_limit=2,
        dataloader_num_workers=4,
        report_to="none",
        # packing fills each 2048-token window with multiple conversations
        packing=True,
        max_seq_length=args.max_seq_len,
        # deepspeed config required for full fine-tune (2x GH200)
        deepspeed="scripts/deepspeed_zero3.json" if is_full else None,
    )

    trainer = SFTTrainer(
        model=model,
        args=training_args,
        train_dataset=dataset,
        tokenizer=tokenizer,
    )

    print("Starting training...")
    trainer.train()

    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    if is_full:
        model.save_pretrained(OUTPUT_DIR / "final")
    else:
        model.save_pretrained(OUTPUT_DIR / "lora-adapters")
    tokenizer.save_pretrained(OUTPUT_DIR / "final")
    print(f"Saved to {OUTPUT_DIR}")


if __name__ == "__main__":
    main()
