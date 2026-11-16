# For-Draw

For-Draw 是一个简单的3函数式绘图语言，是西安电子科技大学 2024 级编译原理的上机作业，语言标准见 [SPEC.md](SPEC.md)。

## 运行方法

```bash
# 编译，默认写入 <SOURCE 去掉后缀>.svg
cargo run -- <SOURCE> [OUTPUT]

# 输出各阶段的 Rust Debug dump，默认使用对应后缀
cargo run -- --tokens <SOURCE> [OUTPUT]
cargo run -- --ast <SOURCE> [OUTPUT]
cargo run -- --ir <SOURCE> [OUTPUT]

# 帮助
cargo run -- --help
```

## 约定

- 不对输入文件进行校验，任何文本文件均可被输入，转化为字符串后进行编译，只支持 ASCII 字符作为有效代码内容；
- 由于作者的主力工作系统是 macOS，无法使用 Win32 API，因此选择了广受支持的 SVG 图片作为编译产物；
- `CONFIG <KEY> IS <VALUE>;` 是拓展语法，不是作业的内容，是为了补齐语言的缺失设计而增加的；
- 未指定输出路径时，调试模式分别写入 `.tokens`、`.ast` 和 `.ir` 文件，普通模式写入 `.svg` 文件；
- 错误码可以用来判断编译流水线的哪一步出现了问题，详细的报错信息更具有参考价值；

## 验收清单

- [x] 完整的项目代码
- [ ] 每个模块的单元测试
- [x] README 说明文档
- [ ] 实验报告
- [x] 分阶段内容输出
- [ ] 最小演示示例
