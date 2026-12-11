# H4 — 发版闸门误报图标 @2x 文件名（2026-12-11 完成）

> 工作线：B · 验收：gate 的邮箱扫描不再把 128x128@2x.png 之类的图标名报成邮箱；真实邮箱仍被拦；推送通过。

## 任务六行

- **problem**：fork 闸门的邮箱正则把 Tauri 图标名 128x128@2x.png 当成邮箱，base-ui-settings 推送被拦。
- **expected**：图标资源名（@2x.png/@3x.png）不触发邮箱规则；真实邮箱与密钥仍拦。
- **standard**：只收窄邮箱判定的假阳性，不关闭隐私扫描。
- **not**：不关闸门、不放宽其他规则。
- **scope**：.githooks/gate.mjs。
- **evidence**：gate 自检通过；推送成功。

## 证据

commit d9c9e15d；gate fork scan clean over 8b3209ea..d9c9e15d；base-ui-settings 已推送 origin（8b3209ea..d9c9e15d）
