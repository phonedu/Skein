# H3 — 空白命名文档重开不可编辑（2026-12-11 完成）

> 工作线：UI · 验收：命名后只含 textus_id front matter 的空文档，在开启阅读模式默认时重开仍可直接编辑；有正文的文档仍按设置进阅读模式；单测覆盖 LF/CRLF 与有正文两种情况。

## 任务六行

- **problem**：上游 1.4.11 的 Open documents in reading mode 以 content === '' 判断新文档；fork 的 U18 在保存时给 Markdown 写入 textus_id front matter，于是命名后的空白文档再打开时正文非空，被当成旧文档进只读，用户无法二次编辑。
- **expected**：只有 front matter（含不同行尾）算没有正文，重开可直接写；切换过一次编辑的文档仍保持可编辑；有正文的文档照设置进阅读模式。
- **standard**：改 read-only.ts 的判定，不改阅读模式设置；用最低层单测覆盖；顺带保留既有 readOnlyPaths/editablePaths 行为。
- **not**：不改保存身份逻辑；不改上游阅读模式规则；不碰手机设置或 UI。
- **scope**：src/document/read-only.ts 与单测。
- **evidence**：read-only.test 通过；typecheck/lint 通过；提交带 Task: H3。

## 证据

commit 6d18a73d；src/document/read-only.test.ts 4/4（front matter-only LF/CRLF、有正文仍只读）；tsc/eslint/prettier 通过
