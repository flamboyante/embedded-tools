# 插件接口说明

## ProtocolParser
```
pub trait ProtocolParser {
    fn name(&self) -> &'static str;
    fn parse(&self, input: &[u8]) -> ParsedFrame;
}
```

`ParsedFrame` 包含：
- `parser`：解析器名称
- `length`：输入长度
- `hex`：HEX 字符串

## Dummy 实现
示例解析器位于 `src-tauri/src/plugins/mod.rs`。
