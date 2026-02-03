﻿# VSCode 终端 Node 说明

在 VSCode 的 PowerShell 里找不到 `node`，而系统终端可以，一般是 VSCode 终端没有刷新 PATH。

## 解决方法（任选其一）
1) 重启 VSCode（最简单）。
2) 在 VSCode 终端执行：
```
$env:Path = "C:\\Program Files\\nodejs;" + $env:Path
node --version
```
3) 让 VSCode 自动读取系统环境（设置）：
- Settings -> Terminal -> Integrated -> Inherit Env：确保开启。

## 验证
```
node --version
npm --version
```
