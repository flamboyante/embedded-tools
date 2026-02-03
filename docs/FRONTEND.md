# 前端使用说明

本项目目前提供两套前端界面：
1) `src/legacy/`：直接复用 Fluent Light 样例的 HTML/CSS/JS。
2) `src/tailwind/`：通过 Tailwind 构建链路生成的样式（与 legacy 保持一致）。

## 运行/预览方式
- 直接打开 `src/legacy/index.html` 即可预览 legacy 版本。
- Tailwind 版本需要先构建样式，再打开 `src/tailwind/index.html`。

## Tailwind 构建
```
npm run build:tailwind
```
构建产物输出到 `src/tailwind/styles.css`。

## 备注
- Tailwind 版目前复用 legacy 的 HTML/JS，后续再逐步抽取组件与优化交互。

## 交互说明
- Ctrl+Enter：发送当前输入。
- “循环发送” 可切换为 “停止循环”。
- 接收区支持搜索/过滤（RX/TX），并支持清空/导出。
- 底部日志支持搜索/过滤（INFO/WARN/ERROR），并支持清空/导出。

## Tauri ????
- Tauri ??? `src/legacy` ?????????? `src-tauri/tauri.conf.json`??
- ?????? `src/tailwind` ? Vite ?????
