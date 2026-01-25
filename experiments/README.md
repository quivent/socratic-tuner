# Wave Propagation Experiments

Fast iteration on wave propagation configurations.

## Quick Start

```bash
python3 wave_repl.py
```

```
>>> conv What is entropy?
>>> snap
>>> wave                    # default settings
>>> restore
>>> wave str=8              # stronger
>>> restore
>>> mode delta              # switch to delta firing mode
>>> wave
>>> compare
```

## Parameters (all 0-10 scale)

| Param | Meaning | 0 | 5 | 10 |
|-------|---------|---|---|-----|
| str | Strength | tiny (1e-8) | standard (1e-6) | aggressive (1e-4) |
| spr | Sparsity | all fire | 5% threshold | 10% threshold |
| gran | Granularity | layer (80) | - | head (640) |
| attn | Attention weight | off | blend | full |
| delta | Delta firing | absolute | blend | change only |

## Modes (presets)

| Mode | Description | Settings |
|------|-------------|----------|
| basic | Standard v1 | str=5, spr=0, layer, post |
| sparse | With threshold | str=5, spr=5 |
| fine | KV-head level | gran=10 (640 units) |
| double | Pre+post wave | timing=double |
| delta | Delta firing | delta=10 |
| weighted | Attention-weighted | attn=8 |
| full | Everything | str=5 spr=3 attn=8 delta=5 |

## Commands

```
conv <prompt>     Add conversation turn
snap              Snapshot state
restore           Restore from snapshot
wave [params]     Apply wave (str=5 spr=0 etc)
mode <name>       Switch to preset
tune <p> <v>      Adjust single param
settings          Show current params
compare           Compare results
zone              Show zone signals
save/load <path>  Persist snapshot
clear             Clear results
```

## Examples

```
>>> wave                        # use current settings
>>> wave str=7                  # override strength
>>> wave str=5 spr=3 attn=8    # multiple params
>>> mode delta                  # switch mode
>>> tune gran 10                # adjust one param
```

## Expected Patterns

From 70B empirical validation:
- DA zone (L71-80): ~3.9x GLU baseline
- Late layer concentration: 36% of total delta
- GABA zone (L11-20): Inhibitory (negative delta)

## Files

```
wave_repl.py         Interactive REPL
wave_sweep.py        Batch experiments
validate_signals.py  One-shot validation
```
