下面给你一份 remote-desktop-poc 完整路线图。定位是：

独立技术验证项目，不和 terminal/sql-studio 混在一起；目标是验证远程桌面核心链路是否值得产品化。

⸻

remote-desktop-poc 总目标

验证这条链路是否成立：

屏幕采集
-> 图像/视频编码
-> 网络传输
-> 客户端渲染
-> 鼠标键盘回传
-> Host 输入注入

最终希望回答 5 个问题：

1. Windows Host 能否稳定采集桌面？
2. Web/Tauri Client 能否低延迟显示？
3. 鼠标键盘控制是否跟手？
4. WebRTC/硬编是否能达到远程桌面可用体验？
5. 后续是否值得和 terminal 产品整合成 Remote Workspace？

⸻

一、项目原则

1. 先 POC，后产品化

第一阶段不要做：

账号系统
设备管理
复杂权限
文件传输
Terminal 集成
AI Agent
插件系统
多租户
商业 Relay

先做最小链路。

⸻

2. 先 Windows Host

建议第一版只做：

Windows Host Agent

- Web Client

原因：

Windows 屏幕采集和输入注入资料最多
远程桌面典型场景更集中
macOS 权限和 Linux Wayland 会干扰验证

⸻

3. 先 WebSocket + JPEG，再 WebRTC

不要一开始就上 WebRTC。

路线应该是：

Phase 1: WebSocket + JPEG
Phase 2: WebSocket + 输入控制
Phase 3: WebRTC + DataChannel
Phase 4: H.264 / 硬件编码

这样可以清楚定位问题。

⸻

二、推荐仓库结构

remote-desktop-poc/
apps/
client-web/
src/
App.tsx
components/
RemoteCanvas.tsx
ConnectionPanel.tsx
StatsPanel.tsx
Toolbar.tsx
protocol/
messages.ts
utils/
input.ts
latency.ts
frame.ts
package.json
vite.config.ts
client-tauri/
src/
src-tauri/
package.json
crates/
host-agent/
src/
main.rs
capture/
mod.rs
windows.rs
mock.rs
encode/
mod.rs
jpeg.rs
h264.rs
input/
mod.rs
windows.rs
transport/
mod.rs
ws.rs
webrtc.rs
protocol/
mod.rs
messages.rs
stats/
mod.rs
Cargo.toml
signal-server/
src/
main.rs
Cargo.toml
packages/
protocol/
src/
messages.ts
schema.ts
package.json
docs/
roadmap.md
architecture.md
benchmark.md
protocol.md
security.md
scripts/
bench-local.ps1
bench-lan.ps1
README.md

⸻

三、Phase 0：项目初始化

目标

建立最小工程骨架，保证前后端可以启动。

技术选型

Host Agent:
Rust
Tokio
tracing
anyhow
serde
serde_json
Client Web:
React
TypeScript
Vite
Canvas
Tailwind/shadcn 可后置
Transport:
WebSocket first

任务

1. 初始化 pnpm workspace
2. 初始化 Rust workspace
3. 创建 crates/host-agent
4. 创建 apps/client-web
5. 定义基础协议 messages
6. 增加 README 和 docs/roadmap.md
7. 增加 dev 脚本

验收标准

pnpm dev 可以启动 Web Client
cargo run -p host-agent 可以启动 Host
Client 能连上 Host WebSocket
Host 能打印连接日志

建议命令

mkdir remote-desktop-poc
cd remote-desktop-poc
pnpm init
mkdir -p apps/client-web crates/host-agent packages/protocol docs scripts

⸻

四、Phase 1：屏幕采集基准验证

目标

验证 Host 能不能稳定拿到屏幕帧。

第一阶段可以先用现成 Rust 屏幕采集库，比如：

xcap
scrap
scap
windows-capture

后续再切到底层 API。

暂定实现

Windows:
先用现成库拿 RGBA/BGRA buffer
后续生产级:
DXGI Desktop Duplication
或 Windows Graphics Capture

任务

1. 实现 capture trait
2. 实现 Windows capture adapter
3. 每秒采集 N 帧
4. 打印 capture_ms
5. 保存截图到本地
6. 统计 FPS
7. 支持选择主显示器

核心接口

pub struct CapturedFrame {
pub width: u32,
pub height: u32,
pub format: PixelFormat,
pub data: Vec<u8>,
pub timestamp: u64,
}
pub trait ScreenCapturer {
fn capture_frame(&mut self) -> anyhow::Result<CapturedFrame>;
}

验收标准

1080p:
capture FPS >= 30
单帧采集耗时 < 15ms
2K:
capture FPS >= 20
单帧采集耗时 < 25ms
连续运行:
10 分钟不崩
内存无明显增长

是否继续判断

结果 判断
1080p 采集低于 10fps 暂停，先换采集方案
1080p 30fps 稳定 可以进入传输验证
2K 30fps 稳定 后续有产品化潜力

⸻

五、Phase 2：WebSocket + JPEG 远程预览

目标

让浏览器能看到远程桌面画面。

这不是最终方案，只是验证：

采集 -> 编码 -> 传输 -> 渲染

链路是否通。

架构

Host Agent
capture frame
encode JPEG
send binary WebSocket
Client Web
receive ArrayBuffer
createImageBitmap
drawImage to canvas

任务

1. Host 启动 WebSocket server
2. 每 33ms 采集一帧
3. 编码为 JPEG
4. 二进制发送给 Client
5. Client Canvas 渲染
6. 显示 FPS
7. 显示分辨率
8. 显示帧大小
9. 显示端到端延迟

协议

Host -> Client：

type FrameMessage = {
type: 'frame'
seq: number
width: number
height: number
timestamp: number
mime: 'image/jpeg'
payload: ArrayBuffer
}

WebSocket 二进制建议结构：

header:
magic: u32
type: u8
seq: u64
timestamp: u64
width: u32
height: u32
payload_len: u32
payload:
jpeg bytes

验收标准

局域网 1080p:

> = 15fps 最低可接受
> = 25fps 较好
> 延迟 < 200ms 最低可接受
> 延迟 < 100ms 较好
> 连续运行:
> 30 分钟不崩

这一阶段的预期

WebSocket + JPEG 大概率不会特别流畅，因为 JPEG 编码和浏览器解码都有开销。

但只要能达到：

1080p 15-30fps
鼠标移动画面能跟上

就说明基础方向成立。

⸻

六、Phase 3：输入控制验证

目标

实现 Client 控制 Host。

先只做基础输入：

鼠标移动
鼠标左键
鼠标右键
滚轮
基础键盘

不要一开始处理复杂输入法和组合键。

任务

1. Client 捕获 mousemove
2. Client 捕获 mousedown/mouseup
3. Client 捕获 wheel
4. Client 捕获 keydown/keyup
5. 坐标从 Canvas 映射到 Host 屏幕坐标
6. Host 使用 Windows API 注入输入
7. 增加 enable_control 开关
8. 增加紧急停止快捷键

协议

Client -> Host：

type InputMessage =
| {
type: 'mouse_move'
x: number
y: number
canvasWidth: number
canvasHeight: number
timestamp: number
}
| {
type: 'mouse_button'
button: 'left' | 'right' | 'middle'
action: 'down' | 'up'
x: number
y: number
timestamp: number
}
| {
type: 'mouse_wheel'
deltaX: number
deltaY: number
x: number
y: number
timestamp: number
}
| {
type: 'key'
code: string
key: string
action: 'down' | 'up'
ctrl: boolean
shift: boolean
alt: boolean
meta: boolean
timestamp: number
}

Host 侧实现

Windows：

鼠标:
SendInput
键盘:
SendInput
后续:
处理 scan code
处理组合键
处理 Win 键
处理 UAC 限制

验收标准

鼠标移动基本准确
点击可用
滚轮可用
英文键盘输入可用
Backspace/Enter/Esc 可用
坐标映射无明显偏移

暂时不解决

中文输入法
UAC 安全桌面
管理员窗口
多显示器坐标
游戏相对鼠标模式
全局快捷键冲突

⸻

七、Phase 4：基础性能面板与 Benchmark

目标

不要凭感觉判断，要有数据。

指标

Host 侧：

capture_ms
encode_ms
frame_size
send_queue_len
fps
cpu_usage
memory_usage

Client 侧：

receive_ms
decode_ms
render_ms
display_fps
end_to_end_latency
dropped_frames

网络侧：

round_trip_time
throughput
jitter
packet_loss 模拟值

UI 面板

左上角显示:
FPS
Latency
Resolution
Bitrate
Frame Size
Capture
Encode
Decode
Render

验收标准

可以导出一次测试结果为 JSON
可以比较不同 JPEG quality 下的性能
可以比较 720p/1080p/2K 下的性能

benchmark 输出示例

{
"resolution": "1920x1080",
"durationSec": 300,
"avgFps": 27.4,
"avgLatencyMs": 86,
"avgCaptureMs": 7.2,
"avgEncodeMs": 14.5,
"avgDecodeMs": 6.1,
"avgRenderMs": 2.8,
"avgFrameSizeKb": 185,
"avgBitrateMbps": 38.9,
"hostCpu": 31,
"clientCpu": 18
}

⸻

八、Phase 5：WebRTC 验证

目标

验证真实低延迟远程桌面链路。

这一步才开始接：

WebRTC
Signaling Server
DataChannel
STUN/TURN

架构

Client Web
WebRTC PeerConnection
Video Receiver
DataChannel Input
Signal Server
WebSocket
SDP exchange
ICE candidate exchange
Host Agent
WebRTC PeerConnection
Video Sender
DataChannel Input Receiver

任务

1. 新增 signal-server
2. Client 创建 RTCPeerConnection
3. Host 创建 RTCPeerConnection
4. 交换 offer/answer
5. 交换 ICE candidate
6. 建立 DataChannel
7. 输入事件走 DataChannel
8. 视频流走 WebRTC
9. 支持局域网 P2P
10. 预留 TURN 配置

难点

Rust Host 侧 WebRTC 可选路线：

方案 A：webrtc-rs
Rust 原生，集成方便
但视频编码/轨道适配需要研究
方案 B：libwebrtc binding
能力强
构建复杂
方案 C：Host 内嵌本地 WebView/Node 辅助
快速验证
不适合长期核心

我建议：

POC 阶段:
可以先用 webrtc-rs 或者 Node Host 做实验
产品化阶段:
再评估 libwebrtc / GStreamer / 自研 QUIC

验收标准

局域网 1080p:

> = 30fps
> 延迟 < 100ms
> 鼠标明显比 WebSocket + JPEG 跟手
> DataChannel:
> 输入事件稳定
> 不丢关键键盘事件

⸻

九、Phase 6：编码升级 H.264 / VP8 / AV1

目标

从图片流升级为视频流。

阶段策略

第一步:
软件编码 H.264 / VP8
第二步:
Windows Media Foundation
第三步:
NVENC / Intel Quick Sync / AMD AMF
第四步:
HEVC / AV1 可选

编码模式

文字/办公模式

fps: 30
码率: 5-15 Mbps
目标: 文字清晰
策略:
提高码率
减少模糊
尝试 4:4:4

视频/高帧率模式

fps: 60
码率: 15-50 Mbps
目标: 流畅
策略:
low latency preset
减少 B-frame
动态码率

弱网模式

fps: 15-30
分辨率: 720p/1080p
码率: 1-5 Mbps
目标: 不断连

验收标准

1080p 30fps:
CPU 明显低于 JPEG 方案
延迟稳定
文字可读
1080p 60fps:
鼠标移动和窗口拖动明显流畅

⸻

十、Phase 7：Tauri Client

目标

从 Web Demo 进入桌面客户端验证。

为什么要做

浏览器可以验证基础链路，但 Tauri Client 更适合：

全局快捷键
窗口置顶
多屏
本地配置
低层能力调用
后续和 terminal 产品复用

任务

1. 新增 apps/client-tauri
2. 复用 client-web 的 RemoteCanvas
3. 增加连接页
4. 增加会话页
5. 增加设置页
6. 增加性能面板
7. 增加日志面板
8. 增加断开/重连按钮

UI 结构

左侧:
Connection List
中间:
Remote Desktop View
右侧:
Session Stats / Settings
底部:
Logs

验收标准

Tauri Client 可以连接 Host
画面显示正常
输入控制正常
性能面板正常
关闭窗口后会话释放

⸻

十一、Phase 8：多显示器与缩放

目标

处理真实桌面使用场景。

任务

1. Host 枚举显示器
2. Client 选择显示器
3. 支持主屏/副屏切换
4. 支持显示器分辨率变化
5. 支持 DPI scale
6. 支持 fit/contain/original-size 显示模式
7. 修复坐标映射

显示器协议

type DisplayInfo = {
id: string
name: string
x: number
y: number
width: number
height: number
scaleFactor: number
refreshRate: number
primary: boolean
}

验收标准

100% / 125% / 150% DPI 坐标正确
双屏可以选择指定屏幕
窗口移动到副屏时采集正常
客户端缩放后鼠标点击位置准确

⸻

十二、Phase 9：安全与权限

目标

让 POC 不至于变成危险工具。

即使是 POC，也要有最小安全边界。

必做

1. 默认只监听 localhost 或局域网
2. 启动时生成一次性 token
3. Client 连接必须携带 token
4. Host 控制台显示连接来源
5. Host 端有 allow_control 开关
6. 支持一键断开所有连接
7. 不允许默认开机自启

权限模型

view_only
control_mouse
control_keyboard
clipboard_read
clipboard_write
file_transfer
admin_control

POC 阶段只实现：

view_only
control_mouse
control_keyboard

验收标准

无 token 无法连接
Host 可关闭控制权限
连接和断开有日志
输入控制默认需要显式开启

⸻

十三、Phase 10：剪贴板同步

目标

验证远程桌面的基础实用性。

功能

1. Client -> Host 文本剪贴板
2. Host -> Client 文本剪贴板
3. 权限开关
4. 大文本限制
5. 敏感内容提示

协议

type ClipboardMessage = {
type: 'clipboard'
direction: 'client_to_host' | 'host_to_client'
mime: 'text/plain'
text: string
timestamp: number
}

暂不做

图片剪贴板
文件剪贴板
富文本
HTML clipboard

⸻

十四、Phase 11：弱网与断线重连

目标

验证真实网络环境下的稳定性。

任务

1. 网络质量监控
2. 自动降帧
3. 自动降分辨率
4. 输入通道优先
5. 断线重连
6. 心跳检测
7. 连接状态机

状态机

idle
connecting
connected
degraded
reconnecting
disconnected
failed

验收标准

断网后 UI 能感知
恢复网络后可重连
弱网下不会完全卡死
输入事件不会长时间排队

⸻

十五、Phase 12：Relay / TURN 验证

目标

验证跨 NAT 连接。

第一阶段

直接用：

STUN
TURN
coturn

第二阶段

再考虑：

自研 UDP Relay
QUIC Relay
区域调度
带宽限制

任务

1. 部署 coturn
2. signal-server 支持 TURN 配置下发
3. WebRTC ICE 配置支持 TURN
4. 测试不同网络环境
5. 统计 P2P 成功率
6. 统计 Relay 流量

验收标准

同局域网:
优先 P2P
不同 NAT:
尝试 P2P
P2P 失败:
可走 TURN Relay
Relay 模式:
画面可用
输入可用

⸻

十六、Phase 13：Host Agent 服务化

目标

从命令行 POC 变成可长期运行的 Agent。

任务

1. Host Agent 配置文件
2. 日志文件
3. Windows 托盘
4. Windows Service 可选
5. 自动更新预留
6. 崩溃恢复
7. 本机管理页面

配置示例

[server]
listen = "127.0.0.1:7878"
allow_lan = false
[security]
require_token = true
allow_control = false
[capture]
display = "primary"
fps = 30
quality = 70
[log]
level = "info"
file = "remote-desktop-poc.log"

验收标准

Host Agent 可配置
日志可追踪
崩溃后原因可定位
关闭时能释放采集和输入资源

⸻

十七、Phase 14：跨平台 Host 验证

目标

验证跨平台可能性，不要求立刻产品级。

macOS

采集:
ScreenCaptureKit
编码:
VideoToolbox
输入:
CGEvent
Accessibility Permission
难点:
屏幕录制权限
辅助功能权限
输入监听权限

Linux

采集:
PipeWire + xdg-desktop-portal
编码:
VAAPI / NVENC / software
输入:
uinput / xdotool / libei 方向
难点:
Wayland 权限
不同桌面环境差异

验收标准

macOS:
能采集
能显示
基础鼠标控制
Linux:
X11 优先可用
Wayland 能采集即可

⸻

十八、Phase 15：产品化评审

目标

决定是否进入正式产品路线。

从这个阶段开始，才考虑是否和 terminal 产品合并。

评审指标

1080p 30fps 是否稳定？
输入延迟是否可接受？
CPU/GPU 占用是否可接受？
跨网是否可用？
Host Agent 是否稳定？
安全边界是否可控？
代码复杂度是否可维护？

推荐门槛

最低产品化门槛：

Windows Host
1080p 30fps
局域网延迟 < 100ms
跨网 Relay 可用
鼠标键盘稳定
连续运行 2 小时不崩

较理想门槛：

Windows Host
1080p 60fps
局域网延迟 < 60ms
硬件编码可用
多显示器可用
剪贴板可用

⸻

十九、最终是否并入 terminal 产品

不建议立刻合并

remote-desktop-poc 在以下条件前，不要并入 terminal：

WebRTC 没跑通
输入注入不稳定
Host Agent 不稳定
编码方案没确定
安全模型没确定

可以合并的条件

满足下面条件后，可以考虑抽成 remote 模块：

1. Host Agent 稳定
2. Client 体验可用
3. 会话协议清晰
4. 权限模型清晰
5. 代码能作为独立 package/crate 复用

合并方式

不要把代码直接塞进 terminal。

应该抽象成：

crates/
remote-host-agent
remote-capture
remote-input
remote-transport
remote-protocol
packages/
remote-ui
remote-protocol

terminal 产品只依赖：

remote-ui
remote-protocol

不要依赖 Host 内部实现。

⸻

二十、完整阶段总览

阶段 名称 目标 是否必须
Phase 0 项目初始化 建工程骨架 必须
Phase 1 屏幕采集 Host 能拿帧 必须
Phase 2 WebSocket 预览 Client 能看到画面 必须
Phase 3 输入控制 鼠标键盘可控 必须
Phase 4 性能面板 有数据评估 必须
Phase 5 WebRTC 验证低延迟链路 必须
Phase 6 视频编码 替换 JPEG 图片流 必须
Phase 7 Tauri Client 桌面客户端验证 建议
Phase 8 多显示器 真实场景支持 建议
Phase 9 安全权限 防止危险连接 必须
Phase 10 剪贴板 提高实用性 可选
Phase 11 弱网重连 真实网络验证 建议
Phase 12 Relay/TURN 跨网验证 必须
Phase 13 Agent 服务化 长期运行 产品化前必须
Phase 14 跨平台 macOS/Linux 验证 后置
Phase 15 产品化评审 决定是否合并 必须

⸻

二十一、建议的版本规划

v0.0.1

项目初始化
Host Agent 启动
Client Web 启动
WebSocket hello

v0.0.2

屏幕采集
保存截图
采集 FPS 统计

v0.0.3

WebSocket + JPEG 预览
Canvas 渲染
基础 FPS 面板

v0.0.4

鼠标移动
鼠标点击
滚轮
基础键盘

v0.0.5

延迟统计
benchmark JSON 导出
质量参数调整
分辨率缩放

v0.1.0

完成 WebSocket POC
1080p 15-30fps
基础输入可用
可以判断基础链路成立

v0.2.0

WebRTC POC
Signal Server
DataChannel 输入
P2P 局域网连接

v0.3.0

H.264/VP8 视频流
编码参数可调
低延迟模式

v0.4.0

Tauri Client
连接管理
性能面板
断开重连

v0.5.0

TURN Relay
Token 认证
基础权限
剪贴板文本同步

v1.0.0-poc

Windows Host 可用
Web/Tauri Client 可用
WebRTC 可用
输入控制可用
Relay 可用
性能数据完整
具备产品化评审条件

⸻

二十二、Issue 拆分建议

Milestone 1：WebSocket Preview

[host] init host-agent
[host] implement screen capture trait
[host] implement windows capture adapter
[host] implement jpeg encoder
[host] implement websocket server
[client] init vite react app
[client] implement RemoteCanvas
[client] render binary jpeg frame
[client] show fps stats
[docs] add benchmark doc

Milestone 2：Input Control

[protocol] define input messages
[client] capture mouse events
[client] capture keyboard events
[client] implement coordinate mapping
[host] implement windows mouse injection
[host] implement windows keyboard injection
[security] add control enabled switch
[docs] document input limitations

Milestone 3：WebRTC

[server] init signal-server
[protocol] define signaling messages
[client] implement RTCPeerConnection
[host] implement RTCPeerConnection
[transport] implement DataChannel input
[transport] implement ICE candidate exchange
[docs] add webrtc architecture

Milestone 4：Encoding

[encode] research h264 encoder
[encode] implement software h264 path
[encode] add encoder abstraction
[encode] add bitrate config
[encode] add low latency mode
[bench] compare jpeg vs h264

Milestone 5：Productization Gate

[client] add tauri client
[host] add config file
[host] add logs
[security] add token auth
[relay] add turn support
[bench] produce final report
[docs] productization review

⸻

二十三、关键技术风险

1. JPEG 方案性能差

这是正常的。

JPEG 只是验证链路，不代表最终体验。

⸻

2. WebRTC Rust 侧复杂

这是最大工程风险之一。

可以接受阶段性绕路：

先用 Node/WebRTC 验证链路
再迁移 Rust Host

⸻

3. 输入注入边界复杂

尤其是：

UAC
管理员窗口
组合键
中文输入法
游戏相对鼠标
多屏 DPI

这些不要在第一阶段追求完美。

⸻

4. 文字清晰度

远程桌面不是普通视频。

代码、表格、IDE 对文字锐度敏感。

后续必须有：

text mode
higher bitrate
sharpness
可能的 4:4:4

⸻

5. 安全风险

远程桌面属于高权限工具。

哪怕 POC，也不要暴露公网。

建议默认：

localhost only
token required
control disabled by default

⸻

二十四、最终推荐执行顺序

我建议你真正开始时，不要一次开太多线。

最合理的执行路径是：

第 1 步：
Windows Host 截图成功
第 2 步：
Web Client 看到实时画面
第 3 步：
鼠标点击远程机器成功
第 4 步：
做性能面板，判断 JPEG 方案瓶颈
第 5 步：
接 WebRTC，验证延迟是否明显改善
第 6 步：
接 H.264/硬编，判断是否具备产品化价值
第 7 步：
做 Tauri Client 和权限
第 8 步：
决定是否和 terminal 产品做底座级整合

⸻

最终结论

remote-desktop-poc 的路线应该是：

WebSocket + JPEG 验证可行性
↓
输入注入验证可控性
↓
性能面板验证瓶颈
↓
WebRTC 验证低延迟
↓
H.264/硬编验证上限
↓
Tauri Client 验证产品形态
↓
Relay/权限验证真实可用性
↓
决定是否并入 terminal 的 Remote Workspace 路线

一句话：

先用最土的 WebSocket + JPEG 跑通链路，再用 WebRTC 和硬件编码验证上限；只有在 1080p 30fps、输入延迟可接受、Relay 可用之后，才值得和 terminal 产品合并。
