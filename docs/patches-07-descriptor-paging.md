# Patch 07 — 描述符堆分页（B 方案）：把 1,245,184 个槽压进 1,000,000 的堆

状态：设计（未实现）。前置结论见 `patches-05-descriptor-two-heaps.md` 与本文件第一节。

## 一、为什么不能再走"两个堆"

实测（2026-12-13，GTX 1060 / 580 驱动 / WDDM）：

| 变体 | 做法 | 结果 |
|---|---|---|
| 5a–5c | 建第二个 1M shader-visible 堆并登记 | 启动 18 秒内崩 |
| 5d | 额外把第二堆放进 `SetDescriptorHeaps` | 仍崩 |
| **5e** | `LARP_TWO_HEAPS_QUIET=1`：建堆登记但**任何 pass 都不绑** | **仍崩** |

三组都崩，且崩溃栈全在标题自己的模块（`larp-image-*.dll+0x4fd1de0 / +0x23cf247 / +0x2215eca`），没有任何 D3D12 HRESULT。
⇒ 病因不是绑定形状，而是"进程里同时常驻第二个 shader-visible 描述符堆"这件事本身（WDDM 对进程内 shader-visible 描述符总量的限制；探针里能建成两个，是因为建完即释放，从未与标题的堆同时常驻）。

容量账（当前预留 `SINGLES=131,072`、`STAGED=262,144`）：

```
标题要      1,245,184
单堆能给    1,000,000 − 2 − 131,072 − 262,144 =   606,782   （缺口 638,402）
预留全清零    1,000,000 − 2                   =   999,998   （缺口 245,186）
```

即使把 layer 的预留全搬走，仍缺 245,186 ⇒ 1M 是硬墙，必须"分页"，不能"扩容"。

## 二、做法：在 layer 里做窗口分页，不动着色器

关键事实（代码已验证）：**每张描述符表的 GPU 基址由我们决定**——
`draw.rs:2305/2306` 的 `SetGraphicsRootDescriptorTable(param, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: value })`
里的 `value` 是我们用 `HostHeap::gpu_handle(index)` 算出来的。着色器只按"表基址 + 表内偏移"索引，
所以只要我们保证 `[index, index+count)` 这一段在物理堆里**连续且内容正确**，着色器就无需改动。

三个部件：

1. **影子区（staging）**：标题写进来的每一个描述符都留一份副本，放在一个**非** shader-visible 的堆里
   （`D3D12_DESCRIPTOR_HEAP_FLAG_NONE`，不受 1M 限制，可以开 2M 甚至用普通堆内存）。
   写入路径已有：`fill_null` 用 `CopyDescriptorsSimple` 从临时堆往目标堆拷，这套机制直接复用。
   需要挂的点：标题通过 `GetCPUDescriptorHandleForHeapStart` 拿到的 CPU 句柄创建/拷贝视图时
   （`CreateShaderResourceView` / `CreateUnorderedAccessView` / `CreateRenderTargetView` /
   `CreateDepthStencilView` / `CreateSampler` / `CopyDescriptors*`），在**同一次调用后**把对应槽
   复制到影子区（GPU 侧 copy，不经过 CPU 读）。
2. **物理窗口池**：唯一的 shader-visible 堆，容量 = `1,000,000 − 2 − layer 预留`；切成若干窗口
   （建议 4,096 槽一页，249 页）。窗口分配用 LRU；一页的槽必须连续。
3. **分页绑定**：`SetGraphicsRootDescriptorTable` 时解码 `index = (value − heap_base) / step`，
   取 `count`（root signature 里该参数的表长，层里已解析 root sig）；若 `[index, index+count)` 不在同一页，
   先按需把涉及的页装入（从影子区拷），再把句柄换成窗口基址 + 页内偏移。

## 三、代价与风险（必须先量）

- 每次表绑定可能触发 1 次 `CopyDescriptorsSimple`（4 KB 一页 = 4,096 × 32 B = 128 KB），
  一帧上千次绑定就可能是上百 MB 的 GPU 侧拷贝 ⇒ 必须在实现前量出**每帧表绑定次数**与**去重后的页数**。
- 若工作集（同一帧里真正活着的页）超过 249 页，LRU 会抖动，效果比现在更差 ⇒ 分页只有在
  "帧内工作集 ≪ 1M" 时成立。
- 表长解析：若某张表跨页且表长 > 一页，需要把该表整体装进一个"大窗口"（按 2 的幂分级建几档窗口，
  如 4K / 32K / 256K），否则无法保证连续性。

## 四、先做的测量（不写分页，只统计）

`LARP_DESC_STATS=1` 时每秒打印一次：

- 表绑定次数 / 秒、`RootTablesSame` 命中率（已有计数器 `N::RootTables` / `N::RootTablesSame`）
- 表长直方图（需要从 root sig 取 count）
- 去重后的 (index, count) 对数 / 秒（用小型哈希集合，上限 8,192 条，超出记 `+overflow`）
- 估算：`去重页数 × 4 KB` 与 `1,000,000 × 32 B = 32 MB` 的比值

只有当"去重页数 × 4 KB"稳定低于物理池容量时，才进入第二步实现分页；否则 B 不成立，
应回到 C（把 1M 当已知限制写进文档，力气转向过场镜头）。

## 五、与 C 的关系

C 不变：1M 天花板作为已知限制记录在案，序章过场镜头（用户 2026-12-13 15:20 的诉求）独立推进，
不依赖本补丁。
