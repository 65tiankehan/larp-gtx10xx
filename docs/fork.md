# 这是哪棵树：mesh 模拟基线 + 我们的补丁（社区 fork）

> 仓库：`65tiankehan/larp-gtx10xx`。上游：`cgz12345/larp-nomesh-patch`（GPL-3.0-or-later；
> 2026-12-14 查 GitHub 时该地址已改名 / 重定向到 [`cgz12345/vodka-legacy`](https://github.com/cgz12345/vodka-legacy)，
> 默认分支 `vodka-patch`）。本仓库的根提交是 donor 的源码快照，donor HEAD
> `2057ccbf869c18c9e40eda91de1110f74e9ea61d`；之后的提交是我们在这份基线上做的补丁，
> 不改上游作者署名，也不改 `mesh_emu.rs` 头部的版权与来源说明。

## 提交表（分支 `master`）

| 提交 | 内容 | 状态 |
|---|---|---|
| `aa3658b` | 基线：donor `cgz12345/larp-nomesh-patch` 的源码快照（GPL-3.0-or-later） | 快照 |
| `3e0212b` | **patch 1 `soft_rt`**：让没有 DXR 1.1 的显卡也启动——保留控制台自己的 BVH 遍历（`emit/sites/plan.rs::plan()` 直接 `return None`，由 `intersect.rs` 的 ALU 软件遍历接手）。`LARP_SOFT_RT=0` 关闭。 | 有效，默认开 |
| `aac619e` | 文档：已验证的运行时参数与有害开关（即本文件前身） | — |
| `477d4fe` | **patch 2**：预热（warm manifest）那一遍结束后立即保存清单，并把两条静默 `return` 改成可见日志（原因写进 INFO/WARN） | 有效；热启动命中清单，预热从 ~30 分钟降到 <1 分钟 |
| `d7c6288` | **patch 3**：描述符预留可调 `LARP_VIEW_SINGLES` / `LARP_VIEW_STAGED`；堆上限探针、双堆探针、指标收集器与波动表 | `LARP_VIEW_SINGLES=32768`、`LARP_VIEW_STAGED=65536` → `title_end=901694`、`missing=343490`（默认 131072/262144 时 `title_end=606782`、缺口 638402） |
| `6d89900` `70ee8a0` `06e4676` `ebfd536` `bfe0af3` `7029ec9` | **patch 5a–5e**：第二个 shader-visible 描述符堆（建堆登记 → 绑定 → 静默只建不绑） | **失败**：三种变体都在启动 18 秒内崩，崩溃栈在标题自己的模块里；只建不绑（`LARP_TWO_HEAPS_QUIET=1`）也崩 ⇒ 进程内不能常驻第二个可见堆。设计档案见 `docs/patches-05-descriptor-two-heaps.md` |
| `f40fe1c` | **patch 7 step 1**：`LARP_DESC_STATS`——统计每帧表绑定次数、重复次数、不同基址数（不改变设备行为） | 测量工具，默认关 |
| `dde24de` | **patch 7 step 2**：`LARP_DESC_PAGING`——描述符页缓存干跑（只记账，不调用设备） | 测量工具，默认关；分页本身尚未实现，设计见 `docs/patches-07-descriptor-paging.md` |

为什么是 donor 做基线：上游基线没有 `set_no_barycentrics` / `emu_srv_handle` / `Geometry` 等整套 barycentrics 生成子系统，把 mesh 模拟搬过去等于搬半棵树；donor 已原生带 mesh 模拟（`mesh shaders supported=false emulation=true`），只需要移植我们的小补丁。

## 已验证的运行时参数（GTX 1060 6 GB / 16 GB RAM，2026-12-13 实测）

```
LARP_RESOLUTION=1280x720          # 默认标题自选 4K，6 GB 卡会被流式挤死
LARP_MESH_EMU_GUARD_POS=1         # NVIDIA 上默认关；开了以后「巨大三角楔子/半透明白板」消失
LARP_PIPELINE_THREADS=3
LARP_PACK_COPIES=1
LARP_ALIAS_SHARE=1
LARP_AMBIENT_RT=0.7,1.5  LARP_AMBIENT=1  LARP_PROBE_NEUTRAL=0.5       # 室内亮度替身
LARP_AMBIENT_ASIDE=1     LARP_SKIP_PIPELINES=f22a76fcb967ee59,b58eb3ca6ee46427,f607780aa8e502d0
# 可选：LARP_FSR_PATH=<dir with amd_fidelityfx_loader_dx12.dll>（FSR 3.1.6，另装，不随本树）
#       LARP_UPSCALER=fsr  LARP_UPSCALER_SCALE=0.67  LARP_SHARPENING=0.55
larp.exe run "<title exe>" --console series-s --execute \
    --card-budget 4600 --stream-budget 2800
```

包装脚本 `Play-GTX1060.cmd "<title exe>"` 用上面这一套（`--stream-budget 2800`）。

一次性对照（同一台机器、同一场景）：

| 配置 | refusals | fps | 显存 | 画面 |
|---|---|---|---|---|
| 4K + card 3600 / stream 2800 | 8050 次 / 1161 MB | 10–12 | 4904/5261 | 盒子化、悬空大板、黑地面 |
| 720p + card 4600 / stream 3600 + `GUARD_POS` | **0** | 14–24 | 4128–4634/5261 | 楔子/白板消失，草地与车身正常 |

## 不要做（已实测有害）

- `--stream-budget 1200`：refusals 7939 万次、永远卡在启动海报（下限约 2500）。
- `--stream-budget 3000` 那一次随后设备丢失；稳妥值 2800（高于 ~3000 会 assert/显存告急）。
- `LARP_SKIP_INTRO=1` + `LARP_SKIP_BINK=all`：序章出现「任务在演、玩家在任务外」；不跳电影就正常。
- 直接跑 `apps/larp` 编出来的 `bandaid.exe` 与本树二进制：缓存键不同，要重译 5 万条管线。
- 别在 6 GB 卡上把标题的分辨率留在默认 4K。`--card-budget` 与 `--stream-budget` 不是「越大越流畅」。

## 已知缺陷 / 未完成（欢迎认领）

- **描述符容量墙**：标题要 1,245,184 个 shader-visible CBV/SRV/UAV 槽；单堆实测上限 1,000,000（申请 1,245,184 直接 `E_OUTOFMEMORY`，报告 tier 3 无效），预留清零仍缺 245,186。双堆路线已证死（patch 5a–5e）；分页方案（patch 7）：影子区 + 4K 槽的 LRU 物理窗口，先用 `LARP_DESC_STATS` 量帧内工作集，干跑代码已在树里。
- **过场导演相机缺 HLE**：`patches-06-cinematic-camera.md`——镜头停在人物身上、任务不推进（显存正常，不是内存问题）。第一步只需 `LARP_LOG=larp_hle::vehicle=debug` 跟踪。
- 露天场景天空偶见一簇白色散点（疑为粒子/顶点被冲成点云）；`LARP_MESH_EMU_MB`、`LARP_MESH_EMU_INDEXED` 待试。
- 夜景整体偏暗（软件光追 + 柔和阴影档位）。
- 其他卡的实测数据（Volta / RDNA 1 / 其他 6 GB 卡）尚无；欢迎开 issue 贴硬件 + 配置 + `LARP_LOG` 日志。

## 怎么参与

- **Issue**：硬件型号、显存、驱动、启动参数、现象、相关日志行（贴前删掉你的本地路径、用户名）。
- **PR**：小而聚焦，一条 PR 一件事；说明缓存影响（改 `crates/larp-shader/` 或 `shaders/` 会让用户管线缓存失效：NONE / PARTIAL / FULL），说明实测硬件。遵守 `CONTRIBUTING.md`。
- 不要提交游戏本体、游戏资源、个人日志/截图里的私密信息。
- 配合上游：本仓库与 `cgz12345/vodka-legacy` 共享血统（本仓库根提交是 donor 较早的源码快照，不与上游 git 历史相连）；适合上游的修复请同时反馈给上游。

## 许可与署名

GPL-3.0-or-later；`mesh_emu.rs` 头保留上游版权与来源说明（移植自 `cgz12345/larp-nomesh-patch`）。
再分发须保留 `LICENSE`、`NOTICE.md`、本文件与上游 `README.md` 的 Credits 署名。
