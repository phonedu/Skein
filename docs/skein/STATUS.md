---
type: status
status: active
summary: 当前任务清单、工作线、阻塞与触发点
updated: 2026-12-11
---

# 状态

> **自动生成，勿手改。** 源：[status.yaml](status.yaml)；生成：`npm run docs:status`。
> 只写未完成 / 进行中；完成项由 `npm run docs:task -- done <id> --evidence "..."` 删除并归档。
> 基线：上游稳定 tag **v1.4.11**（合并 `5b8b2e94`）· 分支 `base-ui-settings`。

## 0. 承诺一览

- **现在**：S7 三种同步方式的互斥规则与切换测试；B12 合并上游 v1.4.11
- **下一批**：SH2 分享卡片模板视觉重做；SH3 分享卡片设置细分（P1）；C3 Android 构建自动复制自定义 MainActivity；C2 清理存量门禁债（code-shape 超限 + TabSwitcher 设计值）；UI-p3 完整属性表呈现；S13 多后端独立同步状态
- **以后**：S5 同步硬化；H2 重新规划左侧边栏样式；D0.5 理论小样本验证；D2 受控写入下沉；ED1 块与呈现扩展（候选池）；ED2a 代码栅栏 title + 行范围
- **待你裁**：12 条（前 3：U11、U15、U17）
- **未分诊**：无

## 1. 任务清单（按顺序）

> 顺序：进行中 → 待做 → 以后；同组按 `status.yaml` 的顺序。要改顺序就改 `status.yaml`，start/done 不会自动重排。

| # | 状态 | 任务 | 验收 / 说明 | 规格 | 估算 |
| --- | --- | --- | --- | --- | --- |
| 1 | ◐ 进行中 | **S7** — 三种同步方式的互斥规则与切换测试 | 写清一个库多个独立后端、同一设备只有一个 active、插件双开/切换期间阻断的互斥规则；后端两两切换矩阵按裁决 66 与《单库多后端同步》验收；不再要求“切换清 base”。 | [规格](specs/同步页面改版.md) | 3–5 天 |
| 2 | ◐ 进行中 | **B12** — 合并上游 v1.4.11 | 按 R5 把上游稳定 tag v1.4.11 整体重放到 base-ui-settings；冲突按 patch 清单解决且不复活 fork-clean 路径；bindings/plugin-reference 重新生成；upstream:verify 通过（check + check:native + test:phone-shell + test:ui-contracts）；合并记录归档、status.yaml baseline 更新到 v1.4.11。 | [规格](specs/界面契约.md) | 1-2 天 |
| 3 | ☐ 待做 | **SH2** — 分享卡片模板视觉重做 | 模板经用户确认；每个模板都能用现有设置完整复刻（同设置下换模板名不出差异），并有测试断言 | [规格](specs/分享卡片导出.md) | 2-3 天 |
| 4 | ☐ 待做 | **SH3** — 分享卡片设置细分（P1） | 版面拆尺寸/版式、边框归外观、字号分正文与标题、加左对齐/居中；预览与导出不回归，十语言无溢出 | [规格](specs/分享卡片导出.md) | 2-3 天 |
| 5 | ☐ 待做 | **C3** — Android 构建自动复制自定义 MainActivity | android:build / tauri android build 前自动把 src-tauri/android/MainActivity.kt 复制到 gen/android 对应路径（或文档 + 脚本二选一落地）；清空 gen 后重新构建的 APK 启动不报 fontScale 未定义。 | [规格](research/上游1.4.8手机改动盘点.md) | — |
| 6 | ☐ 待做 | **C2** — 清理存量门禁债（code-shape 超限 + TabSwitcher 设计值） | check-code-shape 全绿（App.tsx/useSidePanels/usePhoneSurfaces/useTreeView 钩子 ≤8；App.tsx、textus-hub server.rs、textus-sync s3.rs/webdav.rs ≤500 行；e2e/plugin-touch 第 98 行固定等待改为 settled/expect.poll；不新增 LINES_NOW 豁免）；check-design-values 全绿（src/mobile/TabSwitcher.css 的 6 处 4 点间距/px 圆角改 token，2026-11-29 发现，B10 前既有）。 | [规格](specs/界面契约.md) | — |
| 7 | ☐ 待做 | **UI-p3** — 完整属性表呈现 | YAML 画成键值行：增删改、类型推断、嵌套；源码模式/导出/往返一致；桌面与手机同族。 | [规格](specs/界面契约.md) | 3–5 天 |
| 8 | ☐ 待做 | **S13** — 多后端独立同步状态 | vault 可保存多个 BackendState（connection/prefix/repository_id/base/last/加密）；同一设备只有一个 active；切换只改 active，不清旧 base/last；切回旧后端用自己的 base 增量；同连接不同库仍按 prefix 隔离；加密不一致拒绝。 | [规格](specs/单库多后端同步.md) | 2–3 天 |
| 9 | ☐ 待做 | **S14** — 首次切换安全对账与质量矩阵 | 首次切到无状态后端时：空目标上传；非空目标只传本地独有、只下远端独有；同路径不同内容出冲突副本；不删除；首轮强制预览；空扫描/大批删除保护生效；多后端切换与回切场景矩阵通过。 | [规格](specs/单库多后端同步.md) | 2–3 天 |
| 10 | ☐ 待做 | **S15** — 同步页多后端入口与状态 | 同步页列出本库所有后端及当前 active；每个后端显示上次结果/时间；切换有确认与首轮预览；首次切到非空后端明确提示上传/下载/冲突；不把后端列表做成连接管理或二次导航；桌面/手机同一规则；十语言与测试通过。 | [规格](specs/单库多后端同步.md) | 2–3 天 |
| 11 | ☐ 待做 | **T1** — 主题分层与 Skein 皮肤阶段 1 | 导入主题不再派生 / 覆盖 --ui-*；保留 --doc-*；Prism 降级或做完整皮肤。 | [规格](specs/Textus-主题策略.md) | 3–5 天 |
| 12 | ☐ 待做 | **T2** — 内置并完整适配上游皮肤主题（Paper/Forest 起） | 至少 2 个上游主题成为 Skein 皮肤主题（显式 --ui-*/--doc-*，浅/深两套）；桌面/手机/平板逐屏过；主题选择器分组标出“Skein 皮肤”；默认仍是 Slate。 | [规格](specs/Textus-主题策略.md) | 5–8 天 |
| 13 | ◌ 以后 | **S5** — 同步硬化 | signed head、lastRevision、history/head 一致性、块自愈、密钥存储。 | [规格](research/同步评审/05-安全与威胁模型评审.md) | 2–3 周 |
| 14 | ◌ 以后 | **H2** — 重新规划左侧边栏样式 | 2026-12-09 用户定（裁决 69）：今天视图删除后，桌面左栏只剩文件/插件是临时形态，之后重新规划。先出方向与对照，再改宿主；不与 H1 的删除混做。 | [规格](specs/界面契约.md) | 按件估算 |
| 15 | ◌ 以后 | **D0.5** — 理论小样本验证 | 暂停（2026-12-09 用户定：skein.collect 插件暂停开发）。恢复条件：用户重新启用 collect。原验收：4 周 10 个真实交付物；封装 ≥3 条资产并真实调用；复用率 ≥30%；≥3 条反例。 | [规格](specs/Textus-改造方案.md#8-实施计划) | 4 周日历 |
| 16 | ◌ 以后 | **D2** — 受控写入下沉 | 暂停（2026-12-09 用户定：skein.collect 插件暂停开发）。Rust 资产服务；绕过界面无法写正式状态；Android 真机。 | [规格](specs/Textus-改造方案.md) | 4–6 周 |
| 17 | ◌ 以后 | **ED1** — 块与呈现扩展（候选池） | Mermaid 试点 → 画廊 → 筛选视图 → 多列布局；不做块数据库。 | [规格](specs/Textus-改造方案.md) | 按件估算 |
| 18 | ◌ 以后 | **ED2a** — 代码栅栏 title + 行范围 | 富文本 + 源码 + 导出三处可见；roundtrip 字节不变。 | [规格](proposals/Textus-文档便携与呈现扩展方案.md) | 3–5 天 |
| 19 | ◌ 以后 | **ED2b** — 代码栅栏 max-lines 限高 | 限高 + 展开；复制完整；导出时展开。 | [规格](proposals/Textus-文档便携与呈现扩展方案.md) | 2–3 天 |
| 20 | ◌ 以后 | **ED3** — 单文件 Markdown 便携插件 | 含 data URI 的单个 .md；支持相对图片 / <img> / ![[...]]。 | [规格](proposals/Textus-文档便携与呈现扩展方案.md) | 3–5 天 |
| 21 | ◌ 以后 | **CP1** — 网页剪藏（公开页版，后期） | 贴 URL → inbox/N-*.md；只做公开页，不碰登录态。 | [规格](proposals/Textus-剪藏功能方案.md) | 桌面 1 周 + 手机 3–5 天 |
| 22 | ◌ 以后 | **PH18** — 编辑器有序/无序列表的缩进与渲染（手机优先） | 2026-11-26 用户在手机上看到列表（有序/无序）的缩进与渲染问题；下载上游同版本复现，同样存在（不是 fork 独有）。先对照上游最新版/issue 是否已修，再按 fork 的手机布局与排版 tokens 修；覆盖富文本与源码两种视图、嵌套层级、导出往返；手机真机或触屏 e2e 取过程中帧，附上游与 fork 的对照截图。 | [规格](specs/界面契约.md) | 2–4 天 |
| 23 | ◌ 以后 | **PH19** — 文件树图标取舍与第三层缩进 | 2026-11-26 用户观察：① 树里的文件图标加上后影响读标题，问到底要不要保留（要就会连到 PH17 的文件图标主题）；② 第三层（文件）相对第二层（文件夹）缩进过多，第一→第二层（都是文件夹）的缩进正常。先量当前缩进步进与图标占位（手机/平板/桌面），给出“去图标/图标弱化”“缩进按层级统一、文件不再额外进一级”的对照截图与建议，再改；同族三端一致。 | [规格](specs/界面契约.md) | 1–2 天 |
| 24 | ◌ 以后 | **PH17** — 内置文件图标主题（候选） | 文件图标下拉目前只有默认；插件已支持 contributes.fileIconThemes，官方 60 个插件暂无主题包。候选：自绘 Skein 一套，或引入 MIT 图标集（Seti/Material 类）做内置插件；先立裁决再动。与 PH19 同源：PH19 若定去掉树里的图标，本项作废。 | [规格](specs/界面契约.md) | 按件估算 |
| 25 | ◌ 以后 | **PH15** — 手机设置-扩展页的分段 tab 是否加左右横滑 | 扩展页是设置内页（themes/plugins/skills/mcp/create，手机更少），分段下面是各自独立的长列表与懒加载面板；确实用的是 Segmented（settings/pages/ExtensionsPage.tsx:61）。要做就复用 PH13 的 Pager 壳（固定分段、只滑内容、滑块跟手），不顺手塞进 PH14；先确认产品是否需要。 | [规格](specs/Textus-手机端元素一致性方案.md#9-分节与层级) | — |
| 26 | ◌ 以后 | **PH21** — 设置入口统一：iPhone/iPad 也走全屏设置页，旧 sheet 退役 | 2026-11-28 发现：设置有两套——新全屏页 SettingsPhone（Android 走，showSettingsDialog→SettingsHost mobile 分支）与旧 SettingsPanel sheet（isIOSApp=true 的 iPhone/iPad 走，SettingsLayer）。旧面板是上游桌面弹窗被全屏化（平铺文字、10px 图标、无分组），与新全屏页、与 H0「手机/折叠/平板=全屏页」的裁定都不一致；fork 的 iOS 模拟器不可用，iPhone 侧行为只在 e2e（iPhone UA）可见。做法：openSettings/openUpdates/插件页/Create 的 inTabs 分支按「isMobileApp 或手机布局」改走 SettingsPhone（插件页 tab 化保留或并入，随裁决 67 复核）；旧 sheet 与 mobile/styles 里对 .settings-panel 的手机适配随之退役；iPhone UA 的 e2e 同步改断言。 | [规格](specs/界面契约.md) | 1–2 天 |
| 27 | ◌ 以后 | **VID1** — 视频笔记插件（本地优先） | 代码块内嵌播放器 + 视频文件编辑器；时间戳/字幕/截图/位置/AI。先做本地 MVP，在线用 layout.openWebPage 过渡；正文 | [规格](proposals/视频笔记与媒体宿主能力.md) | 1 周 + AI 3 天 |
| 28 | ◌ 以后 | **MED1** — 宿主媒体视图原语（本地流式 + 在线内嵌） | 宿主提供可控媒体表面：本地 Range 流式、原生 webview 播放、currentTime/seek/截图，只向插件暴露播放操作。VID1 的在线内嵌与长视频依赖它；不要放宽插件 sandbox。见 spec §4。 | [规格](proposals/视频笔记与媒体宿主能力.md) | 3–4 周（含安全评审） |

## 2. 工作线

| 线 | 状态 | 当前焦点 | 出处 |
| --- | --- | --- | --- |
| 资产闭环 | ☐ | 暂停（2026-12-09 用户定：skein.collect 资产收集插件暂停开发，用户实际很少使用）；D1f 月度复盘与淘汰周期已完成（插件 0.7.0），恢复时从 D0.5 真实使用起 | [规格](specs/Textus-改造方案.md) |
| 手机端 UI | ◐ | D3a–D3d 完成（2026-11-27）：今天页插件行、列表行 ⋯、插件页 ⋯、返回记来处；D3e 冲突入口等 S14 | [规格](specs/Textus-手机端元素一致性方案.md) · [界面契约](specs/界面契约.md) · [分享卡片导出](specs/分享卡片导出.md) |
| 同步（S 组） | ◐ | S4 LAN Hub 完成（2026-11-24）；S12 下载块复用完成（2026-11-25）；裁决 66 定下一库多后端：S13 多后端状态 → S14 首次对账 → S15 同步页入口；S6/S7 与 S5 在后 | [规格](specs/单库多后端同步.md) · [同步方案](specs/同步方案.md) · [同步页面改版](specs/同步页面改版.md) · [05-安全与威胁模型评审](research/同步评审/05-安全与威胁模型评审.md) |
| 上游跟随（B 组） | ◐ | v1.4.6/v1.4.7/v1.4.8 均已并线（v1.4.8 见 archive/2026-11-29-upstream-v1.4.8.md；B9 已关闭）；界面契约（裁决 59）与 ui-contracts 门禁保留；code-shape 存量债 C2、Android 构建拷贝 C3 待办 | [规格](specs/界面契约.md) · [上游1.4.7界面功能盘点](research/上游1.4.7界面功能盘点.md) · [上游1.4.8手机改动盘点](research/上游1.4.8手机改动盘点.md) |
| 主题（T1） | ◐ | T1 锁皮肤（3–5 天）→ T2 Paper/Forest 完整适配（5–8 天）→ 默认仍 Slate；阶段 0 文档完成 | [规格](specs/Textus-主题策略.md) |
| 文档（DOC） | ◐ | 文档 v3 已完成（2026-11-24）：分层、台账、承诺入口、提交门禁；日常按 docs:wrap 收工 | [规格](specs/文档体系-v3.md) · [publishing-gate](discipline/publishing-gate.md) |

## 3. Waiting / Blocked

- 偶发空白带（I-20261129-2）：文件页树上方偶发一条无文字空白（约 36–69px），换视图即消失；未稳定复现，疑 WebView2 遮挡/切换丢帧或「最近」节异步插入。下次出现时先别切视图，用 debug 实例 CDP(:9223) 现场取证再改。
- 第三方 WebDAV/境外 Provider：坚果云 2026-11-24 用户裁定不推荐（限流之外有丢文件反馈）；Nextcloud/境外服务商无账号，归 U25/S3t 找外部测试者；不阻塞 fork。
- 移动端加密：S3 v1 用明文仓库；内置 / 插件真机加密同步未做。
- 传输预算：协议写 32 MiB，内置引擎单文件峰值可达 128 MiB；归 S5。
- 瞬时网络错误：S3t3 multi 的一次 E 同步出现 networkError，重跑通过；S3/WebDAV 已在 S10 加 4 次有界重试/退避；S5 只留签名/块自愈/离线队列。
- Docker/Nextcloud/MinIO：本机无 Docker/WSL；WebDAV 由本地 Node 测试服务覆盖，Nextcloud/NAS/MinIO 真服务留外部。
- 插件 Kodo PR：#85 已由 [#90](https://github.com/CatVinci-Studio/textus-plugins/pull/90) 取代；三问真桶结果已回帖，等上游 review/merge。
- 服务器时间：Kodo 上传 token 已用服务器 Date（S9）；S3 SigV4 时间戳仍用本机时钟，归 S5。
- D1b 观察期锚点：卡片没有 activated_at，按 created_at 计；D1f 若需要真激活时间再补字段。
- D3e 冲突入口：等 S14（冲突副本可枚举）后接今天页状态行；页面与动作沿用设置 › 同步的既有冲突区，不新造页面。
- 桌面窄窗详情：800 CSS 左右且右页边（资产列表）打开时，详情被三栏挤压；属 H0 右页边断点，归 D3/UI，不在插件页内硬改。
- D1r 复核非阻断：详情页触控沿用 App 手机 40px、计数仍西文数字、历史上限 50 条无截断提示、取消对话框无专门提示；不影响验收，归 D3/UI 文案清理。
- D1r 修复后真机：复验时华为 OXF_AN10 从 adb 断开，改用 Xiaoshidan_API35 模拟器完成列表 → 详情 → 版本对比/打开；下次真机连接补一次详情 / 版本冒烟。
- H9 SAF：2026-11-21 关闭；content:// 不做，除非出现真实用户场景。
- 手机 showOutline 快捷键无可见效果：手机不渲染侧栏，入口在文档 ⋯ 的大纲；要么按键打开 ⋯ 的大纲 sheet，要么在手机隐藏该快捷键。PH16 走查发现，归下一手机任务/PH15。

## 4. 待审 / 触发点

| # | 事项 | 进度时点 | 默认 / 建议 | 触发 / 状态 | 出处 |
| --- | --- | --- | --- | --- | --- |
| U11 | 默认连接 / 远端子仓库改名 / 同库双连接 / 多用户共享 / 库只读 | S7 规则评审时一并定 | 资产库关系已定（子目录）；其余按 06 §6 | S2a 已落连接 / 绑定 / 身份；其余待后续 | [出处](research/同步评审/06-多库同步设计.md) |
| U15 | DSH 两用法 / 向量 RAG / 子代理编排 / WorkBuddy 自动化 / textus.git | D0.5 收尾复盘裁决；无证据即关闭 | 默认不做；DSH 触发 = 稳定版 + 插件 API 冻结；RAG = 关键词不够；textus.git = 需要 Git 提交而非 _history/ | 待审 | [出处](research/Agent基座与竞品调研.md) |
| U17 | S4 发现 / 配对方式 | S4 启动前细化 | S0d 已定方向；二维码 / 短码是连接迁移建议，不是 LAN 发现方案 | S4 前细化 | [出处](research/同步评审/06-多库同步设计.md) |
| U19 | 内容选项卡（注释标记 + 标题前缀） | D0.5 收尾复盘时定；无真实需求即关闭 | 暂缓；v1 只做点击切换 + 导出全展开；不做标题编辑 / 加 tab | 真实教程 / 多平台对比需求 | [出处](proposals/Textus-文档便携与呈现扩展方案.md) |
| U20 | 每文档 Base64 图片存储 | ED3 落地后复核 | 不做默认存储；先走 ED3；若做则默认关、可提取、AI / 搜索跳过 | ED3 后仍反复要求单文件 | [出处](proposals/Textus-文档便携与呈现扩展方案.md) |
| U21 | Tau 可吸收功能（11 项；P0 = 设置页同步状态卡 / 右页边宽度阶梯 / 表格行列手柄） | P0-1 状态卡：T1 同期（动设置页时）；P0-2 右页边：D3 启动前（先裁 340）；P0-3 表格：ED1 首片同批；P1 编辑历史/引用：UI-p3 之后第一个编辑器任务；其余随 ED1/PH | 按「进度时点」分项吸收；右页边改可拖需先改裁决 36 的固定 340 | 下次改同步设置页 / 右页边断点 / 编辑器表格时 | [出处](research/Tau-可吸收功能清单.md) |
| U22 | outl 8 项可吸收（能力/拒绝矩阵、Vault Doctor、今天/收集交互规则、有界列表+真实总数、启动不持锁核查、插件 API 版本+lockfile、只读 MCP server、稳定身份） | D0.5 收尾出映射审计；能力矩阵/今天规则/有界列表：D3 启动前；插件 API 版本：下一次插件 API 变更；Vault Doctor/启动清单：S5 期间；MCP/块身份：插件 API 冻结后 | 按「进度时点」分项评估；文档身份已由 S2c/U18 落地；outl 的 CRDT/P2P/TUI 明确不借 | 改能力门控、诊断/修复入口、列表分页、插件版本或 MCP 时 | [出处](research/outl-对照与吸收.md) |
| U23 | 墨契吸收清单（§3；拼音物化检索、导入三门、Android 真机坑、md-corpus 扩用例） | 导入三门/Android 清单：D3 期间（手机收集与导入）；拼音检索/corpus：资产搜索或保真测试下一次改动 | 机制类，随资产导入 / Android 真机 / Markdown 保真测试就近评估；块树、oplog 同步、向量检索明确不借 | 做资产批量导入、Android 真机验收或保真测试扩容时 | [出处](research/代码核对-2026-11-15.md) |
| U25 | 境外/第三方 Provider 验收由谁做（上游/社区 vs fork 自测） | S3t5 收尾复核；无外部证据就保持“未实测” | fork 只验收国内可达的 S3（Bitiful/Kodo）与局域网；境外/第三方标“实现未实测”，由 S3t 工具 + 上游/社区报告逐步补；是否联系上游需用户点明仓与形式 | S3t5 Provider 矩阵 / 宣称支持某 provider 前 | [出处](research/同步评审/08-Provider支持矩阵与测试边界.md) |
| U26 | 同步回馈上游的形态与时点（插件 transport 先 vs 内置功能；RFC 先行） | S3t5 与 S5 收尾后复核；联系上游需用户点明仓与形式 | 先在 textus-plugins 提 Kodo/重试等 transport 修复；内置功能等 S3t 全绿 + S5 核心安全项 + 维护者 RFC 同意再分段 PR；不把 fork 整支当 PR | S3t 完成 / 决定联系上游 / 上游询问同步 | [出处](research/同步评审/09-上游同步提案与成熟度门.md) |
| U27 | 文件页是否露出排序 / 刷新与文件夹操作（H0 把 FileTree 的整行工具栏隐藏了） | 下一次文件页改动（B7 或手机文件页修缮）时定 | 露出排序与刷新（桌面文件页头部、手机文件页 ⋯ 表）；打开为文件夹 / 关闭文件夹 / 上级面包屑继续由库页顶部承担，不重复露出 | 下次改桌面侧栏或手机文件页时 | [出处](research/上游1.4.7界面功能盘点.md) |
| U28 | 是否从 Tauri 2 迁到 Tauri 3（alpha；可插拔运行时 / CEF） | 每次上游大版本同步时复核 | 不迁。3.0 仍是 alpha（2026-11-06 alpha.6），生产用 2.12.x；fork 只跟上游 release tag，升级由上游先走。CEF 仅当桌面渲染一致性成为真实问题、且接受 Chromium 级安装包体积时再评估 | Tauri 3 正式版发布 / 上游升 3.0 / 出现必须靠 CEF 解决的桌面渲染差异 | [出处](discipline/工程菜谱.md) |


