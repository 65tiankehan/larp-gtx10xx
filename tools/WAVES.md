# Wave Log（我们自己的版本，对应他们仓库里的 FPS_WAVE_LOG.md）

判据：**不看截图，看每帧毫秒数与它的分解**。每轮只改一个开关，同一场景跑 3–5 分钟，比较
`ms/frame` 的中位数与 p95，以及 `preparing / copies / on-the-GPU` 三段占比。

采集：`tools\collect-metrics.ps1 -Log <run.out.err> -Out <wave.csv> -Seconds 300`
字段：fps, ms, prep, copies, gpu, draws, pipelines asked/made, waits, refusals, in_use/budget, mesh direct/indirect

## 基线（2026-12-13，GTX 1060 6GB，1280×720，series-s）
| 场景 | draws | ms/frame | 备注 |
|---|---|---|---|
| 室内过场 | ~950 | 41–56 | 24 fps 上下 |
| 夜街 | ~1200–1700 | 56–84 | 12–18 fps |
| 序章院子 | ~4700 | 74–80 | 14 fps |

## 已证伪（不要再试）
- `--stream-budget 1200`：拒绝 7939 万次，永远卡海报。
- `--stream-budget 3600`：进世界 2–3 分钟后撞标题自身断言 `0x80000003 @ +0x2279daa`。
- `LARP_SKIP_INTRO=1` + `LARP_SKIP_BINK=all`：序章出现「任务在演、玩家在任务外」。
- `LARP_MESH_EMU_MB=12`（未定论）：与 stream 3600 同轮撞断言，无法归因，需在 2800 下复测。

## 待测
- `--stream-budget 2400`（README 建议再降 200–400 MB）
- `LARP_AMBIENT_RT=0.7,1.5` + `LARP_AMBIENT=1` + `LARP_PROBE_NEUTRAL=0.5`（亮度）
- `LARP_AMBIENT_ASIDE=1`（加载/卡顿）
- `LARP_SKIP_PIPELINES=<3 hashes>`（加载）
