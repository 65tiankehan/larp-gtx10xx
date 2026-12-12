# Fork 说明：mesh 模拟 + 我们的补丁（larpcity / nomesh-patch 血统）

上游：`cgz12345/larp-nomesh-patch`（GPL-3.0-or-later，mesh 着色器模拟），
基线提交 `f9dec3c`；本仓库在它之上打补丁，不改上游作者署名。

## 已完成
- `patch 1`（`9dbe4e6`）：`soft_rt` —— 保留控制台自己的 BVH 遍历（`sites/plan.rs::plan()` 直接 `return None`），
  由 `intersect.rs` 的 ALU 实现 `image_bvh_intersect_ray`。开关 `LARP_SOFT_RT=0` 可关。
  在 GTX 1060 上这会带来大量 `WARN larp_gpu::rt: … runs with its walks of the console's structures`，
  属于预期（主机没有硬件光追，走软件遍历）。

## 已验证的运行时参数（GTX 1060 6 GB / 16 GB RAM，2026-12-13 实测）
```
LARP_RESOLUTION=1280x720          # 默认是标题自选 4K，6GB 卡会被流式挤死
LARP_MESH_EMU_GUARD_POS=1         # NVIDIA 上默认关；开了以后「巨大三角楔子/半透明白板」消失
LARP_PACK_COPIES=1
LARP_ALIAS_SHARE=1
LARP_PIPELINE_THREADS=3
larp.exe run "<标题 exe>" --console series-s --execute \
    --card-budget 4600 --stream-budget 3600
```
一次性结果（同一台机器，同一场景）：
| 配置 | refusals | fps | 显存 | 画面 |
|---|---|---|---|---|
| 4K + card3600/stream2800 | 8050 次 / 1161 MB | 10–12 | 4904/5261 | 盒子化、悬空大板、黑地面 |
| 720p + card4600/stream3600 + GUARD_POS | **0** | 14–24 | 4128–4634/5261 | 楔子/白板消失，草地与车身正常 |

## 不要做（已实测有害）
- `--stream-budget 1200`：拒绝 7939 万次、永远卡在启动海报（下限约 2500）。
- `LARP_SKIP_INTRO=1` + `LARP_SKIP_BINK=all`：序章会出现「任务在演、玩家在任务外」；不跳电影就正常。
- 直接跑 `apps/larp` 编出来的 `bandaid.exe` 与本仓库二进制：缓存键不同，要重译 5 万条管线。

## 已知缺陷
- 露天场景天空偶见一簇白色散点（疑为粒子/顶点被冲成点云）；`LARP_MESH_EMU_MB` / `LARP_MESH_EMU_INDEXED` 待试。
- 夜景整体偏暗（软件光追 + 柔和阴影档位）。

## 许可
GPL-3.0-or-later；`mesh_emu.rs` 头保留上游版权与来源说明（移植自 `cgz12345/larp-nomesh-patch`，
donor HEAD `2057ccbf869c18c9e40eda91de1110f74e9ea61d`）。任何再分发须保留 `NOTICE.md` 与本文件的署名。
