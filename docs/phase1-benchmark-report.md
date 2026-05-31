# Phase 1 采集性能分析报告

## 实测数据

运行条件：2K 分辨率 (2048x1152)，连续采集 10s，目标 30 FPS。

| 指标 | 实测值 | 2K 阈值 | 结果 |
|------|--------|---------|------|
| `avg_capture_ms` | **215ms** | ≤ 25ms | ❌ 超标 8.6x |
| `min_capture_ms` | 205ms | — | — |
| `max_capture_ms` | 242ms | — | — |
| `fps` | **4.5** | ≥ 20 | ❌ 仅为目标的 15% |
| `frames` (10s) | 46 | 200+ | ❌ 缺口 77% |
| `avg_frame_bytes` | 14.7MB | — | — |
| `total_frame_bytes` | 647MB | — | — |

## 问题根源

`screenshots` crate 底层使用 GDI（`BitBlt`），每次 `capture()` 链路：

```
GPU 显存 → 系统内存 → 进程堆内存 → 返回 Image
```

涉及多次内存拷贝，随着分辨率提升延迟呈平方增长。215ms 意味着单帧采集已经超过人眼可接受的实时门槛（16.7ms/帧 @ 60fps）。

## 验收标准对比

| 分辨率 | `avg_capture_ms` 要求 | `fps` 要求 | 连续稳定性 |
|--------|---------------------|-----------|-----------|
| 1080p | ≤ 15ms | ≥ 30 | 10s 不崩溃 |
| 2K | ≤ 25ms | ≥ 20 | 10s 不崩溃 |

当前 2K 实测 avg_capture_ms = 215ms，fps = 4.5，**两项指标均严重超标**，不符合进入 Phase 2 的前置条件。

## 优化路线

| 方案 | 支持环境 | 复杂度 | 预期 `avg_capture_ms` |
|------|---------|--------|---------------------|
| GDI + DIB Section 优化 | Win7+ | 低 | 30–80ms |
| **Windows.Graphics.Capture API** | Win10 1803+ | 中 | **5–15ms** |
| DXGI Desktop Duplication | Win7+ | 高 | 2–8ms |

推荐立即切换到 **Windows.Graphics.Capture API**，理由：

- Win10 1809+ 全面支持，覆盖率高
- 零外部依赖（使用 `windows` crate）
- 支持 `ID3D11Device` + `IDXGIDevice` 共享纹理，可实现 GPU 零拷贝路径
- 微软官方推荐的现代屏幕采集 API
- 社区成熟，Rust 生态有 `windows` crate 支持

## 结论

> **先证明 Host 端能稳定、高频、低成本地采集桌面；只有这个成立，Phase 2 的 JPEG/WebSocket 预览才值得做。**

当前 GDI 方案不满足此前提，需在进入 Phase 2 前完成采集后端替换。

## 下一步

1. 替换 `crates/host-agent/src/capture/screenshots_backend.rs` 为 Windows.Graphics.Capture 实现
2. 新增 `crates/host-agent/src/capture/win32_capture.rs`（或在现有文件中新增 backend）
3. 重新运行 benchmark，验证 `avg_capture_ms` ≤ 25ms 且 `fps` ≥ 20 后再进入 Phase 2
