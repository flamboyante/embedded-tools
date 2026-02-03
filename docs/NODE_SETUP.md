# Node 环境（本项目专用）

目标：不修改系统全局环境，仅在项目目录内使用 Node。

## 方案说明
- 使用“便携式 Node”（zip 版）放在项目的 `.tools/` 目录。
- 通过脚本临时修改当前终端的 `PATH`，不会污染系统环境变量。

## 安装方式（推荐脚本）
1) 运行安装脚本（会下载并解压到 `.tools/`）：
```
./scripts/install-node.ps1
```
2) 启用本地 Node（仅当前终端会话生效）：
```
./scripts/use-node.ps1
```
3) 验证：
```
node --version
npm --version
```

## 手动安装方式（若脚本下载被限制）
1) 访问 Node 官方下载页，选择 Windows x64 的 zip 包：
   - https://nodejs.org/dist/
2) 将 zip 放到 `.tools/` 目录。
3) 解压后确保目录结构为：
```
.tools/node-v20.18.1-win-x64/
```
4) 执行：
```
./scripts/use-node.ps1
```

## 注意事项
- 所有 Node 依赖与缓存都在项目内，不影响系统环境。
- 若需要更换版本，只需修改脚本中的版本号并重新下载。

## 与全局方案的关系
- 当前项目已允许全局 Node（见 `docs/NODE_GLOBAL.md`）。
- 如需隔离环境，可按本文使用本地便携式 Node。
