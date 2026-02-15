# Audio Translation Capability

MLX-Whisper provides high-quality audio transcription and translation on Apple Silicon.

## Overview

- **Package:** `mlx-whisper`
- **Best Model:** `mlx-community/whisper-large-v3-turbo`
- **Capability:** Transcribe + translate 100+ languages to English
- **Hardware:** Optimized for Apple Silicon (M1/M2/M3/M4)

## Quick Start

```bash
# Setup
python3 -m venv /tmp/whisper_env
source /tmp/whisper_env/bin/activate
pip install mlx-whisper

# Translate audio to English
mlx_whisper --model mlx-community/whisper-large-v3-turbo \
  --task translate \
  /path/to/audio.ogg
```

## Supported Formats

- OGG/Opus
- MP3
- WAV
- M4A
- FLAC

## Translation Example

**Source:** Russian audio file (`i1.ogg`, 289KB, ~1 min)

**Output:**
> "Good morning! I don't even know where to start, because my head is still a mess. And... Probably what happened is that for the entire first month my ex was texting me, wanted to meet up, but I didn't want to. And before that, somehow neither of us really cared about it, and... We were just putting off that moment, so to speak.
>
> And then, when I started talking to you, I started going into my personal Telegram less and less, basically almost stopped checking it altogether, and very rarely started replying to friends there..."

**Reference:** `~/Desktop/i1_translation.md`

## Integration with Socratic Tuner

Potential use cases:
1. **Transcribe training audio** - Convert spoken explanations to text for fine-tuning
2. **Multi-language datasets** - Translate foreign audio content to English
3. **Voice-based Socratic dialogues** - Process spoken Q&A sessions

## Supported Languages

Whisper supports 99+ languages including:
- Russian, Ukrainian, Belarusian
- Chinese (Mandarin, Cantonese)
- Japanese, Korean
- Spanish, Portuguese, French, German, Italian
- Arabic, Hebrew, Persian
- Hindi, Bengali, Tamil
- And many more...

## Performance Notes

- `whisper-large-v3-turbo`: Best quality/speed balance
- `whisper-tiny`: Faster but lower accuracy (avoid for translation)
- MLX optimization provides ~2-3x speedup over CPU-only inference

---

*Added: 2026-02-09*
