# H5 — 手机阅读模式缺少解锁入口（2026-12-11 完成）

> 工作线：UI · 验收：手机文档页在阅读模式时顶栏显示锁，点一下允许修改；桌面锁与菜单不变；PhoneEditorBar 单测通过。

## 任务六行

- **problem**：上游 1.4.11 的阅读模式在桌面由窗口栏小锁、标签锁和 View › Mode 退出；fork 手机用 PhoneEditorBar 替代了窗口栏，合并后手机上没有任何可见解锁入口。
- **expected**：手机文档页顶栏在 readOnly 时显示锁按钮，点击切回编辑；非阅读模式不显示。
- **standard**：复用 LockIcon 与 t.readOnlyLock；不动上游阅读模式规则；单测覆盖显示与点击。
- **not**：不改桌面锁与菜单；不做点正文切换编辑的手势（上游无此约定）。
- **scope**：PhoneEditorBar 与 App 传参、单测。
- **evidence**：PhoneEditorBar.test 10/10；typecheck/lint/prettier 通过；APK 重打后替换 release 资产。

## 证据

commit 97d8c137；PhoneEditorBar.test 10/10；APK 重打并 debug 签名（sha256 6231f86a…），emulator-5554 安装成功；release 资产已替换并下载校验 OK，签名 CN=Android Debug
